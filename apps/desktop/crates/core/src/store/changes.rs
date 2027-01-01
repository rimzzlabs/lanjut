//! What other windows changed on the disk, so that this window's lists follow.
//! It stands in for the messages between the windows of the web app
//! (`docs/multi-window.md`): it looks at the files, and it tells which item was
//! saved or deleted, never its content.

use std::collections::hash_map::DefaultHasher;
use std::collections::{BTreeMap, HashMap};
use std::fs::{self, DirEntry};
use std::hash::{Hash, Hasher};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use serde_json::Value;

use super::known::is_old;
use super::{Store, file_name};

/// The folders of the items, and what each of their files holds.
const FOLDERS: [(&str, StoredKind); 3] = [
    ("resumes", StoredKind::Resume),
    ("profiles", StoredKind::Profile),
    ("letters", StoredKind::Letter),
];

/// How often the files are looked at when no folder has a new time. A program
/// that writes into a file in place gives its folder none, and some disks keep
/// none.
const ANYWAY: Duration = Duration::from_secs(5);

/// Every kind of stored item that a window follows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum StoredKind {
    Resume,
    Profile,
    /// A job application. It is stored in the file of its profile.
    Application,
    Letter,
}

/// An item that another window or program wrote or deleted.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Change {
    pub kind: StoredKind,
    pub id: String,
    /// The revision on the disk now, or nothing if the item was deleted.
    pub revision: Option<u64>,
}

type Key = (StoredKind, String);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Seen {
    revision: u64,
    /// The hash of the content. Nothing for a write of this window, which says
    /// only its revision.
    content: Option<u64>,
}

struct KnownFile {
    changed: Option<SystemTime>,
    size: u64,
    /// The file was old enough when it was read, so the next write gives it
    /// another time.
    is_settled: bool,
    items: Vec<(Key, Seen)>,
}

/// What a look at one file gives.
enum Found {
    File(KnownFile),
    Gone,
    /// It cannot be read now. What is known of it stays.
    Unread(Option<KnownFile>),
}

/// The last look that left nothing open.
struct Rest {
    folders: [SystemTime; 3],
    at: SystemTime,
}

/// The items on the disk as this window last saw them.
pub struct Changes {
    root: PathBuf,
    files: HashMap<PathBuf, KnownFile>,
    seen: BTreeMap<Key, Seen>,
    rest: Option<Rest>,
}

impl Changes {
    /// Starts from what is on the disk now. Make it before the first `load`, so
    /// that no change falls between the two.
    pub fn new(store: &Store) -> Self {
        let mut changes = Self {
            root: store.root().to_owned(),
            files: HashMap::new(),
            seen: BTreeMap::new(),
            rest: None,
        };
        changes.poll();
        changes
    }

    /// Tells that this window wrote an item, with its new revision, or deleted
    /// it. The next `poll` then leaves that write out.
    pub fn wrote(&mut self, kind: StoredKind, id: &str, revision: Option<u64>) {
        let key = (kind, id.to_owned());
        match revision {
            Some(revision) => {
                let seen = Seen {
                    revision,
                    content: None,
                };
                self.seen.insert(key, seen);
            }
            None => _ = self.seen.remove(&key),
        }
    }

    /// What changed since the last call. It looks at the files only when a
    /// folder has a new time, or after a while, and it reads only the files that
    /// are not as they were. Where a folder or a file cannot be read, or a file is
    /// damaged, nothing counts as changed: a disk that is gone for a moment
    /// must not empty the lists.
    pub fn poll(&mut self) -> Vec<Change> {
        self.poll_at(SystemTime::now())
    }

    fn poll_at(&mut self, now: SystemTime) -> Vec<Change> {
        // The times come before the lists: a write in between makes the next
        // call look again.
        let times = self.folder_times();
        if self.rest.as_ref().is_some_and(|rest| {
            let pause = now.duration_since(rest.at);
            times == Some(rest.folders) && pause.is_ok_and(|pause| pause < ANYWAY)
        }) {
            return Vec::new();
        }
        self.rest = None;
        let lists = FOLDERS.map(|(folder, _)| files_in(&self.root.join(folder)));
        let [Some(resumes), Some(profiles), Some(letters)] = lists else {
            return Vec::new();
        };
        let mut files = HashMap::new();
        let mut is_whole = true;
        for (list, (_, kind)) in [resumes, profiles, letters].into_iter().zip(FOLDERS) {
            for entry in list {
                let path = entry.path();
                let known = self.files.remove(&path);
                let file = match read_file(&entry, kind, known, now) {
                    Found::File(file) => Some(file),
                    Found::Gone => None,
                    Found::Unread(known) => {
                        is_whole = false;
                        known
                    }
                };
                if let Some(file) = file {
                    files.insert(path, file);
                }
            }
        }
        self.files = files;
        self.rest = times
            .filter(|times| is_whole && times.iter().all(|time| is_old(*time, now)))
            .map(|folders| Rest { folders, at: now });
        let items = self.files.values().flat_map(|file| &file.items);
        let on_disk: BTreeMap<Key, Seen> = items.cloned().collect();
        let mut changes = Vec::new();
        for (key, seen) in &on_disk {
            let is_known = self.seen.get(key).is_some_and(|known| {
                known.revision == seen.revision
                    && known
                        .content
                        .is_none_or(|known| seen.content == Some(known))
            });
            if !is_known {
                changes.push(Change {
                    kind: key.0,
                    id: key.1.clone(),
                    revision: Some(seen.revision),
                });
            }
        }
        for key in self.seen.keys().filter(|key| !on_disk.contains_key(key)) {
            changes.push(Change {
                kind: key.0,
                id: key.1.clone(),
                revision: None,
            });
        }
        self.seen = on_disk;
        changes
    }

