//! The line under the code that says how the keyboard leaves it.

use gpui::{Bounds, Modifiers, MouseButton, Pixels, point, size};
use lanjut_core::code_edit::CodeFormat;
use lanjut_core::words::LANGUAGES;

use super::places::{alone, code};
use super::*;

fn bounds(name: &'static str, cx: &mut VisualTestContext) -> Bounds<Pixels> {
    cx.debug_bounds(name).expect(name)
}

/// Whether the words show whole beside the status, or not at all.
fn shows(cx: &mut VisualTestContext) -> bool {
    let (status, keys) = (bounds("code-status", cx), bounds("code-keys", cx));
    if keys.top() >= status.bottom() {
        return false;
    }
    assert_eq!(keys.top(), status.top());
    assert!(status.right() < keys.left() && keys.right() < bounds("code-footer", cx).right());
    true
}

/// Pulls the edge between the code and the page to a place.
fn pull(to: f32, cx: &mut VisualTestContext) {
    let edge = bounds("code-footer", cx).right();
    let at = |x| point(x, px(400.0));
    cx.simulate_mouse_down(at(edge), MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_move(at(px(to + 20.0)), MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_move(at(px(to)), MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_up(at(px(to)), MouseButton::Left, Modifiers::none());
    cx.run_until_parked();
}

#[gpui::test]
fn the_words_about_the_keys_follow_the_language_and_are_never_cut(cx: &mut TestAppContext) {
    if !alone(
        "menu_bar::tests::code_keys::the_words_about_the_keys_follow_the_language_and_are_never_cut",
    ) {
        return;
    }
    let (desk, cx) = desk(cx);
    code(&desk, cx);
    let mut widths = Vec::new();
    for broken in [false, true] {
        if broken {
            desk.editor(cx).update_in(cx, |editor, window, cx| {
                editor.set_code_format(CodeFormat::Json, window, cx);
            });
            cx.run_until_parked();
            cx.simulate_keystrokes("cmd-a");
            cx.simulate_input("{ \"a long text with an error\": ");
            cx.run_until_parked();
        }
        for id in LANGUAGES {
            desk.workspace
                .update_in(cx, |this, window, cx| this.pick_language(id, window, cx));
            cx.simulate_resize(size(px(1024.0), px(768.0)));
            cx.run_until_parked();
            assert!(shows(cx), "{id} {broken}");
            assert!(cx.debug_bounds("kbd:Esc").is_some());
            let keys = f32::from(bounds("code-keys", cx).size.width);
            cx.simulate_resize(size(px(1280.0), px(768.0)));
            cx.run_until_parked();
            pull(0.0, cx);
            let pane = f32::from(bounds("code-footer", cx).size.width);
            // The edge stops at 30 percent of what the code and the page share.
            assert!((316.0..323.0).contains(&pane), "{id} {broken}: {pane}");
            // Only the words of Chinese fit there, and not beside an error.
            assert_eq!(shows(cx), id == "zh" && !broken, "{id} {broken}");
            pull(900.0, cx);
            widths.push(keys);
        }
    }
    let differ = |at: usize| widths[at] != widths[at + 1];
    assert!((0..LANGUAGES.len() - 1).all(differ), "{widths:?}");
}
