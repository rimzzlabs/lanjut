//! The move of the documents from the older Lanjut. The files in
//! `fixtures/older` are what the real 0.26.2 and 1.8.2 wrote with invented
//! résumés, and `dump.json` is what their own web view read from them.
//! `running` is from a moment in which the app still ran, and `closed` from
//! after it ended. The `mac-` ones are from macOS, and the others from Linux.
//! Both systems read both.

mod common;

use lanjut_core::older::steps::climb;
use lanjut_core::store::Problem;
use serde_json::{Value, json};

/// The ids of new links are random, so they become their place in the list.
fn with_known_ids(mut doc: Value) -> Value {
    let links = doc["header"]["links"].as_array().cloned();
    let mut text = doc.to_string();
    for (at, link) in links.iter().flatten().enumerate() {
        if let Some(id) = link["id"].as_str().filter(|id| !id.is_empty()) {
            text = text.replace(id, &format!("link-{at}"));
        }
    }
    doc = serde_json::from_str(&text).unwrap();
    doc
}

#[test]
fn each_step_gives_what_the_web_app_gives() {
    let cases = common::read("tests/fixtures/older/steps.txt");
    let mut versions = Vec::new();
    for case in cases.lines() {
        let case: Value = serde_json::from_str(case).unwrap();
        let name = common::text(&case, "name");
        versions.push(case["before"]["schemaVersion"].as_u64().unwrap());
        let after = climb(case["before"].clone()).unwrap();
        assert_eq!(
            with_known_ids(after),
            with_known_ids(case["after"].clone()),
            "{name}"
        );
    }
    for version in 23..=28 {
        assert!(versions.contains(&version), "no case for {version}");
    }
}

