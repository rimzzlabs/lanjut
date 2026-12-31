//! The longest text that a field takes, as `maxLength` in a browser: only what
//! the person puts in gets shorter or is refused. The old text, the caret, and
//! the undo steps stay. A text that is already too long can get shorter, never
//! longer.

use std::collections::HashMap;
use std::ops::Range;

use gpui::{
    App, ClipboardItem, Context, Entity, EntityId, EntityInputHandler as _, Global, Subscription,
    Window,
};
use gpui_base::input::{InputBaseState, InputEvent, InputModeKind, Rope, RopeExt as _, Undo};
use lanjut_core::text::js_len;

#[derive(Default)]
struct Field {
    most: Option<usize>,
    /// The text before the change that comes next.
    before: Rope,
    /// The last correction: the text after it, and the text that it changed.
    /// An undo of the correction leads back to that text, so it goes one step
    /// further.
    fixed: Option<(Rope, Rope)>,
    held: Vec<Subscription>,
}

#[derive(Default)]
struct Fields(HashMap<EntityId, Field>);

impl Global for Fields {}

fn length(text: &Rope) -> usize {
    text.offset_to_offset_utf16(text.len())
}

/// The start of a text that is no longer than `room`, between two letters.
fn start_of(text: &str, room: usize) -> &str {
    let mut taken = 0;
    let end = text.char_indices().find(|(_, letter)| {
        taken += letter.len_utf16();
        taken > room
    });
    end.and_then(|(at, _)| text.get(..at)).unwrap_or(text)
}

/// What a change put in: the text up to the caret that was not there before.
fn put_in(before: &str, now: &str, caret: usize) -> Range<usize> {
    let after = now.len() - caret;
    let kept = before.len().saturating_sub(after);
    let same = before
        .char_indices()
        .zip(now.chars())
        .take_while(|((at, old), new)| *at < kept && old == new)
        .last()
        .map_or(0, |((at, old), _)| at + old.len_utf8());
    same.min(caret)..caret
}

/// The one place where two texts differ.
pub fn difference(old: &str, new: &str) -> (Range<usize>, Range<usize>) {
    let start: usize = old
        .chars()
        .zip(new.chars())
        .take_while(|(a, b)| a == b)
        .map(|(a, _)| a.len_utf8())
        .sum();
    let (rest, other) = (&old[start..], &new[start..]);
    let end: usize = rest
        .chars()
        .rev()
        .zip(other.chars().rev())
        .take_while(|(a, b)| a == b)
        .map(|(a, _)| a.len_utf8())
        .sum();
    (start..old.len() - end, start..new.len() - end)
}

/// Changes one part of a text that the person types in. It is an undo step of
/// its own, and the caret stays at its letter.
fn fix<M: InputModeKind>(
    state: &mut InputBaseState<M>,
    part: &Range<usize>,
    words: &str,
    window: &mut Window,
    cx: &mut Context<InputBaseState<M>>,
) {
    let id = cx.entity_id();
    let wrong = state.text().clone();
    let field = cx.default_global::<Fields>().0.entry(id).or_default();
    let undone = field
        .fixed
        .as_ref()
        .is_some_and(|(right, old)| *old == wrong && *right == field.before);
    if undone {
        field.fixed = None;
        return window.dispatch_action(Box::new(Undo), cx);
    }
    let caret = state.cursor();
    let text = state.text();
    let range = text.offset_to_offset_utf16(part.start)..text.offset_to_offset_utf16(part.end);
    state.replace_text_in_range(Some(range), words, window, cx);
    let caret = if caret <= part.start {
        caret
    } else if caret >= part.end {
        caret - part.len() + words.len()
    } else {
        part.start + words.len()
    };
    state.set_selected_range(caret..caret, cx);
    let right = state.text().clone();
    let field = cx.default_global::<Fields>().0.entry(id).or_default();
    field.fixed = Some((right, wrong));
}

/// Shows another text in a field while the person types in it, such as an
/// address without its `https://`.
pub fn correct<M: InputModeKind>(
    state: &mut InputBaseState<M>,
    text: &str,
    window: &mut Window,
    cx: &mut Context<InputBaseState<M>>,
) {
    let old = state.text().to_string();
    if old != text {
        let (part, words) = difference(&old, text);
        fix(state, &part, &text[words], window, cx);
    }
}

/// The room for what goes in at the selection.
fn room<M: InputModeKind>(state: &InputBaseState<M>, most: usize) -> usize {
    let text = state.text();
    let chosen = state.selected_range();
    let chosen =
        text.offset_to_offset_utf16(chosen.end) - text.offset_to_offset_utf16(chosen.start);
    let now = length(text);
    most.max(now) - (now - chosen)
}

/// Follows what a person types in a field, for `correct`.
pub fn follow<M: InputModeKind>(state: &Entity<InputBaseState<M>>, cx: &mut App) {
    let before = state.read(cx).text().clone();
    let follows = cx.observe(state, |state, cx| {
        let text = state.read(cx).text().clone();
        if let Some(field) = cx.default_global::<Fields>().0.get_mut(&state.entity_id()) {
            field.before = text;
        }
    });
    let gone = cx.observe_release(state, {
        let id = state.entity_id();
        move |_, cx| {
            cx.default_global::<Fields>().0.remove(&id);
        }
    });
    let field = Field {
        before,
        held: vec![follows, gone],
        ..Field::default()
    };
    let fields = cx.default_global::<Fields>();
    fields.0.insert(state.entity_id(), field);
}

