//! The items in the other places and states of the window.

use gpui_component::input::TextareaState;

use super::*;

/// The code of the résumé, with the focus in it.
pub fn code(desk: &Desk, cx: &mut VisualTestContext) -> Entity<TextareaState> {
    desk.workspace.update_in(cx, |this, window, cx| {
        this.set_developer_mode(true, window, cx);
    });
    let editor = desk.editor(cx);
    editor.update_in(cx, |editor, window, cx| editor.show_code(window, cx));
    cx.run_until_parked();
    let code = editor.read_with(cx, |editor, _| editor.code.input());
    let code = code.expect("the code shows");
    code.update_in(cx, |code, window, cx| code.focus(window, cx));
    cx.run_until_parked();
    code
}

#[gpui::test]
fn the_edit_menu_works_in_the_code(cx: &mut TestAppContext) {
    let (desk, cx) = desk(cx);
    let code = code(&desk, cx);
    let value = |cx: &mut VisualTestContext| code.read_with(cx, |code, _| code.value());
    let text = value(cx);
    assert!(!text.is_empty());
    cx.dispatch_action(input::SelectAll);
    cx.dispatch_action(input::Copy);
    cx.dispatch_action(input::Cut);
    assert_eq!(value(cx), "");
    cx.dispatch_action(input::Undo);
    assert_eq!(value(cx), text);
    cx.dispatch_action(input::Redo);
    assert_eq!(value(cx), "");
    cx.dispatch_action(input::Paste);
    assert_eq!(value(cx), text);
}

#[gpui::test]
fn save_writes_once_from_the_menu_and_the_key(cx: &mut TestAppContext) {
    let (desk, cx) = desk(cx);
    let editor = desk.editor(cx);
    editor.update_in(cx, |editor, window, cx| {
        editor.focus_handle(cx).focus(window, cx);
    });
    desk.rename("Menu", cx);
    cx.dispatch_action(Save);
    assert_eq!((desk.on_disk(), desk.revision()), ("Menu".into(), Some(2)));
    desk.rename("Key", cx);
    cx.simulate_keystrokes("cmd-s");
    assert_eq!((desk.on_disk(), desk.revision()), ("Key".into(), Some(3)));
}

#[gpui::test]
fn the_code_names_the_escape_key_with_a_word(cx: &mut TestAppContext) {
    let (desk, cx) = desk(cx);
    code(&desk, cx);
    cx.simulate_resize(gpui::size(gpui::px(1024.0), gpui::px(768.0)));
    cx.run_until_parked();
    let tab = cx.debug_bounds("kbd:tab").expect("the keys show");
    let word = cx.debug_bounds("kbd:Esc").expect("the word shows");
    assert_eq!(word.size.height, tab.size.height);
    assert!(word.right() < tab.left() && tab.right() <= gpui::px(1024.0));
}

/// Chooses an item while no window of the app is in front.
fn choose_from_the_dock(action: &dyn Action, cx: &mut VisualTestContext) {
    cx.deactivate_window();
    cx.cx.update(|cx| cx.dispatch_action(action));
    cx.run_until_parked();
}

#[gpui::test]
fn quit_works_with_the_window_in_the_dock(cx: &mut TestAppContext) {
    let (desk, cx) = desk(cx);
    desk.rename("After", cx);
    choose_from_the_dock(&CloseWindow, cx);
    assert_eq!(windows(cx), 1, "an item closed a window that nobody sees");
    choose_from_the_dock(&Quit, cx);
    assert_eq!((windows(cx), desk.on_disk()), (0, "After".into()));
}

#[gpui::test]
fn a_question_brings_the_window_back_from_the_dock(cx: &mut TestAppContext) {
    let (desk, cx) = desk(cx);
    desk.stuck(cx);
    choose_from_the_dock(&Quit, cx);
    assert!(asks(cx));
    assert!(cx.update(|window, _| window.is_window_active()));
}

fn names(cx: &mut VisualTestContext) -> Vec<String> {
    let menus = cx.update(|_, cx| cx.get_menus()).unwrap();
    let mut names = Vec::new();
    for menu in menus {
        names.push(menu.name.to_string());
        for item in menu.items {
            match item {
                OwnedMenuItem::Action { name, .. } => names.push(name),
                OwnedMenuItem::SystemMenu(menu) => names.push(menu.name.to_string()),
                _ => {}
            }
        }
    }
    names
}

#[gpui::test]
fn full_screen_changes_the_name_of_its_item(cx: &mut TestAppContext) {
    let (_desk, cx) = desk(cx);
    for (full, name) in [(true, "Exit Full Screen"), (false, "Enter Full Screen")] {
        cx.simulate_keystrokes("ctrl-cmd-f");
        assert_eq!(cx.update(|window, _| window.is_fullscreen()), full);
        assert_eq!(names(cx).last().unwrap(), name);
    }
}

#[gpui::test]
fn the_globe_key_and_f_change_full_screen_and_type_nothing(cx: &mut TestAppContext) {
    let (desk, cx) = desk(cx);
    let is_full = |cx: &mut VisualTestContext| cx.update(|window, _| window.is_fullscreen());
    let line = first_name(&desk, cx);
    cx.simulate_keystrokes("end f shift-f");
    let name = |cx: &mut VisualTestContext| line.read_with(cx, |line, _| line.value());
    let typed = name(cx);
    assert!(typed.ends_with("fF"), "{typed}");
    for full in [true, false] {
        cx.simulate_keystrokes("fn-f");
        assert_eq!(is_full(cx), full);
    }
    cx.simulate_keystrokes("cmd-f");
    assert!(!is_full(cx));
    assert_eq!(name(cx), typed);

    let code = code(&desk, cx);
    let text = |cx: &mut VisualTestContext| code.read_with(cx, |code, _| code.value());
    let before = text(cx);
    cx.simulate_keystrokes("fn-f");
    assert!(is_full(cx));
    assert_eq!(text(cx), before);
}

