//! Cover letters in a profile backup, against files that the web code writes.

mod common;

use common::{Folder, read};
use lanjut_core::application::applications_of;
use lanjut_core::backup::{BackupError, ProfileBackup, parse_backup};
use lanjut_core::backup_plan::plan_import;
use lanjut_core::backup_write::to_backup;
use lanjut_core::store::{SaveError, Store};
use serde_json::{Value, json};

const LATER: &str = "2999-01-01T00:00:00.000Z";

fn file(version: u64) -> String {
    read(&format!("tests/fixtures/backup-v{version}.json"))
}

fn backup() -> Vec<ProfileBackup> {
    parse_backup(&file(4)).unwrap()
}

/// The file with one change in its only letter.
fn with_letter(change: impl FnOnce(&mut Value)) -> Result<Vec<ProfileBackup>, BackupError> {
    let mut file: Value = serde_json::from_str(&file(4)).unwrap();
    change(&mut file["profiles"][0]["resumes"][0]["letters"]);
    parse_backup(&file.to_string())
}

fn restored(backups: &[ProfileBackup]) -> (Folder, Store) {
    let folder = Folder::new();
    let store = Store::open(&folder.0).unwrap();
    let plans = plan_import(backups, &store.load().unwrap());
    assert_eq!(store.apply_import(&plans).unwrap(), []);
    (folder, store)
}

#[test]
fn every_version_of_a_backup_still_restores() {
    for version in 1..=4 {
        let backups = parse_backup(&file(version)).unwrap();
        assert_eq!(backups[0].resumes.len(), 2, "version {version}");
        let letters = usize::from(version == 4);
        assert_eq!(backups[0].letters.len(), letters, "version {version}");
        let jobs = usize::from(version >= 3);
        assert_eq!(backups[0].profile.applications.len(), jobs);
        restored(&backups);
    }
    let mut newer: Value = serde_json::from_str(&file(4)).unwrap();
    newer["version"] = 5.into();
    newer["profiles"][0]["extra"] = true.into();
    let read = parse_backup(&newer.to_string());
    assert_eq!(read, Err(BackupError::NewerVersion));
}

#[test]
fn an_older_version_with_letters_in_it_is_damaged() {
    for (place, value) in [("letters", json!([])), ("letterId", json!("x"))] {
        let mut old: Value = serde_json::from_str(&file(3)).unwrap();
        let profile = &mut old["profiles"][0];
        let holder = match place {
            "letters" => &mut profile["resumes"][0],
            _ => &mut profile["applications"][0],
        };
        holder[place] = value;
        assert_eq!(parse_backup(&old.to_string()), Err(BackupError::Invalid));
    }
}

#[test]
fn a_damaged_letter_refuses_the_whole_file() {
    let fields: [(&str, Value); 12] = [
        ("id", "".into()),
        ("title", Value::Null),
        ("date", "2026-02-31".into()),
        ("date", "2026-2-3".into()),
        ("date", "é026-02-0".into()),
        ("createdAt", "soon".into()),
        ("recipient", json!({ "name": "Ana" })),
        ("greeting", 1.into()),
        ("body", 1.into()),
        ("body", Value::Null),
        ("header", json!({})),
        ("resumeId", "r".into()),
    ];
    for (key, value) in fields {
        let read = with_letter(|letters| letters[0][key] = value.clone());
        assert_eq!(read, Err(BackupError::Invalid), "{key}: {value}");
    }
    let twice = with_letter(|letters| {
        let first = letters[0].clone();
        letters.as_array_mut().unwrap().push(first);
    });
    assert_eq!(twice, Err(BackupError::Invalid));
    let missing = with_letter(|letters| *letters = Value::Null);
    assert_eq!(missing, Err(BackupError::Invalid));
    let leap = with_letter(|letters| letters[0]["date"] = "2028-02-29".into());
    assert_eq!(leap.unwrap()[0].letters[0].date, "2028-02-29");
}

