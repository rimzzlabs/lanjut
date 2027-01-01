//! The edit lock between two real processes. The test program starts itself
//! again as the other window, and the two talk over its input and output.

use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::time::{Duration, Instant};

use lanjut_core::application::Application;
use lanjut_core::backup::Profile;
use lanjut_core::model::sample;
use lanjut_core::store::changes::{Change, Changes, StoredKind};
use lanjut_core::store::edit_lock::{EditKind, EditLocks, LockEvent, Status};
use lanjut_core::store::{SaveError, Store};
use serde_json::{Value, json};

const RESUME: EditKind = EditKind::Resume;

struct Folder(PathBuf);

impl Folder {
    fn new() -> (Self, Store) {
        let path = std::env::temp_dir().join(format!("lanjut-lock-{}", nanoid::nanoid!()));
        let store = Store::open(&path).unwrap();
        (Self(path), store)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Polls until an event comes. With `answers`, each request to let go is
/// answered by a save of that title.
fn wait(locks: &mut EditLocks, store: &Store, answers: Option<&str>) -> Option<LockEvent> {
    let end = Instant::now() + Duration::from_secs(8);
    while Instant::now() < end {
        // Each test has one item open here, so there is one event at most.
        if let Some(event) = locks.poll().into_iter().next() {
            if let (LockEvent::LetGo(kind, id), Some(title)) = (&event, answers) {
                assert!(locks.is_frozen(*kind, id));
                rename(store, id, title).unwrap();
                locks.let_go(*kind, id);
            }
            return Some(event);
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    None
}

fn rename(store: &Store, id: &str, title: &str) -> Result<u64, SaveError> {
    let mut resume = store.read_resume(id).unwrap().unwrap().unwrap();
    resume.title = title.into();
    store.save_resume(&resume, resume.revision)
}

/// The other window. It does nothing in a normal run of the tests.
#[test]
#[ignore = "the other process of these tests"]
fn other_window() {
    let Ok(folder) = std::env::var("LANJUT_LOCK_FOLDER") else {
        return;
    };
    let store = Store::open(folder).unwrap();
    let mut locks = EditLocks::new(&store);
    for line in std::io::stdin().lock().lines() {
        let line = line.unwrap();
        let (command, id) = line.split_once(' ').unwrap();
        let answer = match command {
            "open" => format!("{:?}", locks.open(RESUME, id)),
            "status" => format!("{:?}", locks.status(RESUME, id)),
            "close" => {
                locks.close(RESUME, id);
                "closed".into()
            }
            "take" => {
                locks.take_over(RESUME, id);
                let event = wait(&mut locks, &store, None);
                locks.begin(RESUME, id);
                format!("{event:?}")
            }
            "answer" => format!("{:?}", wait(&mut locks, &store, Some("Saved first"))),
            "poll" => format!("{:?}", locks.poll()),
            "rename" => format!("{}", rename(&store, id, "By the other").is_ok()),
            "delete" => format!("{}", store.delete_resume(id).is_ok()),
            _ => panic!("{command}"),
        };
        println!("\nanswer:{answer}");
    }
}

struct Window {
    child: Child,
    input: ChildStdin,
    output: BufReader<ChildStdout>,
}

impl Window {
    fn new(folder: &Path) -> Self {
        let mut child = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "other_window", "--ignored", "--nocapture"])
            .env("LANJUT_LOCK_FOLDER", folder)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        Self {
            input: child.stdin.take().unwrap(),
            output: BufReader::new(child.stdout.take().unwrap()),
            child,
        }
    }

    fn start(&mut self, command: &str, id: &str) {
        writeln!(self.input, "{command} {id}").unwrap();
    }

    fn answer(&mut self) -> String {
        loop {
            let mut line = String::new();
            assert_ne!(self.output.read_line(&mut line).unwrap(), 0, "it ended");
            if let Some(answer) = line.strip_prefix("answer:") {
                return answer.trim().into();
            }
        }
    }

    fn ask(&mut self, command: &str, id: &str) -> String {
        self.start(command, id);
        self.answer()
    }
}

impl Drop for Window {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn setup() -> (Folder, Store, EditLocks, Window, String) {
    let (folder, store) = Folder::new();
    let resume = sample("en", "Test");
    store.save_resume(&resume, None).unwrap();
    let locks = EditLocks::new(&store);
    let window = Window::new(&folder.0);
    (folder, store, locks, window, resume.id)
}

fn lock_files(folder: &Folder) -> Vec<String> {
    let files = fs::read_dir(folder.0.join("locks")).unwrap();
    let mut names: Vec<String> = files
        .map(|file| file.unwrap().file_name().into_string().unwrap())
        .filter(|name| name != "door.lock")
        .collect();
    names.sort();
    names
}

#[test]
fn a_second_window_is_frozen_until_the_first_closes() {
    let (folder, store, mut locks, mut other, id) = setup();
    assert_eq!(other.ask("open", &id), "Editing");
    assert_eq!(locks.open(RESUME, &id), Status::Frozen);
    assert!(locks.is_frozen(RESUME, &id) && locks.is_guarded(RESUME, &id));
    let holder = locks.holder(RESUME, &id).unwrap();
    assert_eq!(holder.process, other.child.id());
    // A profile and another résumé of the same name are items of their own.
    assert_eq!(locks.open(EditKind::Profile, &id), Status::Editing);
    assert_eq!(locks.open(RESUME, &id.to_uppercase()), Status::Editing);

    // As on the web, nothing moves to this window by itself.
    assert_eq!(other.ask("close", &id), "closed");
    assert_eq!(locks.poll(), []);
    assert_eq!(locks.status(RESUME, &id), Some(Status::Frozen));
    assert_eq!(locks.holder(RESUME, &id), None);

    locks.take_over(RESUME, &id);
    let started = Instant::now();
    let took = wait(&mut locks, &store, None);
    assert_eq!(took, Some(LockEvent::Took(RESUME, id.clone())));
    assert!(started.elapsed() < Duration::from_secs(1));
    // Frozen until the stored copy is read.
    assert_eq!(locks.status(RESUME, &id), Some(Status::Taking));
    locks.begin(RESUME, &id);
    assert_eq!(locks.status(RESUME, &id), Some(Status::Editing));
    assert_eq!(
        locks.holder(RESUME, &id).unwrap().process,
        std::process::id()
    );
    assert_eq!(other.ask("open", &id), "Frozen");

    drop(other);
    drop(locks);
    assert_eq!(lock_files(&folder), Vec::<String>::new());
}

#[test]
fn the_window_that_edits_saves_before_it_lets_go() {
    let (_folder, store, mut locks, mut other, id) = setup();
    assert_eq!(other.ask("open", &id), "Editing");
    locks.open(RESUME, &id);
    other.start("answer", &id);
    locks.take_over(RESUME, &id);
    assert_eq!(locks.status(RESUME, &id), Some(Status::Taking));
    let took = wait(&mut locks, &store, None);
    assert_eq!(took, Some(LockEvent::Took(RESUME, id.clone())));
    let stored = store.read_resume(&id).unwrap().unwrap().unwrap();
    assert_eq!(stored.title, "Saved first");
    locks.begin(RESUME, &id);
    assert!(other.answer().contains("LetGo"));
    assert_eq!(other.ask("status", &id), "Some(Frozen)");

    // And back again.
    other.start("take", &id);
    let event = wait(&mut locks, &store, Some("Saved second"));
    assert_eq!(event, Some(LockEvent::LetGo(RESUME, id.clone())));
    assert!(other.answer().contains("Took"));
    assert!(locks.is_frozen(RESUME, &id));
    let stored = store.read_resume(&id).unwrap().unwrap().unwrap();
    assert_eq!(stored.title, "Saved second");
    assert_eq!(locks.poll(), []);
}

#[test]
fn a_window_that_does_not_answer_loses_the_lock() {
    let (folder, store, mut locks, mut other, id) = setup();
    assert_eq!(other.ask("open", &id), "Editing");
    locks.open(RESUME, &id);
    let started = Instant::now();
    locks.take_over(RESUME, &id);
    let took = wait(&mut locks, &store, None);
    assert_eq!(took, Some(LockEvent::Took(RESUME, id.clone())));
    let waited = started.elapsed();
    assert!(waited >= Duration::from_secs(2) && waited < Duration::from_secs(4));
    locks.begin(RESUME, &id);

    // It wakes up, and it does not let the new window's lock go.
    assert!(other.ask("poll", &id).contains("Lost"));
    assert_eq!(other.ask("status", &id), "Some(Frozen)");
    assert_eq!(other.ask("close", &id), "closed");
    assert_eq!(other.ask("open", &id), "Frozen");
    assert_eq!(locks.poll(), []);

    // It can take the item back in the same way, and the turns go on.
    assert!(other.ask("take", &id).contains("Took"));
    assert_eq!(locks.poll(), [LockEvent::Lost(RESUME, id.clone())]);
    drop(other);
    assert_eq!(
        lock_files(&folder)
            .iter()
            .filter(|name| name.ends_with(".turn"))
            .count(),
        1
    );
}

#[test]
fn a_killed_window_frees_its_lock() {
    let (_folder, store, mut locks, mut other, id) = setup();
    assert_eq!(other.ask("open", &id), "Editing");
    assert_eq!(locks.open(RESUME, &id), Status::Frozen);
    other.child.kill().unwrap();
    other.child.wait().unwrap();
    assert_eq!(locks.holder(RESUME, &id), None);

    // A window that opens the item now edits it at once.
    let mut third = EditLocks::new(&store);
    assert_eq!(third.open(RESUME, &id), Status::Editing);
    drop(third);

    let started = Instant::now();
    locks.take_over(RESUME, &id);
    let took = wait(&mut locks, &store, None);
    assert_eq!(took, Some(LockEvent::Took(RESUME, id)));
    assert!(started.elapsed() < Duration::from_secs(1));
}

#[test]
fn two_views_of_one_window_share_the_lock() {
    let (_folder, store) = Folder::new();
    let mut locks = EditLocks::new(&store);
    let mut others = EditLocks::new(&store);
    locks.open(RESUME, "a");
    assert_eq!(locks.open(RESUME, "a"), Status::Editing);
    locks.close(RESUME, "a");
    assert_eq!(others.open(RESUME, "a"), Status::Frozen);
    // A window that asked and closed leaves no request behind.
    others.take_over(RESUME, "a");
    others.close(RESUME, "a");
    assert_eq!(locks.poll(), []);
    locks.close(RESUME, "a");
    assert_eq!(others.open(RESUME, "a"), Status::Editing);
    // A quick close and reopen does not freeze a window against itself.
    for _ in 0..50 {
        others.close(RESUME, "a");
        assert_eq!(others.open(RESUME, "a"), Status::Editing);
    }
}

/// Many windows that open and close at the same time: never two editors.
#[test]
fn one_window_at_a_time_has_the_lock() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    let (folder, _store) = Folder::new();
    let (editors, turns) = (AtomicUsize::new(0), AtomicUsize::new(0));
    std::thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| {
                let store = Store::open(&folder.0).unwrap();
                let mut locks = EditLocks::new(&store);
                for _ in 0..100 {
                    let status = locks.open(RESUME, "a");
                    assert!(locks.is_guarded(RESUME, "a"));
                    if status == Status::Editing {
                        assert_eq!(editors.fetch_add(1, Ordering::SeqCst), 0);
                        turns.fetch_add(1, Ordering::SeqCst);
                        std::thread::yield_now();
                        editors.fetch_sub(1, Ordering::SeqCst);
                    }
                    locks.close(RESUME, "a");
                }
            });
        }
    });
    assert!(turns.load(Ordering::SeqCst) > 0);
}