#[test]
fn a_document_of_another_time_is_refused() {
    let at = |version: u64| climb(json!({ "schemaVersion": version }));
    assert_eq!(at(22), Err(Problem::Older(22)));
    assert_eq!(at(29), Err(Problem::Newer(29)));
    assert!(matches!(climb(json!({})), Err(Problem::Unreadable(_))));
    assert!(matches!(climb(json!([])), Err(Problem::Unreadable(_))));
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
mod with_files {
    use std::fs;
    use std::io::{Read as _, Write as _};
    use std::path::{Path, PathBuf};
    use std::time::{Duration, SystemTime};

    use lanjut_core::model::{Resume, sample};
    use lanjut_core::older::{self, Found, files};
    use lanjut_core::store::Store;

    use super::*;

    const VERSIONS: [&str; 4] = ["0.26.2", "1.8.2", "mac-0.26.2", "mac-1.8.2"];
    const STATES: [&str; 2] = ["running", "closed"];

    struct Place(PathBuf);

    impl Drop for Place {
        fn drop(&mut self) {
            fs::remove_dir_all(&self.0).unwrap();
        }
    }

    impl Place {
        fn new() -> Self {
            let id = lanjut_core::model::new_id();
            let place = Self(std::env::temp_dir().join(format!("lanjut-older-{id}")));
            fs::create_dir_all(place.0.join("new")).unwrap();
            place
        }

        fn store(&self) -> Store {
            Store::open(self.0.join("new")).unwrap()
        }

        /// Puts the files of an older app here, and gives its folder.
        fn older(&self, version: &str) -> PathBuf {
            let path = format!(
                "{}/tests/fixtures/older/{version}.zip",
                env!("CARGO_MANIFEST_DIR")
            );
            let folder = self.0.join(version);
            zip::ZipArchive::new(fs::File::open(path).unwrap())
                .unwrap()
                .extract(&folder)
                .unwrap();
            folder
        }

        fn read(&self, folder: &Path) -> Found {
            files::documents(folder, &self.0.join("new")).unwrap()
        }
    }

    fn dump(folder: &Path) -> Value {
        serde_json::from_slice(&fs::read(folder.join("dump.json")).unwrap()).unwrap()
    }

    fn all_files(folder: &Path) -> Vec<(PathBuf, Vec<u8>)> {
        let mut all = Vec::new();
        for file in fs::read_dir(folder).unwrap().flatten() {
            let path = file.path();
            if path.is_dir() {
                all.extend(all_files(&path));
            } else {
                all.push((path.clone(), fs::read(path).unwrap()));
            }
        }
        all.sort();
        all
    }

    /// Every folder and file with its time, and the bytes of the files.
    fn state_of(folder: &Path) -> Vec<(PathBuf, SystemTime, Option<Vec<u8>>)> {
        let time = |path: &Path| fs::metadata(path).unwrap().modified().unwrap();
        let mut all = vec![(folder.to_owned(), time(folder), None)];
        for file in fs::read_dir(folder).unwrap().flatten() {
            let path = file.path();
            if path.is_dir() {
                all.extend(state_of(&path));
            } else {
                all.push((path.clone(), time(&path), Some(fs::read(path).unwrap())));
            }
        }
        all.sort();
        all
    }

    /// Gives each file and folder a time long ago, so a write shows.
    fn make_old(folder: &Path) {
        let then = SystemTime::UNIX_EPOCH + Duration::from_secs(1_000_000_000);
        for (path, ..) in state_of(folder) {
            fs::File::open(path).unwrap().set_modified(then).unwrap();
        }
    }

    #[test]
    fn a_whole_move_changes_no_byte_and_no_time_of_the_older_app() {
        for version in VERSIONS {
            for state in STATES {
                let place = Place::new();
                let (folder, store) = (place.older(version).join(state), place.store());
                make_old(&folder);
                let before = state_of(&folder);
                assert!(!files::preferences(&folder, store.root()).is_empty());
                assert_eq!(store.bring_older(&place.read(&folder)).unwrap().resumes, 4);
                assert!(before == state_of(&folder), "{version} {state} changed");
                // And no copy of it stays in the library.
                let left = fs::read_dir(store.root()).unwrap().flatten();
                let mut left = left.map(|file| file.file_name().to_string_lossy().into_owned());
                assert!(!left.any(|name| name.starts_with("older-copy")));
            }
        }
    }

    #[test]
    fn a_large_photo_comes_over_whole() {
        for version in ["mac-0.26.2", "mac-1.8.2"] {
            let place = Place::new();
            let folder = place.older(version);
            let (dump, store) = (dump(&folder), place.store());
            store
                .bring_older(&place.read(&folder.join("closed")))
                .unwrap();
            let all = dump["resumes"].as_array().unwrap();
            let before = all.iter().find(|one| one[0] == "big-photo").unwrap();
            let before = before[1]["header"]["photo"].as_str().unwrap();
            // SQLite spreads it over many pages.
            assert!(before.len() > 80_000);
            let after = resume(&store, "big-photo").header.photo;
            assert!(after.as_deref() == Some(before), "{version}");
        }
    }

    fn database(folder: &Path) -> PathBuf {
        let mut files = all_files(folder).into_iter().map(|(path, _)| path);
        files
            .find(|path| path.ends_with("IndexedDB.sqlite3"))
            .unwrap()
    }

    #[test]
    fn reads_what_the_web_view_read() {
        let place = Place::new();
        for version in VERSIONS {
            let folder = place.older(version);
            let dump = dump(&folder);
            for state in STATES {
                let folder = folder.join(state);
                let before = all_files(&folder);
                let found = place.read(&folder);
                assert!(!found.open && !found.damaged, "{version} {state}");
                let mut count = 0;
                for (store, records) in dump.as_object().unwrap() {
                    for record in records.as_array().into_iter().flatten() {
                        let (key, value) = (record[0].as_str().unwrap(), &record[1]);
                        let mut read = found.records.iter();
                        let read = read.find(|one| one.store == *store && one.key == key);
                        let read = &read.unwrap_or_else(|| panic!("no {store} {key}")).value;
                        count += 1;
                        if key == "strange" {
                            assert!(read.is_err(), "a map is no document");
                        } else {
                            assert_eq!(read.as_ref().unwrap(), value, "{version} {store} {key}");
                        }
                    }
                }
                assert_eq!(found.records.len(), count, "{version} {state}");
                assert!(before == all_files(&folder), "{version} {state} changed");
            }
        }
    }

    #[test]
    fn reads_the_preferences() {
        let place = Place::new();
        for version in VERSIONS {
            for state in STATES {
                let folder = place.older(version).join(state);
                let read = files::preferences(&folder, &place.0);
                // The web view writes a change a moment later, so the running
                // app had not written the last ones yet.
                let (theme, language) = match state {
                    "running" => (None, "en"),
                    _ => (Some("dark"), "fr"),
                };
                let found = read.get("theme").map(String::as_str);
                assert_eq!(found, theme, "{version} {state}");
                let wanted = json!({ "state": { "locale": language }, "version": 1 });
                let sidebar: Value = serde_json::from_str(&read["lanjut:sidebar"]).unwrap();
                assert_eq!(sidebar, wanted, "{version} {state}");
            }
        }
    }

    /// The documents that this app reads, and the ones that it only keeps.
    const READ: [&str; 2] = ["big-photo", "shared"];
    const KEPT: [&str; 4] = ["too-old", "too-new", "strange", "short"];

    fn resume(store: &Store, id: &str) -> Resume {
        store.read_resume(id).unwrap().unwrap().unwrap()
    }

    #[test]
    fn every_document_comes_over_and_the_strange_ones_are_kept() {
        for version in VERSIONS {
            let place = Place::new();
            let folder = place.older(version);
            let (dump, store) = (dump(&folder), place.store());
            let came = store
                .bring_older(&place.read(&folder.join("running")))
                .unwrap();
            assert_eq!((came.resumes, came.unreadable), (4, 4), "{version}");
            assert!(older::is_done(&store));
            let library = store.load().unwrap();
            assert_eq!(library.profiles.len(), 2);
            let active = came.active.unwrap();
            assert!(library.profiles.iter().any(|profile| profile.id == active));
            for record in dump["resumes"].as_array().unwrap() {
                let (id, before) = (record[0].as_str().unwrap(), &record[1]);
                let raw = store.root().join("older/resumes");
                assert!(
                    fs::read_dir(raw)
                        .unwrap()
                        .flatten()
                        .any(|file| file.file_name().to_string_lossy().starts_with(id)),
                    "{id} is not kept as it was"
                );
                if KEPT.contains(&id) {
                    assert!(store.read_resume(id).unwrap().unwrap().is_err(), "{id}");
                    continue;
                }
                let after = serde_json::to_value(resume(&store, id)).unwrap();
                let wanted = climb(before.clone()).unwrap();
                let (mut after, mut wanted) = (with_known_ids(after), with_known_ids(wanted));
                // The store counts its own writes.
                after["revision"].take();
                wanted["revision"].take();
                assert_eq!(after, wanted, "{version} {id}");
            }
            assert!(
                READ.iter()
                    .all(|id| store.read_resume(id).unwrap().is_some())
            );
            let mut titles: Vec<_> = library.bad_files.iter().map(|bad| &bad.title).collect();
            titles.sort();
            let mut wanted: Vec<Option<String>> = Vec::new();
            for record in dump["resumes"].as_array().unwrap() {
                if KEPT.contains(&record[0].as_str().unwrap()) {
                    wanted.push(record[1]["title"].as_str().map(Into::into));
                }
            }
            wanted.sort();
            assert!(titles.iter().copied().eq(&wanted), "{titles:?} {wanted:?}");
            let crumbs = &dump["leftovers"][0];
            let crumbs = (crumbs[0].as_str().unwrap(), &crumbs[1]["items"]);
            assert_eq!(json!(store.leftovers(crumbs.0)), *crumbs.1);
        }
    }

    #[test]
    fn a_second_move_makes_no_second_copy_and_a_deleted_one_stays_away() {
        let place = Place::new();
        let store = place.store();
        let mut found = place.read(&place.older("1.8.2").join("closed"));
        found.open = true;
        assert!(store.bring_older(&found).unwrap().open);
        assert!(!older::is_done(&store), "the older app can still write");
        store.delete_resume("shared").unwrap();
        // The older app was closed after one more edit.
        let edited = found.records.iter_mut().find(|one| one.key == "big-photo");
        let edited = edited.unwrap().value.as_mut().unwrap();
        edited["title"] = "The last edit".into();
        edited["updatedAt"] = "2999-01-01T00:00:00.000Z".into();
        found.open = false;
        let came = store.bring_older(&found).unwrap();
        assert_eq!((came.resumes, came.unreadable), (1, 0));
        assert!(older::is_done(&store));
        assert!(store.read_resume("shared").unwrap().is_none());
        assert_eq!(resume(&store, "big-photo").title, "The last edit");
        assert_eq!(store.load().unwrap().resumes.len(), 3);
    }

    #[test]
    fn a_move_that_was_stopped_starts_again() {
        let place = Place::new();
        let store = place.store();
        let found = place.read(&place.older("0.26.2").join("running"));
        store.bring_older(&found).unwrap();
        let wanted = all_files(&store.root().join("resumes"));
        // A stop before the end leaves some files and no mark.
        fs::remove_file(store.root().join("older.json")).unwrap();
        store.delete_resume("shared").unwrap();
        assert!(older::is_first(&store));
        assert_eq!(store.bring_older(&found).unwrap().resumes, 1);
        let paths = |all: &[(PathBuf, Vec<u8>)]| -> Vec<PathBuf> {
            all.iter().map(|(path, _)| path.clone()).collect()
        };
        let again = all_files(&store.root().join("resumes"));
        assert_eq!(paths(&again), paths(&wanted));
    }

    #[test]
    fn the_newer_edit_stays_in_a_library_that_is_not_empty() {
        let place = Place::new();
        let store = place.store();
        let found = place.read(&place.older("1.8.2").join("closed"));
        let own = sample("en", "Made here");
        store.save_resume(&own, None).unwrap();
        let mut newer = sample("en", "Edited here");
        newer.id = "big-photo".into();
        newer.updated_at = "2999-01-01T00:00:00.000Z".into();
        store.save_resume(&newer, None).unwrap();
        let mut old = sample("en", "From before");
        old.id = "shared".into();
        old.updated_at = "2001-01-01T00:00:00.000Z".into();
        store.save_resume(&old, None).unwrap();
        assert_eq!(store.bring_older(&found).unwrap().resumes, 3);
        assert_eq!(resume(&store, "big-photo").title, "Edited here");
        assert_eq!(resume(&store, "shared").title, "One part twice");
        let library = store.load().unwrap();
        assert_eq!(library.resumes.len(), 5);
        // The résumé from here still has a profile that is here.
        let owner = resume(&store, &own.id).profile_id.unwrap();
        assert!(library.profiles.iter().any(|profile| profile.id == owner));
    }

    #[test]
    fn a_version_without_profiles_gets_the_guest() {
        let place = Place::new();
        let store = place.store();
        let mut found = place.read(&place.older("0.26.2").join("closed"));
        found.records.retain(|record| record.store == "resumes");
        assert_eq!(store.bring_older(&found).unwrap().resumes, 4);
        let library = store.load().unwrap();
        assert_eq!(library.profiles.len(), 1);
        assert!(library.profiles[0].is_guest());
        assert_eq!(library.owned("guest").len(), 4);
    }

    #[test]
    fn a_damaged_database_gives_the_documents_that_it_still_has() {
        for version in ["1.8.2", "mac-1.8.2"] {
            damage(version);
        }
    }

    fn damage(version: &str) {
        let place = Place::new();
        let folder = place.older(version).join("closed");
        // The newest pages beside the database would hide the damage.
        fs::remove_file(files_beside(&database(&folder))).ok();
        let whole = place.read(&folder).records.len();
        let path = database(&folder);
        let bytes = fs::read(&path).unwrap();
        let (mut least, mut damaged) = (whole, 0);
        for page in 1..bytes.len() / 4096 {
            let mut wrong = bytes.clone();
            wrong[page * 4096..(page + 1) * 4096].fill(0xa5);
            fs::write(&path, wrong).unwrap();
            let found = place.read(&folder);
            if found.damaged {
                damaged += 1;
                least = least.min(found.records.len());
            } else {
                // The page belongs to an index or to a text, and no record is gone.
                assert_eq!(found.records.len(), whole, "page {page}");
            }
        }
        assert!(damaged > 0);
        println!("{damaged} pages, and at least {least} of {whole} records");
        for bytes in [&b"no database"[..], &[]] {
            fs::write(&path, bytes).unwrap();
            let found = place.read(&folder);
            assert!(found.damaged && found.records.is_empty());
            let store = place.store();
            assert!(store.bring_older(&found).unwrap().damaged);
            assert!(!older::is_done(&store));
        }
    }

    fn files_beside(database: &Path) -> PathBuf {
        database.with_file_name("IndexedDB.sqlite3-wal")
    }

    #[test]
    fn a_database_that_another_program_holds_is_open() {
        for version in ["1.8.2", "mac-1.8.2"] {
            let place = Place::new();
            let folder = place.older(version).join("running");
            let preferences = all_files(&folder).into_iter().map(|(path, _)| path);
            let preferences = preferences.filter(|path| {
                path.ends_with("localstorage.sqlite3")
                    || path.extension().is_some_and(|one| one == "localstorage")
            });
            let databases: Vec<_> = preferences.chain([database(&folder)]).collect();
            assert_eq!(databases.len(), 2, "{version}");
            for path in databases {
                let held = hold(&path);
                let found = place.read(&folder);
                assert!(found.open, "{}", path.display());
                assert!(!found.records.is_empty());
                drop(held);
            }
            assert!(!place.read(&folder).open, "{version}");
        }
    }

    /// Another process with the database open, as the older app is.
    fn hold(path: &Path) -> Held {
        let hold = "import sqlite3,sys\n\
            c=sqlite3.connect(sys.argv[1]); c.execute('select count(*) from sqlite_master').fetchall()\n\
            print('open',flush=True); sys.stdin.read()";
        let mut child = std::process::Command::new("python3")
            .args(["-I", "-c", hold])
            .arg(path)
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .spawn()
            .unwrap();
        let mut said = [0; 4];
        child
            .stdout
            .as_mut()
            .unwrap()
            .read_exact(&mut said)
            .unwrap();
        Held(child)
    }

    struct Held(std::process::Child);

    impl Drop for Held {
        fn drop(&mut self) {
            let mut input = self.0.stdin.take().unwrap();
            input.flush().unwrap();
            drop(input);
            self.0.wait().unwrap();
        }
    }

    #[test]
    fn no_folder_and_an_empty_one_leave_no_trace() {
        let place = Place::new();
        let store = place.store();
        for folder in ["nowhere", "new"] {
            let found = place.read(&place.0.join(folder));
            assert_eq!(found, Found::default());
            store.bring_older(&found).unwrap();
            assert!(older::is_first(&store));
        }
    }
}
