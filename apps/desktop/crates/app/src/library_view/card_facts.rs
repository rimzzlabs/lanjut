//! The line under the name of a card in the library: the template, the letters,
//! and the last edit. It wraps at its spaces, so the rows of the grid have
//! different heights, and this module knows them before they are drawn.

use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;

use gpui::{SharedString, TextRun, Window, px};
use lanjut_core::model::Resume;
use lanjut_core::words::language;

use crate::theme;

const SIZE: f32 = 12.0;
/// The no-break space.
const HOLD: char = '\u{a0}';
pub const LINE: f32 = 16.0;
/// The name, the readiness, and the two gaps around the line.
const BESIDE: f32 = 20.0 + 4.0 + 4.0 + 16.0;
/// Under this width of the text, the mark of the last edit takes a line of its
/// own under the name. The text of a row in the list is always wider.
const NARROW: f32 = 224.0;
pub const MARK_GAP: f32 = 2.0;
/// The gap between two rows of the grid.
pub const ROW_GAP: f32 = 40.0;

pub type Lines = Rc<[SharedString]>;

pub fn mark_goes_below(room: f32) -> bool {
    room < NARROW
}

/// How high everything under the page of a card is. `below`: the mark of the
/// last edit is under the name.
fn height(lines: usize, below: bool) -> f32 {
    let mark = if below { MARK_GAP + LINE } else { 0.0 };
    LINE.mul_add(lines.max(1) as f32, BESIDE) + mark
}

/// Breaks a text at its spaces. What no-break spaces hold together goes to the
/// next line as one, and only breaks inside when it is wider than a line. A dot
/// never starts a line.
fn wrap(text: &str, room: f32, width: &dyn Fn(&str) -> f32) -> Vec<String> {
    if width(text) <= room {
        return vec![text.to_owned()];
    }
    let mut lines: Vec<String> = Vec::new();
    for word in text.split(' ') {
        let longer = lines.last().map(|line| format!("{line} {word}"));
        if let Some(line) = longer.filter(|line| width(line) <= room) {
            lines.pop();
            lines.push(line);
        } else if word.contains(HOLD) && width(word) > room {
            let loose = word.replace(HOLD, " ").replace(" ·", "\u{a0}·");
            if loose == word {
                lines.push(loose);
            } else {
                lines.extend(wrap(&loose, room, width));
            }
        } else {
            lines.push(word.to_owned());
        }
    }
    lines
}

pub fn width_of(text: &str, window: &Window) -> f32 {
    let run = TextRun {
        len: text.len(),
        font: theme::window_font(),
        color: gpui::black(),
        background_color: None,
        underline: None,
        strikethrough: None,
    };
    let system = window.text_system();
    let line = system.shape_line(text.to_owned().into(), px(SIZE), &[run], None);
    line.width.into()
}

struct Known {
    text: String,
    lines: Lines,
}

/// One row of the grid, from the start of the first one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Row {
    pub top: f32,
    pub height: f32,
    /// A row far from the screen only keeps its place.
    pub near: bool,
}

/// What the rows of the grid need.
pub struct Grid {
    pub count: usize,
    /// The height of the page of a card with the gap under it.
    pub page: f32,
    /// The width of the text under it.
    pub column: f32,
    /// The part of the grid to draw.
    pub from: f32,
    pub to: f32,
}

/// The lines of each card. A text is measured once for its width.
#[derive(Default)]
pub struct CardFacts {
    room: f32,
    language: &'static str,
    known: HashMap<String, Known>,
    order: Vec<String>,
    rows: Vec<Row>,
}

impl CardFacts {
    fn fit(&mut self, room: f32) {
        if (self.room, self.language) != (room, language()) {
            (self.room, self.language) = (room, language());
            self.known.clear();
            self.rows.clear();
        }
    }

    /// The lines of a card on the screen.
    pub fn lines(&mut self, id: &str, text: String, room: f32, window: &Window) -> Lines {
        self.fit(room);
        if let Some(known) = self.known.get(id).filter(|known| known.text == text) {
            return known.lines.clone();
        }
        let lines = wrap(&text, room, &|text| width_of(text, window));
        let lines: Lines = lines.into_iter().map(SharedString::from).collect();
        let known = Known {
            text,
            lines: lines.clone(),
        };
        self.known.insert(id.to_owned(), known);
        lines
    }

    /// Each row is as high as its highest card. The words of a card far away
    /// are not read again: its time changes when it comes near.
    pub fn rows(
        &mut self,
        found: &[Arc<Resume>],
        latest: Option<&str>,
        grid: &Grid,
        window: &Window,
        text: impl Fn(&Resume) -> String,
    ) -> Vec<Row> {
        self.fit(grid.column);
        let mut top = 0.0;
        let row = |cards: &[Arc<Resume>]| {
            let near = top + grid.page + height(1, false) + ROW_GAP > grid.from && top < grid.to;
            let heights = cards.iter().map(|card| {
                let lines = match self.known.get(&card.id) {
                    Some(known) if !near => known.lines.len(),
                    _ => self.lines(&card.id, text(card), grid.column, window).len(),
                };
                let is_latest = latest == Some(card.id.as_str());
                height(lines, is_latest && mark_goes_below(grid.column))
            });
            let height = grid.page + heights.fold(0.0, f32::max);
            let row = Row { top, height, near };
            top += height + ROW_GAP;
            row
        };
        found.chunks(grid.count).map(row).collect()
    }