    /// When each folder changed, or nothing if one of them does not tell.
    fn folder_times(&self) -> Option<[SystemTime; 3]> {
        let time = |(folder, _)| fs::metadata(self.root.join(folder)).ok()?.modified().ok();
        let [resumes, profiles, letters] = FOLDERS.map(time);
        Some([resumes?, profiles?, letters?])
    }
}

fn files_in(folder: &Path) -> Option<Vec<DirEntry>> {
    fs::read_dir(folder)
        .ok()?
        .map(Result::ok)
        .filter(|entry| {
            entry.as_ref().is_none_or(|entry| {
                let path = entry.path();
                path.extension()
                    .is_some_and(|extension| extension == "json")
            })
        })
        .collect()
}

/// Reads the items of a file, or gives back what is known of it. The details
/// come from the list of the folder, because Windows opens a file for each
/// question about it.
fn read_file(
    entry: &DirEntry,
    kind: StoredKind,
    known: Option<KnownFile>,
    now: SystemTime,
) -> Found {
    let details = match entry.metadata() {
        Ok(details) => details,
        Err(error) if error.kind() == ErrorKind::NotFound => return Found::Gone,
        Err(_) => return Found::Unread(known),
    };
    let (changed, size) = (details.modified().ok(), details.len());
    let known = match known {
        Some(file) if file.is_settled && file.changed == changed && file.size == size => {
            return Found::File(file);
        }
        known => known,
    };
    let path = entry.path();
    let bytes = match fs::read(&path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == ErrorKind::NotFound => return Found::Gone,
        Err(_) => return Found::Unread(known),
    };
    // A damaged file is known too, or each look would read it again.
    let items = match serde_json::from_slice(&bytes) {
        Ok(value) => items_of(&path, value, kind),
        Err(_) => known.map(|known| known.items).unwrap_or_default(),
    };
    Found::File(KnownFile {
        changed,
        size,
        is_settled: changed.is_some_and(|time| is_old(time, now)),
        items,
    })
}

fn items_of(path: &Path, mut value: Value, kind: StoredKind) -> Vec<(Key, Seen)> {
    // The store refuses a file under another name than the one of its id.
    let is_named = |id: &str| path.file_name().is_some_and(|name| name == &*file_name(id));
    if !value["id"].as_str().is_some_and(is_named) {
        return Vec::new();
    }
    if kind != StoredKind::Profile {
        return item(kind, &value).into_iter().collect();
    }
    let applications = value
        .as_object_mut()
        .and_then(|profile| profile.remove("applications"));
    let applications = applications.iter().filter_map(Value::as_array).flatten();
    item(StoredKind::Profile, &value)
        .into_iter()
        .chain(applications.filter_map(|value| item(StoredKind::Application, value)))
        .collect()
}

fn item(kind: StoredKind, value: &Value) -> Option<(Key, Seen)> {
    let mut hasher = DefaultHasher::new();
    value.to_string().hash(&mut hasher);
    let seen = Seen {
        revision: value["revision"].as_u64().unwrap_or(0),
        content: Some(hasher.finish()),
    };
    Some(((kind, value["id"].as_str()?.to_owned()), seen))
}

#[cfg(test)]
mod tests {
    use super::super::write_atomic;
    use super::*;

    struct Folder(PathBuf);

