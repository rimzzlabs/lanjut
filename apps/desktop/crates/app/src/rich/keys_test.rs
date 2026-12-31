//! The keys of macOS in a real field, in the window of a test.

use gpui::{Entity, TestAppContext, VisualTestContext};
use serde_json::json;

use super::*;

fn field<'a>(
    text: &str,
    cx: &'a mut TestAppContext,
) -> (Entity<RichField>, &'a mut VisualTestContext) {
    cx.update(crate::init);
    let words = json!({ "type": "text", "text": text });
    let doc = json!({ "type": "doc", "content": [{ "type": "paragraph", "content": [words] }] });
    let (field, cx) = cx.add_window_view(|window, cx| {
        crate::theme::apply(crate::theme::Choice::Light, window, cx);
        RichField::new(Some(&doc), Word::Own(""), Word::Own(""), window, cx)
    });
    field.update_in(cx, |field, window, cx| {
        field.focus.focus(window, cx);
        field.go_to_end(window, cx);
    });
    cx.run_until_parked();
    (field, cx)
}

fn text(field: &Entity<RichField>, cx: &mut VisualTestContext) -> String {
    field.read_with(cx, |field, _| field.text.text().to_owned())
}

fn selection(field: &Entity<RichField>, cx: &mut VisualTestContext) -> Range<usize> {
    field.read_with(cx, |field, _| field.selection.clone())
}

#[gpui::test]
fn option_and_cmd_move_the_caret(cx: &mut TestAppContext) {
    let (field, cx) = field("one two three", cx);
    cx.simulate_keystrokes("alt-left");
    assert_eq!(selection(&field, cx), 8..8);
    cx.simulate_keystrokes("alt-shift-left");
    assert_eq!(selection(&field, cx), 4..8);
    cx.simulate_keystrokes("cmd-left");
    assert_eq!(selection(&field, cx), 0..0);
    cx.simulate_keystrokes("cmd-shift-right");
    assert_eq!(selection(&field, cx), 0..13);
    cx.simulate_keystrokes("cmd-up");
    assert_eq!(selection(&field, cx), 0..0);
    cx.simulate_keystrokes("cmd-shift-down");
    assert_eq!(selection(&field, cx), 0..13);
}

#[gpui::test]
fn option_and_cmd_delete_a_word_and_a_line(cx: &mut TestAppContext) {
    let (field, cx) = field("one two three", cx);
    cx.simulate_keystrokes("alt-backspace");
    assert_eq!(text(&field, cx), "one two ");
    cx.simulate_keystrokes("cmd-backspace");
    assert_eq!(text(&field, cx), "");
}

#[gpui::test]
fn cmd_copies_cuts_and_pastes(cx: &mut TestAppContext) {
    let (field, cx) = field("one", cx);
    cx.simulate_keystrokes("cmd-a cmd-x");
    assert_eq!(text(&field, cx), "");
    cx.simulate_keystrokes("cmd-v cmd-v");
    assert_eq!(text(&field, cx), "oneone");
    cx.simulate_keystrokes("cmd-a cmd-b");
    assert!(field.read_with(cx, |field, _| field.is_on(Mark::Bold)));
}

#[gpui::test]
fn ctrl_does_nothing_and_option_types(cx: &mut TestAppContext) {
    let (field, cx) = field("one", cx);
    cx.simulate_keystrokes("ctrl-a ctrl-x");
    assert_eq!(text(&field, cx), "one");
    cx.simulate_keystrokes("alt-a->å");
    assert_eq!(text(&field, cx), "oneå");
}

#[gpui::test]
fn the_edit_menu_works_in_a_long_text(cx: &mut TestAppContext) {
    use gpui_component::input::{Copy, Cut, Paste, Redo, SelectAll, Undo};

    let (field, cx) = field("one", cx);
    let can_cut =
        |cx: &mut VisualTestContext| cx.update(|window, cx| window.is_action_available(&Cut, cx));
    assert!(!can_cut(cx));
    cx.dispatch_action(SelectAll);
    assert_eq!(selection(&field, cx), 0..3);
    assert!(can_cut(cx));
    cx.dispatch_action(Copy);
    cx.dispatch_action(Cut);
    assert_eq!(text(&field, cx), "");
    // After a pause, the next edit is a step of its own.
    std::thread::sleep(std::time::Duration::from_millis(700));
    cx.dispatch_action(Paste);
    assert_eq!(text(&field, cx), "one");
    cx.dispatch_action(Undo);
    assert_eq!(text(&field, cx), "");
    cx.dispatch_action(Redo);
    assert_eq!(text(&field, cx), "one");
}
