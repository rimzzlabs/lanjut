//! The items of the menu bar in the real window of the app, with a store in a
//! temporary folder.

use std::cell::RefCell;
use std::fs;
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::Duration;

use gpui::{
    Action, AppContext as _, ClipboardItem, Entity, Focusable as _, Image, ImageFormat,
    KeyDownEvent, KeyUpEvent, Keystroke, OwnedMenuItem, PlatformInput, TestAppContext,
    VisualTestContext, px, size,
};
use gpui_component::{Root, input::InputState};
use lanjut_core::model::sample;
use lanjut_core::page_text::Address;
use lanjut_core::registry::SectionKind;
use lanjut_core::store::Store;

use super::*;
use crate::editor::page_text::Arrival;
use crate::editor::{Editor, Input, Part, Tab};
use crate::field::Field;

struct Desk {
    folder: PathBuf,
    workspace: Entity<Workspace>,
    id: String,
}

impl Drop for Desk {
    fn drop(&mut self) {
        block(&self.folder, false);
        fs::remove_dir_all(&self.folder).ok();
    }
}

/// No save lands in a folder that cannot be written.
fn block(folder: &Path, on: bool) {
    let mode = if on { 0o555 } else { 0o755 };
    let access = fs::Permissions::from_mode(mode);
    fs::set_permissions(folder.join("resumes"), access).unwrap();
}

/// The app with one résumé in a tab.
fn desk(cx: &mut TestAppContext) -> (Desk, &mut VisualTestContext) {
    let name = format!("lanjut-menu-{}", lanjut_core::model::new_id());
    let folder = std::env::temp_dir().join(name);
    let store = Store::open(&folder).unwrap();
    let resume = sample("en", "Before");
    store.save_resume(&resume, None).unwrap();
    store
        .save_setting(crate::motion::SETTING, "off".into())
        .unwrap();
    // A tour has the keyboard while it shows.
    let seen = ["editor", "editor-sheet", "library", "template"];
    store.save_setting("seenTours", seen.into()).unwrap();
    cx.update(crate::init);
    cx.update(install);
    let made = Rc::new(RefCell::new(None));
    let slot = made.clone();
    let (_, cx) = cx.add_window_view(move |window, cx| {
        let workspace = cx.new(|cx| Workspace::new(store, window, cx));
        workspace.update(cx, |_, cx| Workspace::follow_menu_bar(window, cx));
        slot.replace(Some(workspace.clone()));
        Root::new(workspace, window, cx)
    });
    let workspace = made.take().unwrap();
    let id = resume.id;
    cx.update(|window, _| window.activate_window());
    workspace.update_in(cx, |this, window, cx| this.open(&id, window, cx));
    cx.run_until_parked();
    let desk = Desk {
        folder,
        workspace,
        id,
    };
    (desk, cx)
}

impl Desk {
    fn editor(&self, cx: &mut VisualTestContext) -> Entity<Editor> {
        let editor = self.workspace.read_with(cx, |this, _| this.editor.clone());
        editor.unwrap()
    }

    fn rename(&self, title: &'static str, cx: &mut VisualTestContext) {
        self.editor(cx).update_in(cx, |editor, window, cx| {
            editor.change(window, cx, |resume| resume.title = title.into());
        });
    }

    fn title(&self, cx: &mut VisualTestContext) -> String {
        self.editor(cx)
            .read_with(cx, |editor, _| editor.resume().title.clone())
    }

    fn on_disk(&self) -> String {
        let store = Store::open(&self.folder).unwrap();
        store.read_resume(&self.id).unwrap().unwrap().unwrap().title
    }

    /// Leaves an edit that cannot be saved.
    fn stuck(&self, cx: &mut VisualTestContext) {
        block(&self.folder, true);
        self.rename("After", cx);
    }

    fn page(&self, cx: &mut VisualTestContext) -> Page {
        self.workspace.read_with(cx, |this, _| this.page)
    }
}

fn windows(cx: &VisualTestContext) -> usize {
    cx.cx.windows().len()
}

fn dialogs(cx: &mut VisualTestContext) -> usize {
    cx.update(|window, cx| {
        let mut open = 0;
        while window.has_active_dialog(cx) {
            window.close_dialog(cx);
            open += 1;
        }
        open
    })
}

fn asks(cx: &mut VisualTestContext) -> bool {
    cx.update(|window, cx| window.has_active_dialog(cx))
}