/// Where the locks have no place, each window edits, and the store still
/// refuses the second of two saves.
#[test]
fn without_locks_the_revision_check_is_the_guard() {
    let (folder, store) = Folder::new();
    let resume = sample("en", "Test");
    store.save_resume(&resume, None).unwrap();
    // A file in the place of the folder of the locks.
    fs::write(folder.0.join("locks"), "").unwrap();
    let mut locks = EditLocks::new(&store);
    let mut others = EditLocks::new(&store);
    for window in [&mut locks, &mut others] {
        assert_eq!(window.open(RESUME, &resume.id), Status::Editing);
        assert!(!window.is_guarded(RESUME, &resume.id));
        window.take_over(RESUME, &resume.id);
        assert_eq!(window.status(RESUME, &resume.id), Some(Status::Editing));
        assert_eq!(window.holder(RESUME, &resume.id), None);
        assert_eq!(window.poll(), []);
    }
    let mut mine = resume.clone();
    mine.title = "Mine".into();
    assert_eq!(store.save_resume(&mine, Some(1)).unwrap(), 2);
    let refused = store.save_resume(&resume, Some(1));
    assert!(matches!(refused, Err(SaveError::Conflict)));
}

/// Refuses every write in a folder, or allows it again.
fn refuse_writes(folder: &Path, is_refused: bool) -> bool {
    #[cfg(windows)]
    {
        let change = if is_refused {
            ["/deny", "*S-1-1-0:(OI)(CI)(WD,AD,WEA,WA,DC,DE)"]
        } else {
            ["/remove:d", "*S-1-1-0"]
        };
        let mut command = Command::new("icacls");
        command.arg(folder).args(change).args(["/T", "/Q"]);
        command.output().unwrap().status.success()
    }
    #[cfg(not(windows))]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = if is_refused { 0o555 } else { 0o755 };
        let set = |path: PathBuf| fs::set_permissions(path, fs::Permissions::from_mode(mode));
        set(folder.join("resumes")).is_ok() && set(folder.into()).is_ok()
    }
}

