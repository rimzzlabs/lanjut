//! What happens to the profiles on disk as the person adds, deletes, and
//! restores them.

mod common;

use common::Folder;
use lanjut_core::backup::Profile;
use lanjut_core::backup::parse_backup;
use lanjut_core::backup_plan::plan_import;
use lanjut_core::backup_write::to_backup;
use lanjut_core::model::{Resume, now_iso};
use lanjut_core::profiles::GUEST;
use lanjut_core::store::{Library, Store};

/// What is on disk, with the guest while no profile is saved.
fn library(store: &Store) -> Library {
    let mut library = store.load().unwrap();
    if library.profiles.is_empty() {
        library.profiles.push(Profile::guest());
    }
    library
}

fn resume(store: &Store, title: &str, profile: Option<&str>) -> Resume {
    let mut resume = Resume::blank(title);
    resume.profile_id = profile.map(Into::into);
    store.save_resume(&resume, None).unwrap();
    resume
}

fn person(name: &str) -> Profile {
    let mut profile = Profile::new(name);
    profile.header.fields.set_plain("firstName", name);
    profile
}

#[test]
fn a_new_profile_leaves_the_resumes_of_the_guest_with_the_guest() {
    let folder = Folder::new();
    let store = Store::open(&folder.0).unwrap();
    resume(&store, "Mine", None);
    let before = library(&store);
    let mut ada = person("Ada");
    ada.created_at = "2100-01-01T00:00:00.000Z".into();
    store.add_profile(&before, &ada).unwrap();
    let after = library(&store);
    assert_eq!(after.profiles.len(), 2);
    assert_eq!(after.owned(GUEST).len(), 1);
    assert!(after.owned(&ada.id).is_empty());
}

#[test]
fn a_deleted_profile_gives_its_resumes_away() {
    let folder = Folder::new();
    let store = Store::open(&folder.0).unwrap();
    let (ada, alan) = (person("Ada"), person("Alan"));
    store.save_profile(&ada, None).unwrap();
    store.save_profile(&alan, None).unwrap();
    let kept = resume(&store, "Hers", Some(&ada.id));
    let ids = [ada.id];
    store
        .remove_profiles(&library(&store), &ids, &alan.id)
        .unwrap();
    let after = library(&store);
    assert_eq!(after.profiles.len(), 1);
    assert_eq!(after.owned(&alan.id)[0].updated_at, kept.updated_at);
}

#[test]
fn a_restore_on_a_new_device_leaves_no_guest() {
    let folder = Folder::new();
    let store = Store::open(&folder.0).unwrap();
    let ada = person("Ada");
    store.save_profile(&ada, None).unwrap();
    resume(&store, "Hers", Some(&ada.id));
    let source = library(&store);
    let file = to_backup(&[source.backup_of(&source.profiles[0])], &now_iso());

    let target = Folder::new();
    let store = Store::open(&target.0).unwrap();
    let here = library(&store);
    let plans = plan_import(&parse_backup(&file).unwrap(), &here);
    assert!(plans[0].changes_device());
    assert!(store.restore(&here, &plans).unwrap().is_empty());
    let after = library(&store);
    assert_eq!(after.profiles.len(), 1);
    assert_eq!(after.owned(&ada.id).len(), 1);
    let again = plan_import(&parse_backup(&file).unwrap(), &after);
    assert!(!again[0].changes_device());
}

#[test]
fn a_restore_keeps_the_resumes_of_this_device_where_they_show() {
    let folder = Folder::new();
    let store = Store::open(&folder.0).unwrap();
    resume(&store, "Mine", None);
    let mut older = person("Ada");
    older.created_at = "2020-01-01T00:00:00.000Z".into();
    let source = Library {
        profiles: vec![older.clone()],
        ..Library::default()
    };
    let file = to_backup(&[source.backup_of(&older)], &now_iso());
    let here = library(&store);
    let plans = plan_import(&parse_backup(&file).unwrap(), &here);
    store.restore(&here, &plans).unwrap();
    let after = library(&store);
    assert_eq!(after.owned(GUEST).len(), 1);
    assert!(after.owned(&older.id).is_empty());
}

/// A backup that the code of Lanjut 1.8.4 wrote, with an invented person: a
/// plain résumé, and one with a photo and every kind of section.
#[test]
fn a_backup_of_the_older_app_restores_whole() {
    let file = common::read("tests/fixtures/backup-1.8.json");
    restores_all(&file, 2);
}

fn restores_all(file: &str, count: usize) {
    let folder = Folder::new();
    let store = Store::open(&folder.0).unwrap();
    let here = library(&store);
    let plans = plan_import(&parse_backup(file).unwrap(), &here);
    assert!(store.restore(&here, &plans).unwrap().is_empty());
    let after = library(&store);
    assert!(after.bad_files.is_empty());
    assert_eq!(after.profiles.len(), 1);
    assert_eq!(after.owned(&after.profiles[0].id).len(), count);
    let photo = |resume: &std::sync::Arc<Resume>| resume.header.photo.is_some();
    assert_eq!(after.resumes.iter().filter(|one| photo(one)).count(), 1);
}