#[test]
fn a_letter_goes_through_a_device_and_back_into_the_same_file() {
    let backups = backup();
    let (_folder, store) = restored(&backups);
    let library = store.load().unwrap();
    assert_eq!((library.letters.len(), library.bad_letters.len()), (1, 0));
    let owner = &library
        .profiles
        .iter()
        .find(|item| item.id == "profile-one");
    let mut again = library.backup_of(owner.unwrap());
    // The order of the library is its own.
    again.resumes.sort_by_key(|resume| {
        let is_same = |item: &lanjut_core::model::Resume| item.id == resume.id;
        backups[0].resumes.iter().position(is_same)
    });
    assert_eq!(to_backup(&[again], LATER), to_backup(&backups[..1], LATER));
    let job = applications_of(&library.profiles[0]).remove(0);
    assert_eq!(job.letter_id.as_deref(), Some("letter-one"));
}

#[test]
fn the_newer_copy_of_a_letter_stays_and_nothing_unknown_is_lost() {
    let mut backups = backup();
    let (folder, store) = restored(&backups);
    let mut mine = store.read_letter("letter-one").unwrap().unwrap().unwrap();
    assert_eq!(mine.revision, Some(1));
    mine.title = "Mine".into();
    mine.updated_at = "2026-06-01T00:00:00.000Z".into();
    mine.extra.insert("future".into(), json!({ "deep": [1] }));
    mine.recipient.extra.insert("phone".into(), "1".into());
    assert_eq!(store.save_letter(&mine, Some(1)).unwrap(), 2);
    let late = store.save_letter(&mine, Some(1));
    assert!(matches!(late, Err(SaveError::Conflict)));

    let plans = plan_import(&backups, &store.load().unwrap());
    assert!(!plans.iter().any(|plan| plan.changes_device()));

    backups[0].letters[0].updated_at = LATER.into();
    let plans = plan_import(&backups, &store.load().unwrap());
    assert!(plans[0].changes_device());
    assert_eq!(store.apply_import(&plans).unwrap(), []);
    let now = store.read_letter("letter-one").unwrap().unwrap().unwrap();
    assert_eq!((now.title.as_str(), now.revision), ("", Some(3)));
    assert_eq!(now.extra["future"], json!({ "deep": [1] }));
    assert_eq!(now.recipient.extra["phone"], "1");

    // A letter that only a newer Lanjut reads is never replaced.
    let path = std::fs::read_dir(folder.0.join("letters")).unwrap().next();
    let path = path.unwrap().unwrap().path();
    let newer = r#"{ "id": "letter-one", "schemaVersion": 2, "body": 7 }"#;
    std::fs::write(&path, newer).unwrap();
    let library = store.load().unwrap();
    assert_eq!((library.letters.len(), library.bad_letters.len()), (0, 1));
    let refused = store
        .apply_import(&plan_import(&backups, &library))
        .unwrap();
    assert_eq!(refused[0].0, "letter-one");
    assert_eq!(std::fs::read_to_string(&path).unwrap(), newer);
}

#[test]
fn a_letter_without_its_resume_is_not_written() {
    let folder = Folder::new();
    let store = Store::open(&folder.0).unwrap();
    let orphan = backup().remove(0).letters.remove(0);
    let result = store.save_letter(&orphan, None);
    assert!(matches!(result, Err(SaveError::Conflict)));
    assert!(store.load().unwrap().letters.is_empty());
}

#[test]
fn a_hostile_letter_never_ends_the_app() {
    let whole = file(4);
    let at = whole.find("\"letters\"").unwrap();
    let ends = (at..whole.len()).filter(|end| whole.is_char_boundary(*end));
    for end in ends.step_by(7) {
        assert!(parse_backup(&whole[..end]).is_err());
    }
    let odd = [
        "\u{0}".into(),
        "\u{202e}[a](b".into(),
        "- \n1. \n**".repeat(500),
        "[".repeat(5_000),
        "字\u{301}👩‍💻\u{2028}".repeat(50),
    ];
    for text in odd {
        let read = with_letter(|letters| {
            for key in ["title", "subject", "greeting", "body", "closing"] {
                letters[0][key] = text.clone().into();
            }
            letters[0]["recipient"]["name"] = text.clone().into();
        });
        let backups = read.unwrap();
        let written = to_backup(&backups, LATER);
        let again = parse_backup(&written).unwrap();
        assert_eq!(again[0].letters[0].greeting.as_deref(), Some(text.as_str()));
        restored(&again);
    }
}
