//! Lists with sub-points under the keys of macOS, in a form and on the page.

use lanjut_core::page_text::write_rich;
use lanjut_core::rich_edit::{Kind, RichText};

use super::*;
use crate::rich::RichField;

const THREE_LEVELS: &str = "<ul><li>one<ol><li>two<ul><li><strong>three</strong></li></ul></li>\
                            </ol></li><li>four</li></ul>";

/// The lines of a text with their signs, a sub-point two spaces further in.
fn shape(text: &RichText) -> String {
    let lines = text.lines().map(|(range, line)| {
        let sign = match line.kind {
            Kind::Paragraph => "",
            Kind::Bullet => "- ",
            Kind::Number => "1. ",
        };
        let indent = "  ".repeat(line.level.saturating_sub(1));
        format!("{indent}{sign}{}", &text.text()[range])
    });
    lines.collect::<Vec<_>>().join("\n")
}

/// The list in the summary, in the form or on the page, with the caret at its
/// end. It is in the file from the start: the test of `rescue.rs` writes all
/// that waits for a save, also of the other tests.
fn open(
    on_page: bool,
    cx: &mut TestAppContext,
) -> (Desk, Entity<RichField>, &mut VisualTestContext) {
    let mut resume = sample("en", "Before");
    let summary = resume.section_of(SectionKind::Summary).unwrap();
    let section = summary.id.clone();
    let address = Address::Entry {
        section: section.clone(),
        entry: summary.entries[0].id.clone(),
        key: "body",
    };
    let text = RichText::from_html(THREE_LEVELS).unwrap();
    write_rich(&mut resume, &address, &text);
    let (desk, cx) = desk_of(resume, cx);
    cx.simulate_resize(size(px(1440.0), px(900.0)));
    cx.run_until_parked();
    let editor = desk.editor(cx);
    if !on_page {
        editor.update(cx, |editor, cx| {
            editor.show_tab(Tab::Content, cx);
            editor.show_part(Some(Part::Section(section)), cx);
        });
    }
    still(cx);
    let field = editor.update_in(cx, |editor, window, cx| {
        if on_page {
            let texts = editor.preview().read(cx).drawn().texts.clone();
            let printed = texts.iter().find(|text| text.address == address).unwrap();
            assert!(editor.open_text(printed, Arrival::End, false, window, cx));
            return editor.page_field().unwrap();
        }
        let field = editor.inputs.values().find_map(|(input, _)| match input {
            Input::Rich(field) => Some(field.clone()),
            _ => None,
        });
        let field = field.unwrap();
        field.update(cx, |field, cx| {
            field.focus().focus(window, cx);
            field.go_to_end(window, cx);
        });
        field
    });
    cx.run_until_parked();
    (desk, field, cx)
}

/// What keys make of the list, each time from its first state, with the caret
/// at the end of the last item.
const KEYS: [(&str, &str); 16] = [
    ("tab", "- one\n  1. two\n    - three\n  - four"),
    ("tab cmd-z", LIST),
    (
        "tab cmd-z cmd-shift-z",
        "- one\n  1. two\n    - three\n  - four",
    ),
    // The caret is at the start of "three" in the next ones.
    ("up cmd-left tab", LIST),
    (
        "up cmd-left shift-tab",
        "- one\n  1. two\n  1. three\n- four",
    ),
    (
        "up cmd-left shift-tab shift-tab",
        "- one\n  1. two\n- three\n- four",
    ),
    // It is an item of the numbers then, and it goes back in as one.
    (
        "up cmd-left shift-tab tab",
        "- one\n  1. two\n    1. three\n- four",
    ),
    ("up cmd-left shift-tab cmd-z", LIST),
    ("up cmd-left backspace", "- one\n  1. two\n  three\n- four"),
    ("up cmd-left backspace cmd-z", LIST),
    (
        "up cmd-left backspace backspace",
        "- one\n  1. twothree\n- four",
    ),
    (
        "up cmd-left enter",
        "- one\n  1. two\n    - \n    - three\n- four",
    ),
    (
        "up cmd-right enter enter",
        "- one\n  1. two\n    - three\n  1. \n- four",
    ),
    ("up up cmd-right delete", "- one\n  1. two\n  three\n- four"),
    ("up up cmd-right delete cmd-z", LIST),
    // The first item cannot go deeper, so nothing of the selection does.
    ("cmd-a tab", LIST),
];

const LIST: &str = "- one\n  1. two\n    - three\n- four";

fn now(field: &Entity<RichField>, cx: &mut VisualTestContext) -> String {
    field.read_with(cx, |field, _| shape(field.text()))
}

#[test]
fn the_keys_of_a_list_act_the_same_in_a_form_and_on_the_page() {
    for on_page in [false, true] {
        for (keys, want) in KEYS {
            let mut cx = TestAppContext::single();
            let (_desk, field, cx) = open(on_page, &mut cx);
            assert_eq!(now(&field, cx), LIST);
            cx.simulate_keystrokes(keys);
            cx.run_until_parked();
            assert_eq!(now(&field, cx), want, "{keys}, on the page: {on_page}");
        }
    }
}

#[test]
fn escape_and_then_tab_leave_a_list() {
    for on_page in [false, true] {
        let mut cx = TestAppContext::single();
        let (_desk, field, cx) = open(on_page, &mut cx);
        let in_use = |cx: &mut VisualTestContext| {
            cx.update(|window, cx| field.read(cx).focus().is_focused(window))
        };
        assert!(in_use(cx));
        cx.simulate_keystrokes("escape");
        assert_eq!(in_use(cx), !on_page);
        cx.simulate_keystrokes("tab");
        cx.run_until_parked();
        assert!(!in_use(cx), "on the page: {on_page}");
        assert_eq!(now(&field, cx), LIST);
    }
}