    /// How far the row at `top` moved since the last frame, because the words
    /// above it take more or fewer lines now. The scroll follows it, so nothing
    /// jumps under the eye.
    pub fn moved(&mut self, found: &[Arc<Resume>], rows: &[Row], top: f32) -> f32 {
        let same = self.rows.len() == rows.len()
            && self.order.len() == found.len()
            && self
                .order
                .iter()
                .zip(found)
                .all(|(id, card)| *id == card.id);
        let seen = self.rows.iter().position(|row| row.top + row.height > top);
        let by = seen
            .filter(|_| same)
            .map_or(0.0, |at| rows[at].top - self.rows[at].top);
        if !same {
            self.order = found.iter().map(|card| card.id.clone()).collect();
        }
        self.rows = rows.to_vec();
        by
    }
}

#[cfg(test)]
mod tests {
    use lanjut_core::words::LANGUAGES;

    use super::*;
    use crate::copy::library as text;

    /// Each letter is as wide as in a font of one width.
    fn count(text: &str) -> f32 {
        text.chars().count() as f32
    }

    #[test]
    fn the_line_of_a_card_loses_nothing_in_any_language() {
        let ago = [
            "10 minutes ago",
            "10 menit yang lalu",
            "il y a 10 minutes",
            "hace 10 minutos",
            "vor 10 Minuten",
            "há 10 minutos",
            "10分钟前",
        ];
        for (language, ago) in LANGUAGES.into_iter().zip(ago) {
            for letters in [0, 1, 12] {
                let whole = text::facts_in(language, "Klasik", letters, ago);
                assert!(whole.starts_with("Klasik\u{a0}· "), "{language}: {whole}");
                for room in [20.0, 28.0, 40.0, 90.0] {
                    let lines = wrap(&whole, room, &count);
                    let plain = |text: &str| text.replace(HOLD, " ");
                    assert_eq!(plain(&lines.join(" ")), plain(&whole), "{language}");
                    assert!(lines.iter().all(|line| !line.starts_with('·')));
                }
            }
        }
    }

    #[test]
    fn a_line_breaks_only_where_it_has_to() {
        assert_eq!(wrap("aa bb cc", 8.0, &count), ["aa bb cc"]);
        assert_eq!(wrap("aa bb cc", 7.0, &count), ["aa bb", "cc"]);
        assert_eq!(wrap("aa\u{a0}· bb", 4.0, &count), ["aa\u{a0}·", "bb"]);
        // A word with no room stays whole.
        assert_eq!(wrap("a longword b", 4.0, &count), ["a", "longword", "b"]);
    }

    #[test]
    fn the_last_edit_goes_to_the_next_line_in_one_piece() {
        let whole = text::facts_in("de", "Klasik", 1, "vor 10 Minuten");
        let edit = "Bearbeitet\u{a0}vor\u{a0}10\u{a0}Minuten";
        assert_eq!(
            wrap(&whole, 40.0, &count),
            ["Klasik\u{a0}· 1 Anschreiben\u{a0}·", edit]
        );
        // It breaks inside only where a whole line is too short for it.
        assert_eq!(wrap(&whole, 25.0, &count).last().unwrap(), edit);
        assert_eq!(
            wrap(&whole, 24.0, &count)[1..],
            ["Bearbeitet vor 10", "Minuten"]
        );
    }

    #[test]
    fn one_line_keeps_the_height_that_a_card_had() {
        assert_eq!(height(1, false), 60.0);
        assert_eq!(height(2, false), 76.0);
    }

    #[test]
    fn the_mark_of_the_last_edit_goes_below_the_name_in_a_narrow_card() {
        assert!(mark_goes_below(223.0));
        assert!(!mark_goes_below(224.0));
        assert_eq!(height(1, true), 78.0);
        assert_eq!(height(2, true), 94.0);
    }

    #[test]
    fn a_line_more_above_the_screen_moves_the_scroll_along() {
        let card = |id: &str| {
            let mut resume = lanjut_core::model::sample("en", "");
            resume.id = id.to_owned();
            Arc::new(resume)
        };
        let found = [card("a"), card("b")];
        let row = |top, height| Row {
            top,
            height,
            near: true,
        };
        let mut facts = CardFacts::default();
        let before = [row(0.0, 100.0), row(140.0, 100.0)];
        let after = [row(0.0, 116.0), row(156.0, 100.0)];
        assert_eq!(facts.moved(&found, &before, 150.0), 0.0);
        assert_eq!(facts.moved(&found, &after, 150.0), 16.0);
        // The card that grows is on the screen itself: its start stays.
        assert_eq!(facts.moved(&found, &before, 20.0), 0.0);
        // Another order is a move that the person made.
        facts.moved(&found, &before, 150.0);
        assert_eq!(facts.moved(&[card("b"), card("a")], &after, 150.0), 0.0);
    }
}