/// Gives a field its longest text. Call it before anything else listens to the
/// field, so that nothing hears of a text that is too long.
pub fn set<M: InputModeKind>(
    state: &Entity<InputBaseState<M>>,
    most: usize,
    window: &mut Window,
    cx: &mut App,
) {
    follow(state, cx);
    let (id, weak) = (state.entity_id(), state.downgrade());
    // A letter with no room never comes in.
    let keys = cx.intercept_keystrokes(move |event, window, cx| {
        let Some(state) = weak.upgrade() else {
            return;
        };
        let state = state.read(cx);
        let stroke = &event.keystroke;
        let held = stroke.modifiers;
        let shortcut =
            (held.platform || held.control != held.alt) && !crate::keys::types_with_option(stroke);
        if shortcut || !state.presentation().focus_handle().is_focused(window) {
            return;
        }
        let letters = match (&stroke.key_char, stroke.key.as_str()) {
            (_, "enter") if state.is_multi_line() => 1,
            (_, "enter" | "tab" | "escape" | "backspace" | "delete") | (None, _) => return,
            (Some(letters), _) => js_len(letters),
        };
        if letters > room(state, most) {
            cx.stop_propagation();
        }
    });
    // What comes in another way, such as from an input method, gets shorter
    // right after.
    let changes = window.subscribe(state, cx, move |state, event: &InputEvent, window, cx| {
        if !matches!(event, InputEvent::Change) {
            return;
        }
        let before = cx.default_global::<Fields>().0.get(&state.entity_id());
        let Some(before) = before.map(|field| field.before.clone()) else {
            return;
        };
        state.update(cx, |state, cx| {
            let over = length(state.text()).saturating_sub(most.max(length(&before)));
            if over == 0 {
                return;
            }
            let now = state.text().to_string();
            let part = put_in(&before.to_string(), &now, state.cursor());
            let words = &now[part.clone()];
            let fits = start_of(words, js_len(words).saturating_sub(over));
            fix(state, &(part.start + fits.len()..part.end), "", window, cx);
        });
    });
    if let Some(field) = cx.default_global::<Fields>().0.get_mut(&id) {
        field.most = Some(most);
        field.held.extend([keys, changes]);
    }
}

/// Puts in as much of a pasted text as there is room for. Gives whether it did.
pub fn paste<M: InputModeKind>(
    state: &Entity<InputBaseState<M>>,
    clipboard: &ClipboardItem,
    window: &mut Window,
    cx: &mut App,
) -> bool {
    let fields = cx.default_global::<Fields>();
    let most = fields
        .0
        .get(&state.entity_id())
        .and_then(|field| field.most);
    let (Some(most), Some(mut words)) = (most, clipboard.text()) else {
        return false;
    };
    let one_line = !state.read(cx).is_multi_line();
    if one_line {
        words = words.replace("\r\n", " ").replace(['\r', '\n'], " ");
    }
    let fits = start_of(&words, room(state.read(cx), most)).to_owned();
    if fits.len() == words.len() {
        return false;
    }
    if !fits.is_empty() {
        state.update(cx, |state, cx| state.replace(fits, window, cx));
    }
    true
}

/// Gives a field the focus with the caret behind its text, as a browser does
/// for the first field of a dialog.
pub fn focus_end(
    input: &Entity<gpui_component::input::InputState>,
    window: &mut Window,
    cx: &mut App,
) {
    input.update(cx, |input, cx| {
        input.focus(window, cx);
        let end = input.value().len();
        input.set_selected_range(end..end, cx);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_long_text_is_cut_between_two_letters() {
        assert_eq!(start_of("abc", 3), "abc");
        assert_eq!(start_of("abcd", 3), "abc");
        assert_eq!(start_of("a👩b", 2), "a");
        assert_eq!(start_of("a👩b", 3), "a👩");
        assert_eq!(start_of("a", 0), "");
    }

    #[test]
    fn the_text_that_came_in_ends_at_the_caret() {
        assert_eq!(put_in("abc", "abXYc", 4), 2..4);
        assert_eq!(put_in("aaa", "aaaa", 1), 0..1);
        assert_eq!(put_in("aaa", "aaaa", 2), 1..2);
        assert_eq!(put_in("abc", "Xc", 1), 0..1);
        assert_eq!(put_in("", "é", 2), 0..2);
        assert_eq!(put_in("éb", "éàb", 4), 2..4);
    }

    #[test]
    fn only_the_part_that_differs_changes() {
        assert_eq!(difference("https://a.b", "a.b"), (0..8, 0..0));
        assert_eq!(difference("55a5", "555"), (2..3, 2..2));
        assert_eq!(difference("é", "è"), (0..2, 0..2));
        assert_eq!(difference("aa", "aaa"), (2..2, 2..3));
    }
}
