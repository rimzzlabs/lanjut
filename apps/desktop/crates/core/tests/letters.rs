//! A cover letter on disk and in its session: what happens to it with its
//! résumé, with another window, and with an undo. The cases are the ones of
//! `apps/web/tests/letter-session.test.ts`, `letter-address.test.ts`,
//! `undo-history.test.ts`, and `packages/resume/tests/letters-db.test.ts`.

mod common;

use std::fs;
use std::time::{Duration, Instant};

use common::Folder;
use lanjut_core::application::Application;
use lanjut_core::backup::Profile;
use lanjut_core::letter::{Letter, is_day, today};
use lanjut_core::model::{Resume, sample};
use lanjut_core::session::{LetterSession, Session, StepKind, StepOwner, step_owner};
use lanjut_core::store::changes::{Changes, StoredKind};
use lanjut_core::store::{Problem, SaveError, Store};
use serde_json::{Value, json};

const DAY: &str = "2026-05-01";

fn setup() -> (Folder, Store, Resume) {
    let folder = Folder::new();
    let store = Store::open(&folder.0).unwrap();
    let resume = sample("en", "Mine");
    store.save_resume(&resume, None).unwrap();
    (folder, store, resume)
}

fn saved(store: &Store, resume: &Resume, company: &str) -> Letter {
    let mut letter = Letter::new(&resume.id, DAY, None);
    letter.recipient.company = company.into();
    store.save_letter(&letter, None).unwrap();
    stored(store, &letter.id)
}

fn stored(store: &Store, id: &str) -> Letter {
    store.read_letter(id).unwrap().unwrap().unwrap()
}

fn is_gone(store: &Store, id: &str) -> bool {
    store.read_letter(id).unwrap().is_none()
}

fn typed(session: &mut LetterSession, text: &str) {
    session.end_step();
    session.edit(Instant::now(), |letter| {
        letter.recipient.company = text.into();
    });
}

/// The file of a letter, changed in a way that this version does not make.
fn rewrite(folder: &Folder, id: &str, change: impl Fn(&mut Value)) {
    for file in fs::read_dir(folder.0.join("letters")).unwrap() {
        let path = file.unwrap().path();
        let mut letter: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        if letter["id"] == *id {
            change(&mut letter);
            fs::write(path, letter.to_string()).unwrap();
        }
    }
}

#[test]
fn a_new_letter_holds_only_what_is_true() {
    let mut job = Application::new("p");
    job.company = " Acme ".into();
    job.role = "\u{a0}Lead\n".into();
    let letter = Letter::new("r", DAY, Some(&job));
    assert_eq!(letter.recipient.company, "Acme");
    assert_eq!(letter.subject_role.as_deref(), Some("Lead"));
    assert_eq!((letter.title.as_str(), letter.date.as_str()), ("", DAY));
    let texts = [&letter.subject, &letter.greeting, &letter.closing];
    assert!(texts.iter().all(|text| text.is_none()));
    assert!(letter.body.is_none() && letter.signature.is_none());
    job.role = "  ".into();
    assert_eq!(Letter::new("r", DAY, Some(&job)).subject_role, None);
    assert!(is_day(&today()));
}

#[test]
fn a_copy_for_another_company_keeps_the_text_and_not_the_job() {
    let mut letter = Letter::new("r", DAY, None);
    letter.title = "Acme".into();
    letter.recipient.name = "Ada".into();
    letter.subject = Some("For Acme".into());
    letter.subject_role = Some("Lead".into());
    letter.greeting = Some("Dear Ada,".into());
    letter.body = Some(json!({"type": "doc"}));
    letter.closing = Some(String::new());
    letter.signature = Some("Me".into());
    letter.revision = Some(7);

    let whole = letter.duplicate("Copy");
    assert_ne!(whole.id, letter.id);
    assert_eq!((whole.title.as_str(), whole.revision), ("Copy", None));
    assert_eq!(whole.greeting, letter.greeting);

    let next = letter.duplicate_for_company("2026-06-01");
    assert_eq!(
        (next.title.as_str(), next.date.as_str()),
        ("", "2026-06-01")
    );
    assert_eq!(next.recipient, Default::default());
    assert_eq!(
        (next.subject, next.subject_role, next.greeting),
        (None, None, None)
    );
    assert_eq!(next.resume_id, "r");
    assert_eq!((next.body, next.closing), (letter.body, letter.closing));
    assert_eq!(next.signature, letter.signature);
}