/// Draws the frames that a question needs to come and go.
fn still(cx: &mut VisualTestContext) {
    for _ in 0..12 {
        cx.run_until_parked();
        for window in cx.cx.windows() {
            window
                .update(&mut cx.cx, |_, window, cx| {
                    window.refresh();
                    window.draw(cx).clear(cx);
                })
                .ok();
        }
        cx.executor().advance_clock(Duration::from_millis(50));
    }
}

/// Presses a button of the question, from the left.
fn answer(button: usize, cx: &mut VisualTestContext) {
    still(cx);
    for key in std::iter::repeat_n("tab", button).chain(["enter"]) {
        let key = Keystroke::parse(key).unwrap();
        cx.update(|window, cx| {
            window.dispatch_event(
                PlatformInput::KeyDown(KeyDownEvent {
                    keystroke: key.clone(),
                    is_held: false,
                    prefer_character_input: false,
                }),
                cx,
            );
        });
        // A button acts as the key comes up. The question can be gone then.
        let up = PlatformInput::KeyUp(KeyUpEvent { keystroke: key });
        cx.cx
            .windows()
            .first()
            .map(|window| window.update(&mut cx.cx, |_, window, cx| window.dispatch_event(up, cx)));
        still(cx);
    }
}

const STAY: usize = 0;
const DROP: usize = 1;

#[gpui::test]
fn every_item_has_its_key(cx: &mut TestAppContext) {
    cx.update(crate::init);
    cx.update(install);
    let menus = cx.update(|cx| cx.get_menus()).unwrap();
    let key = |action: &dyn Action| {
        cx.update(|cx| {
            let keymap = cx.key_bindings();
            let keymap = keymap.borrow();
            let binding = keymap.bindings_for_action(action).next()?;
            let key = binding.keystrokes()[0].inner();
            Some(key.unparse(gpui::OperatingSystem::Mac))
        })
    };
    let mut lines = Vec::new();
    for menu in menus {
        lines.push(format!("{}:", menu.name));
        for item in menu.items {
            match item {
                OwnedMenuItem::Action { name, action, .. } => {
                    let key = key(&*action).unwrap_or_default();
                    lines.push(format!("{name} {key}").trim().to_owned());
                }
                OwnedMenuItem::SystemMenu(menu) => lines.push(menu.name.to_string()),
                _ => {}
            }
        }
    }
    let wanted = [
        "Lanjut:",
        "Services",
        "Hide Lanjut cmd-h",
        "Hide Others alt-cmd-h",
        "Show All",
        "Quit Lanjut cmd-q",
        "File:",
        "Save cmd-s",
        "Close Tab cmd-w",
        "Close Window cmd-shift-w",
        "Edit:",
        "Undo cmd-z",
        "Redo cmd-shift-z",
        "Cut cmd-x",
        "Copy cmd-c",
        "Paste cmd-v",
        "Select All cmd-a",
        "Window:",
        "Minimize cmd-m",
        "Zoom",
        "Enter Full Screen ctrl-cmd-f",
    ];
    assert_eq!(lines, wanted);
}

#[gpui::test]
fn saved_work_quits_at_once(cx: &mut TestAppContext) {
    let (desk, cx) = desk(cx);
    desk.rename("After", cx);
    cx.simulate_keystrokes("cmd-q");
    assert_eq!(windows(cx), 0);
    assert_eq!(desk.on_disk(), "After");
}

#[gpui::test]
fn quit_asks_once_and_cancel_keeps_the_work(cx: &mut TestAppContext) {
    let (desk, cx) = desk(cx);
    desk.stuck(cx);
    cx.simulate_keystrokes("cmd-q");
    assert!(asks(cx));
    cx.simulate_keystrokes("cmd-q cmd-shift-w cmd-w");
    answer(STAY, cx);
    assert!(!asks(cx), "a second question was under the first one");
    assert_eq!(windows(cx), 1);
    assert_eq!(desk.title(cx), "After");
    block(&desk.folder, false);
    cx.dispatch_action(Quit);
    assert_eq!((windows(cx), desk.on_disk()), (0, "After".into()));
}

