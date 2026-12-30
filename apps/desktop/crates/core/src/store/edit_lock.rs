//! One window edits a résumé or a profile at a time, as `docs/multi-window.md`
//! describes for the web app. The window that holds the item's lock edits it.
//! Each other window that has it open is frozen until its person asks to edit
//! there.
//!
//! A lock is a lock of the operating system on a file in the data folder, so it
//! goes when the app closes or crashes. No system lets one program take such a
//! lock from another, so each lock has a number, its turn. A window that gets no
//! answer locks the file of the next turn, and the window that held the turn
//! before sees that and freezes.
//!
//! In a folder that takes no locks, each window edits, and the revision check
//! of the store is the guard, as in a browser with no Web Locks.
//!
//! No call here waits for another window. Call `poll` a few times each second.

use std::collections::BTreeMap;
use std::fs::{self, File, TryLockError};
use std::io;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use super::{Store, file_name, write_atomic};

/// A window that does not answer in this time loses the lock anyway.
const STEAL_AFTER: Duration = Duration::from_secs(2);

/// How often a call tries to come to the lock files, 5 milliseconds apart.
const TRIES: usize = 40;

/// The two kinds of item that one window edits at a time.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum EditKind {
    Resume,
    Profile,
}

/// Where this window stands on an item that it has open.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Editing,
    /// Another window edits it, or this one is giving it up.
    Frozen,
    /// This window asked for the item, or it reads the stored copy now.
    Taking,
}

/// What the window has to do for an item.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LockEvent {
    /// Another window wants to edit the item, and this one is frozen now. Write
    /// what is pending, then call `let_go`, also when the write fails.
    LetGo(EditKind, String),
    /// This window has the lock. Read the stored copy again, then call `begin`.
    Took(EditKind, String),
    /// Another window took the lock, because this one did not answer in time.
    /// What is not saved yet meets the revision check of the store.
    Lost(EditKind, String),
}

/// The running copy of the app that edits an item.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Holder {
    pub process: u32,
    /// When it took the lock, as an ISO time.
    pub since: String,
}

struct Held {
    turn: u64,
    /// The lock is on this file, and goes when the file closes.
    file: File,
}

struct Entry {
    /// The open views of the item in this window. The lock goes with the last.
    users: usize,
    status: Status,
    held: Option<Held>,
    /// When this window asked for the item. Set only while it waits.
    asked: Option<Instant>,
    /// The folder takes no locks, so nobody can be kept out.
    is_open_to_all: bool,
}

type Key = (EditKind, String);

/// The items that one window has open.
pub struct EditLocks {
    root: PathBuf,
    folder: PathBuf,
    /// The name of this window in its requests.
    window: String,
    entries: BTreeMap<Key, Entry>,
}

enum Attempt {
    Got(Held),
    Taken,
    /// Another window is at the files right now.
    Busy,
    /// The folder takes no locks.
    Impossible,
}

