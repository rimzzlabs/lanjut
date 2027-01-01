//! What is on the disk after the app ended with no question.

use lanjut_core::application::applications_of;
use lanjut_core::letter::Letter;
use lanjut_core::letter_words::LetterField;

use super::places::code;
use super::*;
use crate::last_save;

/// Ends the app as macOS does it: from the Dock, or at a log out.
fn end(cx: &mut VisualTestContext) {
    cx.update(|_, cx| last_save::watch(cx));
    cx.cx.update(|cx| cx.shutdown());
}

impl Desk {
    pub fn revision(&self) -> Option<u64> {
        let store = Store::open(&self.folder).unwrap();
        let resume = store.read_resume(&self.id).unwrap().unwrap().unwrap();
        resume.revision
    }
}

#[gpui::test]
fn the_end_of_the_app_saves_an_edit_that_waits(cx: &mut TestAppContext) {
    let (desk, cx) = desk(cx);
    desk.rename("After", cx);
    assert_eq!(desk.on_disk(), "Before");
    end(cx);
    assert_eq!(desk.on_disk(), "After");
    assert_eq!(desk.revision(), Some(2));
}

#[gpui::test]
fn the_end_of_the_app_writes_nothing_when_all_is_saved(cx: &mut TestAppContext) {
    let (desk, cx) = desk(cx);
    end(cx);
    assert_eq!(
        (desk.on_disk(), desk.revision()),
        ("Before".into(), Some(1))
    );
}

#[gpui::test]
fn a_last_save_that_fails_keeps_the_last_good_file(cx: &mut TestAppContext) {
    let (desk, cx) = desk(cx);
    let file = Store::open(&desk.folder).unwrap().resume_path(&desk.id);
    let before = fs::read(&file).unwrap();
    desk.stuck(cx);
    end(cx);
    assert_eq!(fs::read(&file).unwrap(), before);
    let left = fs::read_dir(desk.folder.join("resumes")).unwrap().count();
    assert_eq!(left, 1);
}

#[gpui::test]
fn a_last_save_does_not_hold_the_log_out(cx: &mut TestAppContext) {
    let (desk, cx) = desk(cx);
    desk.rename("After", cx);
    let lock = fs::File::create(desk.folder.join("store.lock")).unwrap();
    lock.lock().unwrap();
    let start = std::time::Instant::now();
    end(cx);
    assert!(start.elapsed() < Duration::from_secs(4));
    assert_eq!(desk.on_disk(), "Before");
}

#[gpui::test]
fn a_last_save_leaves_the_version_of_another_window(cx: &mut TestAppContext) {
    let (desk, cx) = desk(cx);
    desk.rename("After", cx);
    let store = Store::open(&desk.folder).unwrap();
    let mut other = store.read_resume(&desk.id).unwrap().unwrap().unwrap();
    other.title = "Other".into();
    store.save_resume(&other, other.revision).unwrap();
    end(cx);
    assert_eq!((desk.on_disk(), desk.revision()), ("Other".into(), Some(2)));
}

#[gpui::test]
fn a_quit_from_the_menu_saves_only_once(cx: &mut TestAppContext) {
    let (desk, cx) = desk(cx);
    cx.update(|_, cx| last_save::watch(cx));
    desk.rename("After", cx);
    cx.simulate_keystrokes("cmd-q");
    assert_eq!((windows(cx), desk.revision()), (0, Some(2)));
    cx.cx.update(|cx| cx.shutdown());
    assert_eq!((desk.on_disk(), desk.revision()), ("After".into(), Some(2)));
}

#[gpui::test]
fn the_end_of_the_app_does_not_save_what_the_person_dropped(cx: &mut TestAppContext) {
    let (desk, cx) = desk(cx);
    cx.update(|_, cx| last_save::watch(cx));
    desk.stuck(cx);
    cx.dispatch_action(Quit);
    answer(DROP, cx);
    block(&desk.folder, false);
    cx.cx.update(|cx| cx.shutdown());
    assert_eq!(
        (desk.on_disk(), desk.revision()),
        ("Before".into(), Some(1))
    );
}

#[gpui::test]
fn the_end_of_the_app_saves_an_open_profile(cx: &mut TestAppContext) {
    let (desk, cx) = desk(cx);
    desk.workspace.update_in(cx, |this, window, cx| {
        this.show_profile(crate::profiles::Mode::New, window, cx);
    });
    cx.run_until_parked();
    desk.workspace.update_in(cx, |this, window, cx| {
        let Some(crate::workspace::Sheet::Profile(form)) = &this.sheet else {
            panic!("the profile is not open");
        };
        let fields = form.read(cx).fields.clone();
        fields.update(cx, |fields, cx| {
            fields.change(window, cx, |resume| {
                Field::Header("firstName").write(resume, "Typed");
            });
        });
    });
    cx.run_until_parked();
    end(cx);
    let store = Store::open(&desk.folder).unwrap();
    let profiles = store.load().unwrap().profiles;
    assert!(profiles.iter().any(|profile| profile.name == "Typed"));
}

/// Types into the field that has the focus.
fn types(words: &str, cx: &mut VisualTestContext) {
    cx.simulate_input(words);
    cx.run_until_parked();
}

#[gpui::test]
fn the_end_of_the_app_saves_an_open_job(cx: &mut TestAppContext) {
    let (desk, cx) = desk(cx);
    desk.workspace.update_in(cx, |this, window, cx| {
        this.show_application(None, window, cx);
    });
    cx.run_until_parked();
    types("Engineer", cx);
    cx.simulate_keystrokes("tab");
    types("Acme", cx);
    let jobs = || {
        let store = Store::open(&desk.folder).unwrap();
        let profiles = store.load().unwrap().profiles;
        let all = profiles.iter().flat_map(applications_of);
        all.map(|job| (job.role, job.company)).collect::<Vec<_>>()
    };
    assert!(jobs().is_empty());
    end(cx);
    assert_eq!(jobs(), [("Engineer".into(), "Acme".into())]);
}

#[gpui::test]
fn the_end_of_the_app_saves_an_open_letter(cx: &mut TestAppContext) {
    let (desk, cx) = desk(cx);
    let store = Store::open(&desk.folder).unwrap();
    let letter = Letter::new(&desk.id, "2026-07-01", None);
    store.save_letter(&letter, None).unwrap();
    desk.workspace.update_in(cx, |this, window, cx| {
        this.show_letter(&letter.id, false, window, cx);
    });
    desk.editor(cx).update_in(cx, |editor, window, cx| {
        editor.write_letter_line(LetterField::Subject, "Typed", window, cx);
    });
    let subject = || {
        let letter = store.read_letter(&letter.id).unwrap().unwrap().unwrap();
        letter.subject
    };
    assert_eq!(subject(), letter.subject);
    end(cx);
    assert_eq!(subject().as_deref(), Some("Typed"));
}

#[gpui::test]
fn the_end_of_the_app_saves_code_that_nobody_read_yet(cx: &mut TestAppContext) {
    let (desk, cx) = desk(cx);
    let code = code(&desk, cx);
    let old = desk.editor(cx).read_with(cx, |editor, _| {
        editor.resume().header.fields.plain("firstName").to_owned()
    });
    code.update_in(cx, |code, window, cx| {
        let text = code.value().replacen(&old, "Typed", 1);
        code.focus(window, cx);
        code.select_all(window, cx);
        code.replace(text, window, cx);
    });
    end(cx);
    let store = Store::open(&desk.folder).unwrap();
    let resume = store.read_resume(&desk.id).unwrap().unwrap().unwrap();
    assert_eq!(resume.header.fields.plain("firstName"), "Typed");
}