#[gpui::test]
fn quit_leaves_when_the_person_says_so(cx: &mut TestAppContext) {
    let (desk, cx) = desk(cx);
    desk.stuck(cx);
    cx.dispatch_action(Quit);
    assert_eq!(windows(cx), 1);
    answer(DROP, cx);
    assert_eq!((windows(cx), desk.on_disk()), (0, "Before".into()));
}

#[gpui::test]
fn close_window_asks_and_takes_both_answers(cx: &mut TestAppContext) {
    let (desk, cx) = desk(cx);
    desk.stuck(cx);
    cx.dispatch_action(CloseWindow);
    answer(STAY, cx);
    assert_eq!((windows(cx), desk.title(cx)), (1, "After".into()));
    cx.dispatch_action(CloseWindow);
    answer(DROP, cx);
    assert_eq!((windows(cx), desk.on_disk()), (0, "Before".into()));
}

#[gpui::test]
fn the_red_button_asks_only_once(cx: &mut TestAppContext) {
    let (desk, cx) = desk(cx);
    desk.stuck(cx);
    assert!(!cx.simulate_close());
    assert!(!cx.simulate_close());
    assert_eq!(dialogs(cx), 1);
}

#[gpui::test]
fn close_tab_asks_and_takes_both_answers(cx: &mut TestAppContext) {
    let (desk, cx) = desk(cx);
    desk.stuck(cx);
    cx.simulate_keystrokes("cmd-w");
    answer(STAY, cx);
    assert!(desk.page(cx) == Page::Editor);
    assert_eq!(desk.title(cx), "After");
    cx.simulate_keystrokes("cmd-w");
    answer(DROP, cx);
    assert!(desk.page(cx) == Page::Library);
    assert_eq!((windows(cx), desk.on_disk()), (1, "Before".into()));
}

#[gpui::test]
fn close_tab_closes_the_window_when_no_tab_shows(cx: &mut TestAppContext) {
    let (desk, cx) = desk(cx);
    desk.rename("After", cx);
    cx.simulate_keystrokes("cmd-w");
    assert!(desk.page(cx) == Page::Library);
    assert_eq!((windows(cx), desk.on_disk()), (1, "After".into()));
    cx.simulate_keystrokes("cmd-w");
    assert_eq!(windows(cx), 0);
}

#[gpui::test]
fn a_document_undoes_one_step_with_no_field_in_use(cx: &mut TestAppContext) {
    let (desk, cx) = desk(cx);
    desk.rename("One", cx);
    desk.rename("Two", cx);
    let editor = desk.editor(cx);
    editor.update_in(cx, |editor, window, cx| {
        editor.focus_handle(cx).focus(window, cx);
    });
    cx.run_until_parked();
    cx.dispatch_action(input::Undo);
    assert_eq!(desk.title(cx), "One");
    cx.simulate_keystrokes("cmd-z");
    assert_eq!(desk.title(cx), "Before");
    cx.dispatch_action(input::Redo);
    assert_eq!(desk.title(cx), "One");
    cx.simulate_keystrokes("cmd-shift-z");
    assert_eq!(desk.title(cx), "Two");
}

/// The input of the first name, in the form of the side panel.
fn first_name(desk: &Desk, cx: &mut VisualTestContext) -> Entity<InputState> {
    let editor = desk.editor(cx);
    editor.update(cx, |editor, cx| {
        editor.show_tab(Tab::Content, cx);
        editor.show_part(Some(Part::Personal), cx);
    });
    cx.run_until_parked();
    let input = editor.read_with(cx, |editor, _| {
        match editor.inputs.get(&Field::Header("firstName")) {
            Some((Input::Line(state), _)) => state.clone(),
            _ => panic!("the form has no first name"),
        }
    });
    input.update_in(cx, |input, window, cx| {
        input.focus_handle(cx).focus(window, cx);
    });
    cx.run_until_parked();
    input
}

#[gpui::test]
fn the_edit_menu_works_in_a_line(cx: &mut TestAppContext) {
    let (desk, cx) = desk(cx);
    let input = first_name(&desk, cx);
    let value = |cx: &mut VisualTestContext| input.read_with(cx, |input, _| input.value());
    let name = value(cx);
    desk.rename("Document", cx);
    cx.dispatch_action(input::SelectAll);
    cx.dispatch_action(input::Copy);
    cx.dispatch_action(input::Cut);
    assert_eq!(value(cx), "");
    cx.dispatch_action(input::Paste);
    cx.dispatch_action(input::Paste);
    assert_eq!(value(cx), format!("{name}{name}"));
    cx.dispatch_action(input::Undo);
    assert_eq!(value(cx), name);
    cx.dispatch_action(input::Redo);
    assert_eq!(value(cx), format!("{name}{name}"));
    for _ in 0..8 {
        cx.dispatch_action(input::Undo);
    }
    assert_eq!(value(cx), name);
    assert_eq!(
        desk.title(cx),
        "Document",
        "the field went on to the document"
    );
}