#[test]
fn a_folder_that_refuses_writes_can_still_be_read() {
    let (folder, store) = Folder::new();
    let resume = sample("en", "Test");
    store.save_resume(&resume, None).unwrap();
    assert!(refuse_writes(&folder.0, true));
    let is_refused = fs::write(folder.0.join("probe"), "").is_err();
    let store = Store::open(&folder.0).unwrap();
    let mut locks = EditLocks::new(&store);
    let mut changes = Changes::new(&store);
    let status = locks.open(RESUME, &resume.id);
    let is_guarded = locks.is_guarded(RESUME, &resume.id);
    let read = store.load().unwrap().resumes.len();
    let saved = store.save_resume(&resume, Some(1));
    let (events, seen) = (locks.poll(), changes.poll());
    locks.close(RESUME, &resume.id);
    assert!(refuse_writes(&folder.0, false));

    assert!(is_refused, "the test could not close the folder");
    assert_eq!(status, Status::Editing);
    assert!(!is_guarded);
    assert_eq!(read, 1);
    assert!(matches!(saved, Err(SaveError::Io(_))));
    assert_eq!((events, seen), (vec![], vec![]));
    // It works again when the folder does.
    assert_eq!(locks.open(RESUME, &resume.id), Status::Editing);
    assert!(locks.is_guarded(RESUME, &resume.id));
    assert_eq!(store.save_resume(&resume, Some(1)).unwrap(), 2);
}