    impl Folder {
        fn new() -> (Self, Store) {
            let name = format!("lanjut-changes-{}", crate::model::new_id());
            let path = std::env::temp_dir().join(name);
            let store = Store::open(&path).unwrap();
            (Self(path), store)
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn text(id: &str, revision: u64) -> String {
        format!(r#"{{"id":"{id}","revision":{revision}}}"#)
    }

    /// A save, as the store does it. The clock of Windows moves in steps, and
    /// this one is in a step of its own.
    fn save(store: &Store, id: &str, revision: u64) {
        std::thread::sleep(Duration::from_millis(50));
        write_atomic(&store.resume_path(id), text(id, revision).as_bytes()).unwrap();
    }

    fn set_time(store: &Store, id: &str, time: SystemTime) {
        let file = fs::File::options()
            .write(true)
            .open(store.resume_path(id))
            .unwrap();
        file.set_modified(time).unwrap();
    }

    fn told(changes: &mut Changes, now: SystemTime) -> Vec<(String, Option<u64>)> {
        let all = changes.poll_at(now);
        all.into_iter().map(|one| (one.id, one.revision)).collect()
    }

    /// A moment when everything that the test wrote is old.
    fn later(seconds: u64) -> SystemTime {
        SystemTime::now() + Duration::from_secs(10 + seconds)
    }

    #[test]
    fn rests_until_a_folder_has_a_new_time() {
        let (_folder, store) = Folder::new();
        save(&store, "a", 1);
        let mut changes = Changes::new(&store);
        assert!(changes.rest.is_none(), "the folder is too new to trust");
        assert_eq!(told(&mut changes, later(0)), []);
        assert!(changes.rest.is_some());
        save(&store, "a", 2);
        assert_eq!(told(&mut changes, later(1)), [("a".into(), Some(2))]);
        save(&store, "b", 1);
        assert_eq!(told(&mut changes, later(2)), [("b".into(), Some(1))]);
        std::thread::sleep(Duration::from_millis(50));
        fs::remove_file(store.resume_path("a")).unwrap();
        assert_eq!(told(&mut changes, later(3)), [("a".into(), None)]);
        assert!(changes.rest.is_some());
    }

    #[test]
    fn finds_a_write_in_place_after_a_while() {
        let (_folder, store) = Folder::new();
        save(&store, "a", 1);
        let mut changes = Changes::new(&store);
        let start = later(0);
        assert_eq!(told(&mut changes, start), []);
        fs::write(store.resume_path("a"), text("a", 10)).unwrap();
        assert_eq!(told(&mut changes, start + ANYWAY / 2), []);
        let found = told(&mut changes, start + ANYWAY);
        assert_eq!(found, [("a".into(), Some(10))]);
    }

    #[test]
    fn looks_when_the_clock_went_back() {
        let (_folder, store) = Folder::new();
        save(&store, "a", 1);
        let mut changes = Changes::new(&store);
        assert_eq!(told(&mut changes, later(100)), []);
        fs::write(store.resume_path("a"), text("a", 10)).unwrap();
        assert_eq!(told(&mut changes, later(0)), [("a".into(), Some(10))]);
        // All times are in the future now.
        let before = SystemTime::now() - Duration::from_secs(3600);
        assert_eq!(told(&mut changes, before), []);
        assert!(changes.rest.is_none());
    }

    #[test]
    fn finds_two_saves_with_one_time_and_one_length() {
        let (_folder, store) = Folder::new();
        save(&store, "a", 4);
        let time = SystemTime::now();
        set_time(&store, "a", time);
        let mut changes = Changes::new(&store);
        save(&store, "a", 5);
        set_time(&store, "a", time);
        let found = told(&mut changes, SystemTime::now());
        assert_eq!(found, [("a".into(), Some(5))]);
    }

    #[test]
    fn reads_a_damaged_file_again_only_when_it_changed() {
        let (_folder, store) = Folder::new();
        save(&store, "a", 1);
        let mut changes = Changes::new(&store);
        let (path, start) = (store.resume_path("a"), later(0));
        let good = text("a", 2);
        let time = SystemTime::now();
        fs::write(&path, "x".repeat(good.len())).unwrap();
        set_time(&store, "a", time);
        assert_eq!(told(&mut changes, start), []);
        assert!(changes.rest.is_some());
        // With the same time and length, only a read would see that it is good.
        fs::write(&path, good).unwrap();
        set_time(&store, "a", time);
        assert_eq!(told(&mut changes, start + ANYWAY), []);
        set_time(&store, "a", time + Duration::from_secs(1));
        let found = told(&mut changes, start + ANYWAY * 2);
        assert_eq!(found, [("a".into(), Some(2))]);
    }

    #[test]
    fn looks_again_at_once_for_a_file_that_it_could_not_read() {
        let (_folder, store) = Folder::new();
        // No system reads a folder as a file.
        let path = store.resume_path("a");
        fs::create_dir(&path).unwrap();
        let mut changes = Changes::new(&store);
        assert_eq!(told(&mut changes, later(0)), []);
        assert!(changes.rest.is_none());
        fs::remove_dir(&path).unwrap();
        save(&store, "a", 1);
        assert_eq!(told(&mut changes, later(0)), [("a".into(), Some(1))]);
        assert!(changes.rest.is_some());
    }

    #[test]
    fn a_folder_that_goes_and_comes_back_is_no_change() {
        let (folder, store) = Folder::new();
        save(&store, "a", 1);
        let mut changes = Changes::new(&store);
        assert_eq!(told(&mut changes, later(0)), []);
        let (here, away) = (folder.0.join("resumes"), folder.0.join("away"));
        fs::rename(&here, &away).unwrap();
        assert_eq!(told(&mut changes, later(1)), []);
        assert!(changes.rest.is_none());
        fs::rename(&away, &here).unwrap();
        assert_eq!(told(&mut changes, later(2)), []);
    }
}
