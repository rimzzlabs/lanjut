//! A number gets its spaces while a person types it. The caret stays at its
//! digit, and what a person types is one undo step with the spaces that came
//! with it.

use std::collections::HashMap;

use gpui::{App, Context, Entity, EntityId, EntityInputHandler as _, Global, Subscription, Window};
use gpui_component::input::{InputState, RopeExt as _};

use crate::limit::difference;

/// What the last key did. Keys that do the same share an undo step.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Does {
    Write,
    Erase,
}

#[derive(Default)]
struct Field {
    does: Option<Does>,
    /// The text after the last change. Another one comes from outside.
    left: String,
    /// The caret after the last change. A click can move it.
    caret: usize,
    /// Whether a key is on its way to the field.
    pressed: bool,
    _held: Vec<Subscription>,
}

#[derive(Default)]
struct Fields(HashMap<EntityId, Field>);

impl Global for Fields {}

fn is_kept(letter: char) -> bool {
    letter.is_ascii_digit() || letter == '+'
}

/// The place in `new` of the caret in `old`: before the digit that comes after
/// it, as on the web.
fn moved(old: &str, caret: usize, new: &str) -> usize {
    let before = &old[..caret];
    let mut kept = before.chars().filter(char::is_ascii_digit).count();
    // The first digit brings the "+" with it.
    kept += usize::from(caret > 0 && new.starts_with('+'));
    let mut places = new.char_indices().filter(|(_, letter)| is_kept(*letter));
    places.nth(kept).map_or(new.len(), |(at, _)| at)
}

/// Starts a new undo step.
fn part(state: &mut InputState) {
    state.end_undo_group();
    state.begin_undo_group();
}

/// Before a key changes the text: a new undo step when it does something else
/// than the key before, and a space gives way to the digit behind it.
fn press(state: &mut InputState, does: Option<Does>, key: &str, cx: &mut Context<InputState>) {
    let id = cx.entity_id();
    let text = state.value().to_string();
    let Some(field) = cx.default_global::<Fields>().0.get_mut(&id) else {
        return;
    };
    field.pressed = does.is_some();
    let stays = text == field.left && state.cursor() == field.caret;
    if does.is_none() || does != field.does || !stays {
        part(state);
    }
    field.does = does;
    let chosen = state.selected_range();
    if !chosen.is_empty() {
        return;
    }
    let caret = chosen.start;
    let to = match key {
        "backspace" if text[..caret].ends_with(' ') => caret - 1,
        "delete" if text[caret..].starts_with(' ') => caret + 1,
        _ => return,
    };
    state.set_selected_range(to..to, cx);
}

/// Follows what a person types in the field of a number, for `changed`.
pub fn follow(state: &Entity<InputState>, cx: &mut App) {
    let weak = state.downgrade();
    let keys = cx.intercept_keystrokes(move |event, window, cx| {
        let Some(state) = weak.upgrade() else {
            return;
        };
        if !gpui::Focusable::focus_handle(state.read(cx), cx).is_focused(window) {
            return;
        }
        let stroke = &event.keystroke;
        let held = stroke.modifiers;
        let does = match stroke.key.as_str() {
            "shift" | "control" | "alt" => return,
            "backspace" | "delete" => Some(Does::Erase),
            "enter" | "tab" | "escape" => None,
            _ if held.platform || held.control != held.alt => None,
            _ => stroke.key_char.as_ref().map(|_| Does::Write),
        };
        let plain = !held.platform && !held.control && !held.alt;
        let key = if plain { stroke.key.as_str() } else { "" };
        state.update(cx, |state, cx| press(state, does, key, cx));
    });
    let gone = cx.observe_release(state, {
        let id = state.entity_id();
        move |_, cx| {
            cx.default_global::<Fields>().0.remove(&id);
        }
    });
    let field = Field {
        left: state.read(cx).value().to_string(),
        _held: vec![keys, gone],
        ..Field::default()
    };
    cx.default_global::<Fields>()
        .0
        .insert(state.entity_id(), field);
    state.update(cx, |state, _| state.begin_undo_group());
}

/// After each change: shows the number with its spaces, in the undo step of the
/// change. What no key did, such as a paste or an undo, ends its step.
pub fn changed(
    state: &mut InputState,
    shown: &str,
    window: &mut Window,
    cx: &mut Context<InputState>,
) {
    let old = state.value().to_string();
    let id = cx.entity_id();
    let Some(field) = cx.default_global::<Fields>().0.get_mut(&id) else {
        return;
    };
    // The spaces that this put in are a change too.
    if field.left == old && old == shown {
        return;
    }
    shown.clone_into(&mut field.left);
    let typed = std::mem::take(&mut field.pressed);
    if !typed {
        field.does = None;
    }
    if old != shown {
        let caret = moved(&old, state.cursor(), shown);
        let (place, words) = difference(&old, shown);
        let text = state.text();
        let place =
            text.offset_to_offset_utf16(place.start)..text.offset_to_offset_utf16(place.end);
        state.replace_text_in_range(Some(place), &shown[words], window, cx);
        state.set_selected_range(caret..caret, cx);
    }
    let caret = state.cursor();
    if let Some(field) = cx.default_global::<Fields>().0.get_mut(&id) {
        field.caret = caret;
    }
    if !typed {
        part(state);
    }
}

/// Shows a number that did not come from this field, and forgets the steps.
pub fn show(
    state: &mut InputState,
    shown: String,
    window: &mut Window,
    cx: &mut Context<InputState>,
) {
    let id = cx.entity_id();
    if let Some(field) = cx.default_global::<Fields>().0.get_mut(&id) {
        shown.clone_into(&mut field.left);
        field.does = None;
    }
    state.set_value(shown, window, cx);
    state.begin_undo_group();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_caret_stays_at_its_digit() {
        for (old, caret, new, there) in [
            ("6", 1, "+6", 2),
            ("+628", 4, "+62 8", 5),
            ("+62 8123", 8, "+62 8123", 8),
            ("+62 812 45", 8, "+62 812 45", 8),
            ("+62 81 345", 6, "+62 813 45", 6),
            ("+62 812x 345", 8, "+62 812 345", 8),
            ("628", 0, "+62 8", 0),
            ("", 0, "", 0),
        ] {
            assert_eq!(moved(old, caret, new), there, "{old} at {caret}");
        }
    }
}
