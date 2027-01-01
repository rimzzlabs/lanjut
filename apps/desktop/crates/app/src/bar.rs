//! The words of the buttons that stand in a bar. In each language such a button
//! is about as wide as in English, so nothing beside it moves. A word that is
//! too wide has a shorter one here, and the last way out is an ellipsis. The
//! whole word of the web stays the name of the button and its tooltip. The
//! dialogs about work that can get lost, "Save" and "Cancel" always show it, see `WHOLE`.

pub mod short;

use std::collections::HashMap;

use gpui::{
    App, Bounds, ElementId, FontWeight, Global, IntoElement, ParentElement as _, Pixels,
    RenderOnce, SharedString, Styled as _, TextRun, Window, canvas, div, px,
};
use lanjut_core::feedback;
use lanjut_core::words::{self, LANGUAGES, Value};

use crate::control::Control;
use crate::theme;
use crate::ui::{self, Look};
use crate::word::Word;

/// How much wider than in English a button can be, as a share of its width.
const MORE: f32 = 0.10;

/// The least that a button can be wider, because a tenth of a button such as
/// "Edit" is less than one letter.
const LEAST: f32 = 14.0;

/// What a button holds beside its text: its sides, its icon, and the gap.
pub const ICON: f32 = 42.0;
/// The same with the icon first, where the sides are smaller.
pub const LABELED: f32 = 40.0;
pub const PLAIN: f32 = 20.0;

/// The widest that a button can be which is this wide in English, in whole
/// pixels.
pub fn widest(english: f32) -> f32 {
    (english + (english * MORE).max(LEAST)).ceil()
}

/// The buttons that always show their whole word, by the start of their keys, or
/// by the English of a word that the web does not have. They take the room that
/// the word needs. The dialogs here are about work that can get lost.
const WHOLE: [&str; 15] = [
    "Keep Lanjut open",
    "Close Lanjut",
    "conflict.",
    "editor.leave.",
    "editor.code.discard",
    "editor.paste.",
    "editor.leftovers.",
    "letter.placeholders.",
    "profile.sameName.",
    "profile.delete",
    "profile.restore.",
    "platform.grid.delete",
    "forms.common.save",
    "forms.common.cancel",
    "feedback.cancel",
];

/// The same in one language. The German button that opens the forms has room
/// beside it, and no shorter word of that language fits.
const WHOLE_IN: [(&str, &str); 1] = [("editor.chrome.edit", "de")];

pub fn is_whole(key: &str, language: &str) -> bool {
    WHOLE.iter().any(|start| key.starts_with(start)) || WHOLE_IN.contains(&(key, language))
}

/// The words of the feedback form are not with the others.
const FEEDBACK: &str = "feedback.";

/// A message of the web by its whole key, with its values.
fn web(language: &str, key: &'static str, values: &[Value]) -> String {
    match key.strip_prefix(FEEDBACK) {
        Some(name) => {
            let text = feedback::words(language).text(name);
            debug_assert!(!text.is_empty(), "no {key}");
            text.to_owned()
        }
        None => words::fill_in(language, key, values),
    }
}

/// Where each button of a bar is, by its id. Only the smoke test keeps this, to
/// measure what the person sees.
#[derive(Default)]
pub struct Seen(pub HashMap<String, Bounds<Pixels>>);

impl Global for Seen {}

/// Where each button stands in this frame, also one with no word of a bar. Only
/// the smoke test sets it.
#[derive(Default)]
pub struct Buttons(pub HashMap<String, Bounds<Pixels>>);

impl Global for Buttons {}

/// Tells `Seen` where the element around it is, which has this much at each of
/// its sides.
pub fn note(id: &ElementId, sides: (f32, f32), cx: &App) -> Option<impl IntoElement + use<>> {
    let id = cx.has_global::<Seen>().then(|| id.to_string())?;
    let place = canvas(
        move |bounds, _, cx| {
            cx.global_mut::<Seen>().0.insert(id, bounds);
        },
        |_, (), _, _| {},
    );
    let place = place.absolute().top_0().bottom_0();
    Some(place.left(px(-sides.0)).right(px(-sides.1)))
}

/// Tells `Buttons` where a button is.
pub fn place(id: &ElementId, cx: &App) -> Option<impl IntoElement + use<>> {
    let id = cx.has_global::<Buttons>().then(|| id.to_string())?;
    let place = canvas(
        move |bounds, _, cx| {
            cx.global_mut::<Buttons>().0.insert(id, bounds);
        },
        |_, (), _, _| {},
    );
    Some(place.absolute().inset_0())
}

/// `ui::labeled` for a bar.
pub fn labeled(
    id: impl Into<ElementId>,
    look: Look,
    icon: &str,
    says: impl Into<Says>,
    cx: &App,
) -> Control {
    let text = Text::new(says, LABELED);
    ui::labeled(id, look, icon, text.clone(), cx).says(text)
}

/// `ui::plain` for a bar.
pub fn plain(id: impl Into<ElementId>, look: Look, says: impl Into<Says>, cx: &App) -> Control {
    let text = Text::new(says, PLAIN);
    ui::plain(id, look, text.clone(), cx).says(text)
}

/// What a button says: the word of the web, the one that shows, and the English
/// ones that its width comes from.
#[derive(Clone, Debug, PartialEq)]
pub struct Says {
    pub full: SharedString,
    pub shown: SharedString,
    english: Vec<SharedString>,
    /// What this one button can be wider than the limit of the others.
    more: f32,
    is_whole: bool,
}

