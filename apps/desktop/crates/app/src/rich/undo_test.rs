//! Where the caret goes with an undo and a redo, in the window of a test.

use gpui::{Entity, TestAppContext, VisualTestContext};
use serde_json::{Value, json};

use super::*;

/// What comes without a pause is one step.
const PAUSE: Duration = Duration::from_millis(600);

fn doc(text: &str) -> Value {
    let words = json!({ "type": "text", "text": text });
    json!({ "type": "doc", "content": [{ "type": "paragraph", "content": [words] }] })
}

fn field<'a>(
    text: &str,
    cx: &'a mut TestAppContext,
) -> (Entity<RichField>, &'a mut VisualTestContext) {
    cx.update(crate::init);
    let doc = doc(text);
    let (field, cx) = cx.add_window_view(|window, cx| {
        crate::theme::apply(crate::theme::Choice::Light, window, cx);
        RichField::new(Some(&doc), Word::Own(""), Word::Own(""), window, cx)
    });
    field.update_in(cx, |field, window, cx| field.focus.focus(window, cx));
    cx.run_until_parked();
    (field, cx)
}

fn is(field: &Entity<RichField>, text: &str, selection: Range<usize>, cx: &mut VisualTestContext) {
    let now = field.read_with(cx, |field, _| {
        (field.text.text().to_owned(), field.selection.clone())
    });
    assert_eq!(now, (text.to_owned(), selection));
}

fn undo(field: &Entity<RichField>, cx: &mut VisualTestContext) {
    field.update_in(cx, RichField::undo);
}

fn redo(field: &Entity<RichField>, cx: &mut VisualTestContext) {
    field.update_in(cx, RichField::redo);
}

#[gpui::test]
fn the_first_undo_leaves_the_caret_in_the_middle(cx: &mut TestAppContext) {
    let (field, cx) = field("one two", cx);
    cx.simulate_keystrokes("right right right x y");
    is(&field, "onexy two", 5..5, cx);
    undo(&field, cx);
    is(&field, "one two", 3..3, cx);
    redo(&field, cx);
    is(&field, "onexy two", 5..5, cx);
}

#[gpui::test]
fn each_undo_goes_to_the_place_of_its_own_edit(cx: &mut TestAppContext) {
    let (field, cx) = field("one two", cx);
    cx.simulate_keystrokes("end x");
    std::thread::sleep(PAUSE);
    cx.simulate_keystrokes("home right y");
    is(&field, "oyne twox", 2..2, cx);
    undo(&field, cx);
    is(&field, "one twox", 1..1, cx);
    undo(&field, cx);
    is(&field, "one two", 7..7, cx);
    redo(&field, cx);
    is(&field, "one twox", 1..1, cx);
    redo(&field, cx);
    is(&field, "oyne twox", 2..2, cx);
}

#[gpui::test]
fn an_undo_selects_the_words_again_that_were_typed_over(cx: &mut TestAppContext) {
    let (field, cx) = field("one two", cx);
    cx.simulate_keystrokes("end shift-left shift-left shift-left x");
    is(&field, "one x", 5..5, cx);
    undo(&field, cx);
    is(&field, "one two", 4..7, cx);
    redo(&field, cx);
    is(&field, "one x", 5..5, cx);
}

#[gpui::test]
fn an_undo_after_a_change_from_outside_stays_in_place(cx: &mut TestAppContext) {
    let (field, cx) = field("one two", cx);
    cx.simulate_keystrokes("right right right");
    field.update(cx, |field, cx| field.show(Some(&doc("one two three")), cx));
    is(&field, "one two three", 3..3, cx);
    cx.simulate_keystrokes("x");
    undo(&field, cx);
    is(&field, "one two three", 3..3, cx);
    redo(&field, cx);
    is(&field, "onex two three", 4..4, cx);
}
