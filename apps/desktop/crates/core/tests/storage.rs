use std::fs;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use lanjut_core::backup::parse_backup;
use lanjut_core::edit;
use lanjut_core::model::{Resume, SCHEMA_VERSION, sample};
use lanjut_core::session::Session;
use lanjut_core::store::{Problem, SaveError, Store, parse_resume};
use serde_json::{Value, json};

struct Folder(PathBuf);

impl Folder {
    fn new() -> (Self, Store) {
        let path = std::env::temp_dir().join(format!("lanjut-test-{}", nanoid::nanoid!()));
        let store = Store::open(&path).unwrap();
        (Self(path), store)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn on_disk(store: &Store, id: &str) -> Value {
    serde_json::from_slice(&fs::read(store.resume_path(id)).unwrap()).unwrap()
}

#[test]
fn unknown_fields_survive_at_every_level() {
    let mut value = serde_json::to_value(sample("en", "Test")).unwrap();
    value["future"] = json!({ "deep": [1, 2.5, null] });
    value["header"]["future"] = json!(1);
    value["header"]["fields"]["nickname"] = json!({ "kind": "plain", "value": "x", "future": 1 });
    value["header"]["links"][0]["future"] = json!(true);
    value["sections"][1]["future"] = json!("a");
    value["sections"][1]["entries"][0]["future"] = json!("b");
    value["sections"][1]["entries"][0]["fields"]["title"]["future"] = json!("c");
    value["sections"].as_array_mut().unwrap().push(json!({
        "id": "new", "type": "hologram", "title": "New", "entries": [], "future": 1
    }));
    let resume = parse_resume(&value.to_string()).unwrap();
    assert_eq!(serde_json::to_value(&resume).unwrap(), value);

    let (_folder, store) = Folder::new();
    store.save_resume(&resume, None).unwrap();
    let mut session = Session::stored(store.read_resume(&resume.id).unwrap().unwrap().unwrap());
    let section = session.resume().sections[1].clone();
    let ids = (section.id.as_str(), section.entries[0].id.as_str());
    session.edit(Instant::now(), |resume| {
        edit::set_plain(resume, ids, "title", "Changed");
    });
    session.save(&store).unwrap();

    value["sections"][1]["entries"][0]["fields"]["title"]["value"] = json!("Changed");
    value["updatedAt"] = json!(session.resume().updated_at);
    value["revision"] = json!(2);
    assert_eq!(on_disk(&store, &resume.id), value);
}

#[test]
fn a_file_of_another_version_or_a_broken_file_is_never_replaced() {
    let resume = sample("en", "Test");
    let with_version = |version: u64| {
        let mut value = serde_json::to_value(&resume).unwrap();
        value["schemaVersion"] = version.into();
        value.to_string()
    };
    let cases = [
        (with_version(SCHEMA_VERSION + 1), "newer"),
        (with_version(SCHEMA_VERSION - 1), "older"),
        ("{ not json".to_owned(), "unreadable"),
        (
            json!({ "schemaVersion": SCHEMA_VERSION }).to_string(),
            "unreadable",
        ),
    ];
    for (text, expected) in cases {
        let (_folder, store) = Folder::new();
        let path = store.resume_path(&resume.id);
        fs::write(&path, &text).unwrap();
        for revision in [None, Some(0), Some(1)] {
            let error = store.save_resume(&resume, revision).unwrap_err();
            let SaveError::Refused(problem) = error else {
                panic!("{expected}: {error:?}");
            };
            let kind = match problem {
                Problem::Newer(_) => "newer",
                Problem::Older(_) => "older",
                Problem::Unreadable(_) => "unreadable",
            };
            assert_eq!(kind, expected);
        }
        assert!(store.delete_resume(&resume.id).is_err());
        let library = store.load().unwrap();
        assert_eq!((library.resumes.len(), library.bad_files.len()), (0, 1));
        assert_eq!(fs::read_to_string(&path).unwrap(), text);
    }
}

#[test]
fn a_write_from_another_window_is_a_conflict_and_a_copy_keeps_the_work() {
    let (_folder, store) = Folder::new();
    let resume = sample("en", "Test");
    store.save_resume(&resume, None).unwrap();
    let open = || Session::stored(store.read_resume(&resume.id).unwrap().unwrap().unwrap());
    let (mut first, mut second) = (open(), open());
    first.edit(Instant::now(), |resume| resume.title = "First".into());
    second.edit(Instant::now(), |resume| resume.title = "Second".into());
    first.save(&store).unwrap();
    assert!(matches!(second.save(&store), Err(SaveError::Conflict)));
    assert!(second.is_dirty());
    assert_eq!(on_disk(&store, &resume.id)["title"], "First");

    let copy = second.save_as_copy(&store, "Second copy").unwrap();
    assert_ne!(copy.resume().id, resume.id);
    assert_eq!(store.load().unwrap().resumes.len(), 2);

    store.delete_resume(&resume.id).unwrap();
    first.edit(Instant::now(), |resume| resume.title = "Again".into());
    assert!(matches!(first.save(&store), Err(SaveError::Conflict)));
}

#[test]
fn a_save_leaves_no_temporary_file() {
    let (folder, store) = Folder::new();
    for title in ["one", "two"] {
        store.save_resume(&Resume::blank(title), None).unwrap();
    }
    let names: Vec<_> = fs::read_dir(folder.0.join("resumes"))
        .unwrap()
        .map(|file| file.unwrap().path())
        .collect();
    assert_eq!(names.len(), 2);
    assert!(names.iter().all(|path| path.extension().unwrap() == "json"));
}

#[test]
fn ids_that_a_file_name_cannot_hold_stay_apart() {
    let (_folder, store) = Folder::new();
    for id in ["Same", "same", "../../out", "con", "a/b", "a:b", "ü"] {
        let mut resume = Resume::blank(id);
        resume.id = id.into();
        store.save_resume(&resume, None).unwrap();
        assert!(
            store
                .resume_path(id)
                .starts_with(store.root().join("resumes"))
        );
    }
    assert_eq!(store.load().unwrap().resumes.len(), 7);
}

#[test]
fn undo_and_redo_walk_through_the_steps() {
    let mut session = Session::stored(Resume::blank("0"));
    let start = Instant::now();
    let title = |session: &Session| session.resume().title.clone();
    let rename = |session: &mut Session, seconds: u64, title: &str| {
        let at = start + Duration::from_secs(seconds);
        session.edit(at, |resume| resume.title = title.into())
    };
    assert!(!rename(&mut session, 0, "0"));
    assert!(!session.can_undo());
    for step in 1..=3 {
        assert!(rename(&mut session, step, &step.to_string()));
    }
    assert!(session.undo() && session.undo());
    assert_eq!(title(&session), "1");
    assert!(session.redo());
    assert_eq!(title(&session), "2");
    rename(&mut session, 9, "new");
    assert!(!session.can_redo());
    assert!(session.undo() && session.undo() && session.undo());
    assert_eq!(title(&session), "0");
    assert!(!session.undo());
}

#[test]
fn fast_edits_share_one_undo_step() {
    let mut session = Session::stored(Resume::blank(""));
    let start = Instant::now();
    for (index, title) in ["a", "ab", "abc"].into_iter().enumerate() {
        let at = start + Duration::from_millis(100 * index as u64);
        session.edit(at, |resume| resume.title = title.into());
    }
    session.end_step();
    session.edit(start + Duration::from_millis(400), |resume| {
        resume.title = "abcd".into();
    });
    session.undo();
    assert_eq!(session.resume().title, "abc");
    session.undo();
    assert_eq!(session.resume().title, "");
}

#[test]
fn an_undo_after_a_save_still_saves() {
    let (_folder, store) = Folder::new();
    let resume = Resume::blank("one");
    store.save_resume(&resume, None).unwrap();
    let mut session = Session::stored(store.read_resume(&resume.id).unwrap().unwrap().unwrap());
    session.edit(Instant::now(), |resume| resume.title = "two".into());
    session.save(&store).unwrap();
    session.undo();
    session.save(&store).unwrap();
    assert_eq!(on_disk(&store, &resume.id)["title"], "one");
    assert_eq!(on_disk(&store, &resume.id)["revision"], 3);
}

#[test]
fn a_backup_merges_and_deletes_nothing() {
    let text = include_str!("fixtures/backup-v3.json");
    let backups = parse_backup(text).unwrap();
    let (_folder, store) = Folder::new();
    store.save_resume(&Resume::blank("mine"), None).unwrap();
    let first = store.import_backup(&backups).unwrap();
    assert_eq!((first.added, first.applications), (2, 1));
    let again = store.import_backup(&backups).unwrap();
    assert_eq!((again.added, again.updated, again.kept), (0, 0, 2));

    let mut newer = backups;
    newer[0].resumes[0].title = "Newer".into();
    newer[0].resumes[0].updated_at = "2999-01-01T00:00:00.000Z".into();
    newer[0].profile.applications.clear();
    let third = store.import_backup(&newer).unwrap();
    assert_eq!((third.updated, third.kept), (1, 1));
    let library = store.load().unwrap();
    assert_eq!((library.resumes.len(), library.profiles.len()), (3, 2));
    assert_eq!(library.resumes[0].title, "Newer");
    let kept: usize = library.profiles.iter().map(|p| p.applications.len()).sum();
    assert_eq!(kept, 1);
}

#[test]
fn a_section_moves_without_a_change_to_its_content() {
    let mut resume = sample("en", "Test");
    let order = |resume: &Resume| -> Vec<String> {
        resume.sections.iter().map(|s| s.type_id.clone()).collect()
    };
    let before = resume.clone();
    let id = resume.sections[2].id.clone();
    edit::move_section(&mut resume, &id, true);
    assert_eq!(resume.sections[1], before.sections[2]);
    assert_eq!(resume.sections[2], before.sections[1]);
    edit::move_section(&mut resume, &id, true);
    assert_eq!(order(&resume)[0], "summary");
    edit::move_section(&mut resume, &id, false);
    assert_eq!(resume, before);
}

#[test]
fn a_file_that_changed_is_read_again() {
    let (_folder, store) = Folder::new();
    let resume = sample("en", "One");
    store.save_resume(&resume, None).unwrap();
    let path = store.resume_path(&resume.id);
    let title = || store.load().unwrap().resumes[0].title.clone();
    let write = |name: &str, age: u64| {
        let text = fs::read_to_string(&path).unwrap();
        let text = text.replacen(&title(), name, 1);
        fs::write(&path, text).unwrap();
        let file = fs::File::options().write(true).open(&path).unwrap();
        let time = std::time::SystemTime::now() - Duration::from_secs(age);
        file.set_modified(time).unwrap();
    };
    write("Two", 60);
    assert_eq!((title(), title()), ("Two".into(), "Two".into()));
    // As long as before, at another time.
    write("Six", 30);
    assert_eq!(title(), "Six");
    // Two writes at one time of the clock.
    write("Ten", 0);
    assert_eq!(title(), "Ten");
    fs::write(&path, "broken").unwrap();
    assert_eq!(store.load().unwrap().bad_files.len(), 1);
    fs::remove_file(&path).unwrap();
    assert!(store.load().unwrap().resumes.is_empty());
}