#[test]
fn each_write_checks_the_revision() {
    let (_folder, store, resume) = setup();
    let letter = saved(&store, &resume, "Acme");
    assert_eq!(letter.revision, Some(1));
    let mut mine = LetterSession::stored(letter.clone());
    let mut other = LetterSession::stored(letter.clone());
    typed(&mut mine, "Mine");
    mine.save(&store).unwrap();
    assert_eq!(mine.revision(), Some(2));
    typed(&mut other, "Other");
    assert!(matches!(other.save(&store), Err(SaveError::Conflict)));
    assert!(other.is_dirty());
    assert_eq!(stored(&store, &letter.id).recipient.company, "Mine");

    // Another window deleted it: a save does not bring it back, a restore does.
    assert_eq!(
        store.delete_letter(&letter.id).unwrap().unwrap().id,
        letter.id
    );
    assert!(store.delete_letter(&letter.id).unwrap().is_none());
    assert!(matches!(other.save(&store), Err(SaveError::Conflict)));
    other.restore(&store).unwrap();
    assert_eq!(stored(&store, &letter.id).recipient.company, "Other");

    // A letter never outlives its résumé.
    store.delete_resume(&resume.id).unwrap();
    assert!(matches!(other.restore(&store), Err(SaveError::Conflict)));
    assert!(is_gone(&store, &letter.id));
}

#[test]
fn a_resume_goes_with_its_letters_and_comes_back_with_them() {
    let (folder, store, resume) = setup();
    let next = resume.duplicate("Other");
    store.save_resume(&next, None).unwrap();
    let one = saved(&store, &resume, "One");
    let two = saved(&store, &resume, "Two");
    let kept = saved(&store, &next, "Kept");
    let library = store.load().unwrap();
    assert_eq!(library.letters_of(&resume.id).len(), 2);
    // A copy of a résumé has no letters: `next` has only its own.
    assert_eq!(library.letters_of(&next.id).len(), 1);

    // One was written by a newer Lanjut, and one has unknown fields.
    rewrite(&folder, &one.id, |letter| {
        letter["schemaVersion"] = 9.into();
        letter["new"] = json!({"shape": [1]});
    });
    rewrite(&folder, &two.id, |letter| letter["later"] = true.into());

    let removed = store.delete_resume(&resume.id).unwrap();
    assert_eq!(removed.len(), 2);
    assert!(is_gone(&store, &one.id) && is_gone(&store, &two.id));
    assert!(!is_gone(&store, &kept.id));

    // The open letter had an edit that did not land.
    let mut unsaved = two.clone();
    unsaved.recipient.company = "Unsaved".into();
    let removed = removed.with_unsaved(&unsaved).with_unsaved(&kept);
    assert_eq!(removed.len(), 2);
    store.restore_resume(&resume, &removed).unwrap();
    assert_eq!(stored(&store, &two.id).recipient.company, "Unsaved");
    let read = store.read_letter(&one.id).unwrap().unwrap();
    assert_eq!(read, Err(Problem::Newer(9)));
    rewrite(&folder, &one.id, |letter| {
        assert_eq!(letter["new"], json!({"shape": [1]}));
    });
    // A second undo does not write over what is there.
    let again = store.restore_resume(&resume, &removed);
    assert!(matches!(again, Err(SaveError::Conflict)));
}

#[test]
fn an_undo_without_an_open_letter_keeps_the_unknown_fields() {
    let (folder, store, resume) = setup();
    let letter = saved(&store, &resume, "One");
    rewrite(&folder, &letter.id, |letter| letter["later"] = true.into());
    let removed = store.delete_resume(&resume.id).unwrap();
    store.restore_resume(&resume, &removed).unwrap();
    assert_eq!(stored(&store, &letter.id).extra["later"], true);
}

#[test]
fn a_damaged_letter_never_stops_the_others() {
    let (folder, store, resume) = setup();
    let letter = saved(&store, &resume, "One");
    let letters = folder.0.join("letters");
    let odd = json!({"id": letter.id, "resumeId": resume.id});
    let files = [
        ("broken.json", "{\"resumeId\":".to_owned()),
        ("list.json", "[1, 2]".into()),
        ("copied.json", odd.to_string()),
    ];
    for (name, text) in &files {
        fs::write(letters.join(name), text).unwrap();
    }
    let library = store.load().unwrap();
    assert_eq!((library.letters.len(), library.bad_letters.len()), (1, 3));
    assert_eq!(store.delete_resume(&resume.id).unwrap().len(), 1);
    for (name, text) in files {
        assert_eq!(fs::read_to_string(letters.join(name)).unwrap(), text);
    }
}

#[test]
fn a_letter_with_no_resume_shows_nowhere_and_stays_on_disk() {
    let (folder, store, resume) = setup();
    let mut profile = Profile::new("P");
    profile = store.save_profile(&profile, None).unwrap();
    let letter = saved(&store, &resume, "One");
    // As an older build leaves it, which knows no letters.
    fs::remove_file(store.resume_path(&resume.id)).unwrap();
    let library = store.load().unwrap();
    assert!(!is_gone(&store, &letter.id));
    let backup = library.backup_of(&profile);
    assert!(backup.letters.is_empty());
    // It is there again when its résumé is.
    store.save_resume(&resume, None).unwrap();
    assert_eq!(store.load().unwrap().letters_of(&resume.id).len(), 1);
    drop(folder);
}