#[gpui::test]
fn paste_takes_a_photo_with_no_field_in_use(cx: &mut TestAppContext) {
    let (desk, cx) = desk(cx);
    first_name(&desk, cx);
    let mut bytes = std::io::Cursor::new(Vec::new());
    image::DynamicImage::new_rgb8(8, 8)
        .write_to(&mut bytes, image::ImageFormat::Png)
        .unwrap();
    let image = Image::from_bytes(ImageFormat::Png, bytes.into_inner());
    cx.write_to_clipboard(ClipboardItem::new_image(&image));
    let editor = desk.editor(cx);
    let has = |cx: &mut VisualTestContext| {
        editor.read_with(cx, |editor, _| editor.resume().header.photo.is_some())
    };
    cx.dispatch_action(input::Paste);
    assert!(!has(cx), "a line took the photo");
    editor.update_in(cx, |editor, window, cx| {
        editor.focus_handle(cx).focus(window, cx);
    });
    cx.run_until_parked();
    cx.dispatch_action(input::Paste);
    assert!(has(cx));
}

#[gpui::test]
fn a_text_on_the_page_edits_and_undoes_in_the_document(cx: &mut TestAppContext) {
    let (desk, cx) = desk(cx);
    cx.simulate_resize(size(px(1440.0), px(900.0)));
    cx.run_until_parked();
    let editor = desk.editor(cx);
    editor.update_in(cx, |editor, window, cx| {
        assert!(editor.edits_page());
        let section = editor.resume().section_of(SectionKind::Experience).unwrap();
        let address = Address::Entry {
            section: section.id.clone(),
            entry: section.entries[0].id.clone(),
            key: "title",
        };
        let texts = editor.preview().read(cx).drawn().texts.clone();
        let text = texts.iter().find(|text| text.address == address);
        assert!(editor.open_text(text.unwrap(), Arrival::End, false, window, cx));
    });
    let field = editor
        .read_with(cx, |editor, _| editor.page_field())
        .unwrap();
    cx.run_until_parked();
    let words =
        |cx: &mut VisualTestContext| field.read_with(cx, |field, _| field.text().text().to_owned());
    let before = words(cx);
    cx.dispatch_action(input::SelectAll);
    cx.dispatch_action(input::Copy);
    cx.simulate_keystrokes("cmd-right");
    cx.dispatch_action(input::Paste);
    assert_eq!(words(cx), format!("{before}{before}"));
    cx.dispatch_action(input::Undo);
    assert_eq!(words(cx), before);
    cx.dispatch_action(input::Redo);
    assert_eq!(words(cx), format!("{before}{before}"));
}

#[gpui::test]
fn an_item_that_cannot_act_is_off(cx: &mut TestAppContext) {
    let (desk, cx) = desk(cx);
    let can = |action: &dyn Action, cx: &mut VisualTestContext| {
        cx.update(|window, cx| window.is_action_available(action, cx))
    };
    let editor = desk.editor(cx);
    editor.update_in(cx, |editor, window, cx| {
        editor.focus_handle(cx).focus(window, cx);
    });
    cx.run_until_parked();
    assert!(can(&Save, cx) && can(&input::Undo, cx) && can(&input::Paste, cx));
    assert!(!can(&input::Cut, cx) && !can(&input::SelectAll, cx));
    first_name(&desk, cx);
    assert!(can(&input::Cut, cx) && can(&input::SelectAll, cx));
    cx.simulate_keystrokes("cmd-w");
    assert!(!can(&Save, cx) && !can(&input::Undo, cx) && can(&Quit, cx));
}

/// Ends the app as macOS does it: from the Dock, or at a log out.
fn end(cx: &mut VisualTestContext) {
    cx.update(|_, cx| last_save::watch(cx));
    cx.cx.update(|cx| cx.shutdown());
}

impl Desk {
    fn revision(&self) -> Option<u64> {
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