#[test]
fn damaged_lock_files_do_no_harm() {
    let (folder, store) = Folder::new();
    let mut locks = EditLocks::new(&store);
    locks.open(RESUME, "a");
    let holder = lock_files(&folder)
        .into_iter()
        .find(|name| name.ends_with(".holder"))
        .unwrap();
    let path = folder.0.join("locks").join(&holder);
    fs::write(&path, "{").unwrap();
    assert_eq!(locks.holder(RESUME, "a"), None);
    for turn in ["", "x", "-1", "18446744073709551615"] {
        fs::write(path.with_extension("turn"), turn).unwrap();
        assert_eq!(locks.poll(), []);
    }
    // The highest turn that counts.
    fs::write(path.with_extension("turn"), u32::MAX.to_string()).unwrap();
    assert_eq!(locks.poll(), [LockEvent::Lost(RESUME, "a".into())]);
    let mut others = EditLocks::new(&store);
    assert_eq!(others.open(RESUME, "a"), Status::Editing);
    locks.take_over(RESUME, "a");
    assert!(wait(&mut locks, &store, None).is_some());
}

fn change(kind: StoredKind, id: &str, revision: Option<u64>) -> Change {
    Change {
        kind,
        id: id.into(),
        revision,
    }
}

#[test]
fn tells_what_another_window_changed() {
    let (folder, store, _locks, mut other, id) = setup();
    let mut changes = Changes::new(&store);
    assert_eq!(changes.poll(), []);
    assert_eq!(other.ask("rename", &id), "true");
    assert_eq!(changes.poll(), [change(StoredKind::Resume, &id, Some(2))]);
    assert_eq!(changes.poll(), []);

    // A write of this window is no news to it, but one after it is.
    let revision = rename(&store, &id, "Mine").unwrap();
    changes.wrote(StoredKind::Resume, &id, Some(revision));
    assert_eq!(changes.poll(), []);
    let revision = rename(&store, &id, "Mine again").unwrap();
    changes.wrote(StoredKind::Resume, &id, Some(revision));
    assert_eq!(other.ask("rename", &id), "true");
    assert_eq!(changes.poll(), [change(StoredKind::Resume, &id, Some(5))]);

    // A file that is damaged, or a folder that is gone for a moment.
    let path = store.resume_path(&id);
    let good = fs::read(&path).unwrap();
    fs::write(&path, &good[..good.len() / 2]).unwrap();
    assert_eq!(changes.poll(), []);
    fs::write(&path, good).unwrap();
    assert_eq!(changes.poll(), []);
    let away = folder.0.join("away");
    fs::rename(folder.0.join("resumes"), &away).unwrap();
    assert_eq!(changes.poll(), []);
    fs::rename(&away, folder.0.join("resumes")).unwrap();
    assert_eq!(changes.poll(), []);

    assert_eq!(other.ask("delete", &id), "true");
    assert_eq!(changes.poll(), [change(StoredKind::Resume, &id, None)]);
    assert_eq!(changes.poll(), []);
}