impl Says {
    /// A message with values in it.
    pub fn fill(key: &'static str, values: &[Value]) -> Self {
        let language = words::language();
        let full = web(language, key, values);
        let shown = short::of(key, language).map_or_else(
            || full.clone(),
            |message| words::fill_message(language, message, values),
        );
        Self {
            full: full.into(),
            shown: shown.into(),
            english: vec![web(LANGUAGES[0], key, values).into()],
            more: 0.0,
            is_whole: is_whole(key, language),
        }
    }

    /// A word of the feedback form by its whole key.
    pub fn report(key: &'static str) -> Self {
        debug_assert!(key.starts_with(FEEDBACK), "{key}");
        Self::fill(key, &[])
    }

    /// The width of the widest English word.
    pub fn english(&self, size: f32, window: &Window) -> f32 {
        let widths = self.english.iter().map(|text| width(text, size, window));
        widths.fold(0.0, f32::max)
    }

    /// The button shows one of these words, and its width goes by the widest.
    pub fn among(mut self, words: impl IntoIterator<Item = Word>) -> Self {
        let words = words.into_iter().map(Self::from);
        self.english.extend(words.flat_map(|says| says.english));
        self
    }

    /// The button can be this much wider than the limit of the others.
    pub const fn wider(mut self, more: f32) -> Self {
        self.more = more;
        self
    }

    /// The width of the word that shows.
    pub fn width(&self, size: f32, window: &Window) -> f32 {
        width(&self.shown, size, window)
    }

    /// The most room of the text in a button with this much beside it, and
    /// whether the text needs more.
    pub fn room(&self, beside: f32, size: f32, window: &Window) -> (f32, bool) {
        if self.is_whole {
            return (f32::INFINITY, false);
        }
        let width = |text: &SharedString| width(text, size, window);
        let english = self.english.iter().map(width).fold(0.0, f32::max);
        let room = widest(english + beside) + self.more - beside;
        (room, width(&self.shown) > room)
    }
}

impl From<Word> for Says {
    fn from(word: Word) -> Self {
        match word {
            Word::Key(key) => Self::fill(key, &[]),
            Word::Ours(words) => Self {
                full: word.text().into(),
                shown: word.text().into(),
                english: vec![words[0].into()],
                more: 0.0,
                is_whole: is_whole(words[0], words::language()),
            },
            Word::Own(text) => Self {
                full: text.into(),
                shown: text.into(),
                english: vec![text.into()],
                more: 0.0,
                is_whole: false,
            },
        }
    }
}

fn width(text: &SharedString, size: f32, window: &Window) -> f32 {
    width_in(text, size, FontWeight::MEDIUM, window)
}

/// The room that a label needs so that none of its words breaks.
pub fn widest_word(label: &str, size: f32, window: &Window) -> f32 {
    let words = label.split_whitespace();
    let widths = words.map(|word| {
        let word = SharedString::from(word.to_owned());
        width_in(&word, size, FontWeight::NORMAL, window)
    });
    widths.fold(0.0, f32::max).ceil()
}

fn width_in(text: &SharedString, size: f32, weight: FontWeight, window: &Window) -> f32 {
    let run = TextRun {
        len: text.len(),
        font: gpui::Font {
            weight,
            ..theme::window_font()
        },
        color: gpui::black(),
        background_color: None,
        underline: None,
        strikethrough: None,
    };
    let system = window.text_system();
    let line = system.shape_line(text.clone(), px(size), &[run], None);
    line.width.into()
}

/// The text of such a button.
#[derive(Clone, IntoElement)]
pub struct Text {
    pub says: Says,
    /// What the button holds beside its text: the padding, the icon, the gap.
    pub beside: f32,
    pub size: f32,
}

impl Text {
    pub fn new(says: impl Into<Says>, beside: f32) -> Self {
        Self {
            says: says.into(),
            beside,
            size: 14.0,
        }
    }

    pub const fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    /// The whole word, when the button does not show it.
    pub fn hidden(&self, window: &Window) -> Option<SharedString> {
        let (_, is_cut) = self.says.room(self.beside, self.size, window);
        (is_cut || self.says.shown != self.says.full).then(|| self.says.full.clone())
    }
}

impl From<Text> for SharedString {
    fn from(text: Text) -> Self {
        text.says.full
    }
}

impl RenderOnce for Text {
    fn render(self, window: &mut Window, _: &mut App) -> impl IntoElement {
        let (room, is_cut) = self.says.room(self.beside, self.size, window);
        let text = div().text_size(px(self.size)).whitespace_nowrap();
        let text = if is_cut {
            text.max_w(px(room)).truncate()
        } else {
            text
        };
        text.child(self.says.shown).into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_button_is_wider_by_a_tenth_or_by_the_least() {
        assert_eq!(widest(200.0), 220.0);
        assert_eq!(widest(60.0), 74.0);
    }

    #[test]
    fn a_word_that_shows_whole_has_no_shorter_one() {
        assert!(is_whole("profile.deleteTitle", "en") && !is_whole("forms.common.back", "en"));
        for (key, language, word) in short::all() {
            assert!(!is_whole(key, language), "{language} {key}: {word}");
        }
    }

    #[test]
    fn every_word_of_a_report_is_one_of_the_web() {
        let form = include_str!("feedback/mod.rs");
        let keys = form.split("Says::report(\"").skip(1);
        let keys: Vec<_> = keys.filter_map(|rest| rest.split('"').next()).collect();
        assert_eq!(keys.len(), 5);
        for key in keys {
            for language in LANGUAGES {
                let name = key.strip_prefix(FEEDBACK).unwrap();
                let text = feedback::words(language).text(name);
                assert!(!text.is_empty(), "{language}: no {key}");
            }
        }
    }
}