#[gpui::test]
fn close_tab_does_nothing_behind_the_feedback_form(cx: &mut TestAppContext) {
    let (desk, cx) = desk(cx);
    let is_open = |cx: &mut VisualTestContext| {
        desk.workspace
            .read_with(cx, |this, _| this.feedback_sheet.open)
    };
    desk.workspace
        .update_in(cx, |this, window, cx| this.show_feedback(window, cx));
    cx.run_until_parked();
    assert!(is_open(cx));
    cx.simulate_keystrokes("cmd-w");
    cx.dispatch_action(CloseTab);
    assert!(is_open(cx));
    assert!(desk.page(cx) == Page::Editor);
    assert_eq!(windows(cx), 1);

    desk.workspace
        .update_in(cx, |this, window, cx| this.close_feedback(window, cx));
    cx.run_until_parked();
    cx.simulate_keystrokes("cmd-w");
    assert!(desk.page(cx) == Page::Library);
    assert_eq!(windows(cx), 1);
}

/// The language is one value for the whole program, and other tests read it.
/// So this test starts itself again, alone in a program of its own.
#[gpui::test]
fn the_menus_follow_the_language(cx: &mut TestAppContext) {
    const ALONE: &str = "LANJUT_TEST_ALONE";
    if std::env::var_os(ALONE).is_none() {
        let name = "menu_bar::tests::places::the_menus_follow_the_language";
        let done = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", name])
            .env(ALONE, "1")
            .output()
            .unwrap();
        let said = String::from_utf8_lossy(&done.stdout);
        assert!(done.status.success(), "{said}");
        assert!(said.contains("1 passed"), "{said}");
        return;
    }
    let (desk, cx) = desk(cx);
    let english = names(cx);
    let pick = |id, cx: &mut VisualTestContext| {
        desk.workspace
            .update_in(cx, |this, window, cx| this.pick_language(id, window, cx));
        cx.run_until_parked();
        names(cx)
    };
    // The words inside the app differ from these: "Speichern", "Fechar aba".
    let apple = [
        (
            "id",
            ["Simpan", "Tutup Tab", "Urung", "Ulang", "Pilih Semua"],
        ),
        (
            "de",
            [
                "Sichern",
                "Tab schließen",
                "Widerrufen",
                "Wiederholen",
                "Alles auswählen",
            ],
        ),
        (
            "pt",
            [
                "Salvar",
                "Fechar Aba",
                "Desfazer",
                "Refazer",
                "Selecionar Tudo",
            ],
        ),
        ("zh", ["存储", "关闭标签页", "撤销", "重做", "全选"]),
    ];
    for (id, words) in apple {
        let now = pick(id, cx);
        let items = ["Save", "Close Tab", "Undo", "Redo", "Select All"];
        for (item, word) in items.iter().zip(words) {
            let at = english.iter().position(|name| name == item).unwrap();
            assert_eq!(now[at], word, "{id}");
        }
    }
    // Only these read the same as in English, and no other name can.
    let same: [(&str, &[&str]); 6] = [
        ("id", &["Lanjut", "File", "Edit", "Zoom"]),
        ("fr", &["Lanjut", "Services"]),
        ("es", &["Lanjut", "Zoom"]),
        ("de", &["Lanjut"]),
        ("pt", &["Lanjut", "Zoom"]),
        ("zh", &["Lanjut"]),
    ];
    for (id, same) in same {
        let now = pick(id, cx);
        assert_eq!(now.len(), english.len());
        let mut kept = english.clone();
        let mut at = now.iter();
        kept.retain(|name| at.next() == Some(name));
        assert_eq!(kept, same, "{id}");
        cx.simulate_keystrokes("ctrl-cmd-f");
        let full = names(cx).pop();
        assert_ne!(full, now.last().cloned(), "{id}");
        assert_ne!(full.as_deref(), Some("Exit Full Screen"), "{id}");
        cx.simulate_keystrokes("ctrl-cmd-f");
    }
    assert_eq!(pick("en", cx), english);
}

#[gpui::test]
fn option_shift_and_an_arrow_move_a_tab(cx: &mut TestAppContext) {
    let (desk, cx) = desk(cx);
    let other = sample("en", "Other");
    Store::open(&desk.folder)
        .unwrap()
        .save_resume(&other, None)
        .unwrap();
    desk.workspace.update_in(cx, |this, window, cx| {
        this.library.update(cx, crate::library::LibraryView::reload);
        this.open(&other.id, window, cx);
    });
    cx.run_until_parked();
    let order =
        |cx: &mut VisualTestContext| desk.workspace.read_with(cx, |this, _| this.tabs.clone());
    let before = order(cx);
    assert_eq!(before, [desk.id.clone(), other.id.clone()]);
    // The Tab key comes to the tabs after a few other controls.
    let moved = (0..60).any(|_| {
        cx.simulate_keystrokes("tab alt-shift-right");
        order(cx) != before
    });
    assert!(moved, "no tab took the key");
    assert_eq!(order(cx), [other.id.clone(), desk.id.clone()]);
    cx.simulate_keystrokes("alt-shift-left");
    assert_eq!(order(cx), before);
}