/// The splash makes the changes, and the lists are read a moment later.
#[test]
fn tells_a_save_between_the_start_and_the_first_look() {
    let (_folder, store, _locks, mut other, id) = setup();
    let mut changes = Changes::new(&store);
    store.load().unwrap();
    assert_eq!(other.ask("rename", &id), "true");
    assert_eq!(store.load().unwrap().resumes[0].revision, Some(2));
    assert_eq!(changes.poll(), [change(StoredKind::Resume, &id, Some(2))]);
}

#[test]
fn tells_a_profile_from_its_applications() {
    let (_folder, store) = Folder::new();
    let profile: Profile = serde_json::from_value(json!({
        "id": "p", "name": "P", "createdAt": "2026-01-01T00:00:00.000Z",
        "updatedAt": "2026-01-01T00:00:00.000Z", "summary": Value::Null,
        "header": sample("en", "Test").header,
    }))
    .unwrap();
    let mut changes = Changes::new(&store);
    let profile = store.save_profile(&profile, None).unwrap();
    assert_eq!(changes.poll(), [change(StoredKind::Profile, "p", Some(1))]);

    let application = Application::new("p");
    let written = store
        .save_application(&profile, &application, None)
        .unwrap();
    let id = application.id.as_str();
    assert_eq!(
        changes.poll(),
        [change(StoredKind::Application, id, Some(1))]
    );
    store.save_application(&profile, &written, Some(1)).unwrap();
    changes.wrote(StoredKind::Application, id, Some(2));
    assert_eq!(changes.poll(), []);
    store.delete_application("p", id).unwrap();
    assert_eq!(changes.poll(), [change(StoredKind::Application, id, None)]);
    store.save_profile(&profile, Some(1)).unwrap();
    assert_eq!(changes.poll(), [change(StoredKind::Profile, "p", Some(2))]);
}