/// Held while a window looks at the lock files of the folder and changes them.
struct Door(#[allow(dead_code)] File);

impl EditLocks {
    pub fn new(store: &Store) -> Self {
        Self {
            folder: store.root().join("locks"),
            root: store.root().to_owned(),
            window: crate::model::new_id(),
            entries: BTreeMap::new(),
        }
    }

    /// Opens an item: this window edits it if no other one does, and is frozen
    /// otherwise. Each `open` needs one `close`.
    pub fn open(&mut self, kind: EditKind, id: &str) -> Status {
        let key = (kind, id.to_owned());
        if let Some(entry) = self.entries.get_mut(&key) {
            entry.users += 1;
            return entry.status;
        }
        let attempt = self.attempt(&key, TRIES, false);
        let is_open_to_all = matches!(attempt, Attempt::Impossible);
        let held = match attempt {
            Attempt::Got(held) => Some(held),
            _ => None,
        };
        let status = if held.is_some() || is_open_to_all {
            Status::Editing
        } else {
            Status::Frozen
        };
        let entry = Entry {
            users: 1,
            status,
            held,
            asked: None,
            is_open_to_all,
        };
        self.entries.insert(key, entry);
        status
    }

    /// Closes a view of an item. Write what is pending first.
    pub fn close(&mut self, kind: EditKind, id: &str) {
        let key = (kind, id.to_owned());
        let Some(entry) = self.entries.get_mut(&key) else {
            return;
        };
        entry.users -= 1;
        if entry.users > 0 {
            return;
        }
        let held = entry.held.take();
        let has_asked = entry.asked.is_some();
        self.entries.remove(&key);
        if let Some(held) = held {
            self.release(&key, held);
        }
        let request = self.path(&key, "ask");
        if has_asked && fs::read_to_string(&request).is_ok_and(|name| name == self.window) {
            _ = fs::remove_file(request);
        }
    }

    /// Where this window stands on an item, or nothing if it is not open here.
    pub fn status(&self, kind: EditKind, id: &str) -> Option<Status> {
        let entry = self.entries.get(&(kind, id.to_owned()))?;
        Some(entry.status)
    }

    /// Whether this window must not change the item.
    pub fn is_frozen(&self, kind: EditKind, id: &str) -> bool {
        self.status(kind, id)
            .is_some_and(|status| status != Status::Editing)
    }

    /// Whether a lock guards the item that this window edits. If not, only the
    /// revision check stops a silent overwrite.
    pub fn is_guarded(&self, kind: EditKind, id: &str) -> bool {
        let entry = self.entries.get(&(kind, id.to_owned()));
        entry.is_some_and(|entry| !entry.is_open_to_all)
    }

    /// Who edits the item now, in this window or another one. Nothing if nobody
    /// does, or if the folder does not tell.
    pub fn holder(&self, kind: EditKind, id: &str) -> Option<Holder> {
        let key = (kind, id.to_owned());
        let _door = self.enter(TRIES).ok().flatten()?;
        let lock = File::open(self.lock_path(&key, self.turn(&key))).ok()?;
        match lock.try_lock_shared() {
            Err(TryLockError::WouldBlock) => {}
            _ => return None,
        }
        let text = fs::read_to_string(self.path(&key, "holder")).ok()?;
        serde_json::from_str(&text).ok()
    }

    /// "Edit here". `poll` gives `Took` when this window has the item: at once
    /// if it is free, after the other window saved, or after 2 seconds.
    pub fn take_over(&mut self, kind: EditKind, id: &str) {
        let key = (kind, id.to_owned());
        let request = self.path(&key, "ask");
        let Some(entry) = self.entries.get_mut(&key) else {
            return;
        };
        if entry.held.is_some() || entry.asked.is_some() || entry.is_open_to_all {
            return;
        }
        entry.asked = Some(Instant::now());
        entry.status = Status::Taking;
        // With no request, the wait ends after the 2 seconds.
        _ = fs::write(request, &self.window);
    }

    /// The stored copy is read, so the person can edit.
    pub fn begin(&mut self, kind: EditKind, id: &str) {
        if let Some(entry) = self.entries.get_mut(&(kind, id.to_owned()))
            && entry.held.is_some()
            && entry.status == Status::Taking
        {
            entry.status = Status::Editing;
        }
    }

    /// Lets the item go to the window that asked for it. This one is frozen.
    pub fn let_go(&mut self, kind: EditKind, id: &str) {
        let key = (kind, id.to_owned());
        let Some(entry) = self.entries.get_mut(&key) else {
            return;
        };
        if let Some(held) = entry.held.take() {
            entry.status = Status::Frozen;
            self.release(&key, held);
        }
    }

    /// What other windows did since the last call.
    pub fn poll(&mut self) -> Vec<LockEvent> {
        let keys: Vec<Key> = self.entries.keys().cloned().collect();
        keys.into_iter()
            .filter_map(|key| self.poll_item(key))
            .collect()
    }

    fn poll_item(&mut self, key: Key) -> Option<LockEvent> {
        let entry = self.entries.get(&key)?;
        if let Some(held) = &entry.held {
            let is_lost = self.turn(&key) > held.turn;
            let is_asked = entry.status != Status::Frozen && self.path(&key, "ask").exists();
            if !is_lost && !is_asked {
                return None;
            }
            let entry = self.entries.get_mut(&key)?;
            entry.status = Status::Frozen;
            if is_lost {
                entry.held = None;
                return Some(LockEvent::Lost(key.0, key.1));
            }
            return Some(LockEvent::LetGo(key.0, key.1));
        }
        let has_waited = entry.asked?.elapsed() >= STEAL_AFTER;
        let tries = if has_waited { TRIES } else { 1 };
        let attempt = self.attempt(&key, tries, has_waited);
        let entry = self.entries.get_mut(&key)?;
        match attempt {
            Attempt::Got(held) => entry.held = Some(held),
            // The folder stopped to take locks, or a program that hangs keeps
            // every window from them.
            Attempt::Impossible | Attempt::Busy if has_waited => {
                entry.is_open_to_all = true;
                entry.status = Status::Editing;
            }
            _ => return None,
        }
        entry.asked = None;
        Some(LockEvent::Took(key.0, key.1))
    }

    /// The path of an item's file. The store's name for the item is safe for a
    /// file, and it keeps apart two ids that differ only in case.
    fn path(&self, key: &Key, extension: &str) -> PathBuf {
        let kind = match key.0 {
            EditKind::Resume => "resume",
            EditKind::Profile => "profile",
        };
        let name = file_name(&key.1);
        let name = name.trim_end_matches(".json");
        self.folder.join(format!("{kind}-{name}.{extension}"))
    }

    fn lock_path(&self, key: &Key, turn: u64) -> PathBuf {
        self.path(key, &format!("{turn}.lock"))
    }

    fn turn(&self, key: &Key) -> u64 {
        let turn = fs::read_to_string(self.path(key, "turn")).ok();
        // A number that no use can reach is damage, as a text is.
        turn.and_then(|turn| turn.trim().parse::<u32>().ok())
            .map_or(0, u64::from)
    }

    /// Comes to the lock files, or gives nothing if another window is there.
    fn enter(&self, tries: usize) -> io::Result<Option<Door>> {
        // Not `create_dir_all`: a data folder that is gone must not come back
        // empty.
        if !self.folder.is_dir() && self.root.is_dir() {
            _ = fs::create_dir(&self.folder);
        }
        let door = open_lock(&self.folder.join("door.lock"))?;
        for attempt in 1..=tries {
            match door.try_lock() {
                Ok(()) => return Ok(Some(Door(door))),
                Err(TryLockError::Error(error)) => return Err(error),
                Err(TryLockError::WouldBlock) if attempt < tries => {
                    std::thread::sleep(Duration::from_millis(5));
                }
                Err(TryLockError::WouldBlock) => {}
            }
        }
        Ok(None)
    }

    /// Takes the lock if it is free. With `steal`, it takes the next turn from
    /// a window that holds this one.
    fn attempt(&self, key: &Key, tries: usize, steal: bool) -> Attempt {
        let door = match self.enter(tries) {
            Ok(Some(door)) => door,
            Ok(None) => return Attempt::Busy,
            Err(_) => return Attempt::Impossible,
        };
        let turn = self.turn(key);
        let attempt = match self.lock(key, turn) {
            Attempt::Taken if steal => {
                let next = self.lock(key, turn + 1);
                let path = self.path(key, "turn");
                let turn = (turn + 1).to_string();
                match &next {
                    Attempt::Got(_) if write_atomic(&path, turn.as_bytes()).is_err() => {
                        Attempt::Impossible
                    }
                    _ => next,
                }
            }
            attempt => attempt,
        };
        if let Attempt::Got(held) = &attempt {
            // A request that is still here was for the window before this one.
            _ = fs::remove_file(self.path(key, "ask"));
            if let Some(before) = held.turn.checked_sub(1) {
                _ = fs::remove_file(self.lock_path(key, before));
            }
            let holder = Holder {
                process: std::process::id(),
                since: crate::model::now_iso(),
            };
            _ = serde_json::to_vec(&holder)
                .map(|holder| fs::write(self.path(key, "holder"), holder));
        }
        drop(door);
        attempt
    }

    fn lock(&self, key: &Key, turn: u64) -> Attempt {
        let Ok(file) = open_lock(&self.lock_path(key, turn)) else {
            return Attempt::Impossible;
        };
        match file.try_lock() {
            Ok(()) => Attempt::Got(Held { turn, file }),
            Err(TryLockError::WouldBlock) => Attempt::Taken,
            Err(TryLockError::Error(_)) => Attempt::Impossible,
        }
    }

    /// Frees a lock and tidies its files. The number of the turn stays, or a
    /// window that lost an old turn would think that it still has it.
    fn release(&self, key: &Key, held: Held) {
        let door = self.enter(TRIES).ok().flatten();
        let is_current = self.turn(key) == held.turn;
        drop(held.file);
        // Every window opens a lock file with the door held, so with it held
        // here no window can have opened the file that goes.
        if door.is_some() && is_current {
            _ = fs::remove_file(self.lock_path(key, held.turn));
            _ = fs::remove_file(self.path(key, "holder"));
        }
    }
}

impl Drop for EditLocks {
    fn drop(&mut self) {
        for (key, entry) in std::mem::take(&mut self.entries) {
            if let Some(held) = entry.held {
                self.release(&key, held);
            }
        }
    }
}

fn open_lock(path: &Path) -> io::Result<File> {
    File::options()
        .create(true)
        .truncate(false)
        .write(true)
        .open(path)
}