#[test]
fn a_letter_takes_another_name() {
    let (_folder, store, resume) = setup();
    let letter = saved(&store, &resume, "One");
    let named = store.rename_letter(&letter.id, "  First  ").unwrap();
    assert_eq!((named.title.as_str(), named.revision), ("First", Some(2)));
    assert_eq!(stored(&store, &letter.id), named);
    let gone = store.rename_letter("nothing", "x");
    assert!(matches!(gone, Err(SaveError::Conflict)));

    let mut session = LetterSession::stored(named);
    session.rename("Second", &store).unwrap();
    assert!(!session.is_dirty() && session.undo());
    assert_eq!(session.letter().title, "First");
    store.delete_letter(&letter.id).unwrap();
    assert!(session.redo());
    assert!(session.rename("Third", &store).is_err());
    assert_eq!(session.letter().title, "Second");
}

#[test]
fn the_next_letter_is_one_of_the_same_resume() {
    let (_folder, store, resume) = setup();
    let other = resume.duplicate("Other");
    store.save_resume(&other, None).unwrap();
    let make = |resume: &Resume, updated: &str| {
        let mut letter = Letter::new(&resume.id, DAY, None);
        letter.updated_at = format!("2026-01-0{updated}T00:00:00.000Z");
        store.save_letter(&letter, None).unwrap();
        letter
    };
    let (last, foreign) = (make(&resume, "1"), make(&other, "2"));
    let (middle, first) = (make(&resume, "3"), make(&resume, "4"));
    let library = store.load().unwrap();
    let after = |letter: &Letter| library.letter_after(letter).map(|letter| letter.id.clone());
    assert_eq!(after(&first), Some(middle.id.clone()));
    assert_eq!(after(&middle), Some(last.id.clone()));
    assert_eq!(after(&last), Some(middle.id));
    assert_eq!(after(&foreign), None);
}

#[test]
fn tells_what_another_window_did_to_a_letter() {
    let (_folder, store, resume) = setup();
    let mut changes = Changes::new(&store);
    let letter = saved(&store, &resume, "One");
    let told = |changes: &mut Changes| -> Vec<_> {
        let all = changes.poll();
        all.into_iter()
            .map(|c| (c.kind, c.id, c.revision))
            .collect()
    };
    let id = letter.id.clone();
    assert_eq!(
        told(&mut changes),
        [(StoredKind::Letter, id.clone(), Some(1))]
    );
    store.save_letter(&letter, Some(1)).unwrap();
    changes.wrote(StoredKind::Letter, &id, Some(2));
    assert_eq!(told(&mut changes), []);
    store.delete_resume(&resume.id).unwrap();
    let gone = [
        (StoredKind::Resume, resume.id, None),
        (StoredKind::Letter, id, None),
    ];
    assert_eq!(told(&mut changes), gone);
}

/// The person edits the letter, and the look of its résumé on the same screen.
#[test]
fn an_undo_takes_the_last_edit_back_first() {
    let start = Instant::now();
    let at = |seconds| start + Duration::from_secs(seconds);
    let mut letter = LetterSession::stored(Letter::new("r", DAY, None));
    let mut resume = Session::stored(sample("en", "Mine"));
    let owner = |kind, letter: &LetterSession, resume: &Session, since| {
        step_owner(kind, letter, resume, at(since))
    };
    use StepKind::{Redo, Undo};
    assert_eq!(owner(Undo, &letter, &resume, 0), None);
    letter.edit(at(5), |letter| letter.title = "One".into());
    resume.edit(at(9), |resume| resume.title = "Look".into());
    assert_eq!(owner(Undo, &letter, &resume, 1), Some(StepOwner::Resume));
    // An edit from before the letter was on the screen.
    assert_eq!(owner(Undo, &letter, &resume, 10), Some(StepOwner::Letter));

    assert!(resume.undo());
    assert_eq!(owner(Undo, &letter, &resume, 1), Some(StepOwner::Letter));
    assert!(letter.undo());
    assert_eq!(owner(Undo, &letter, &resume, 1), None);
    // They come back in the order that they were made.
    assert_eq!(owner(Redo, &letter, &resume, 1), Some(StepOwner::Letter));
    assert!(letter.redo());
    assert_eq!(owner(Redo, &letter, &resume, 1), Some(StepOwner::Resume));
    assert!(resume.redo());
    assert_eq!(owner(Redo, &letter, &resume, 1), None);
    assert_eq!(owner(Undo, &letter, &resume, 1), Some(StepOwner::Resume));

    // A rename from the library is never the next step on this screen.
    let mut written = resume.resume().clone();
    written.title = "Named".into();
    let mut clean = Session::stored(resume.resume().clone());
    assert!(clean.renamed(0, written));
    assert_eq!(owner(Undo, &letter, &clean, 0), Some(StepOwner::Letter));
}

#[test]
fn a_move_to_another_profile_leaves_the_letters_with_the_resume() {
    let (_folder, store, resume) = setup();
    let letter = saved(&store, &resume, "One");
    let mut moved = resume.clone();
    moved.profile_id = Some("next".into());
    store.save_resume(&moved, Some(1)).unwrap();
    assert_eq!(stored(&store, &letter.id), letter);
    assert_eq!(store.load().unwrap().letters_of(&resume.id), [&letter]);
}
