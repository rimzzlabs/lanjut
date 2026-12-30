//! A text field whose letters are those of the résumé page. The page draws
//! them, and this tells where the caret and the selection are on it. The page
//! comes from another thread, so its letters can be older than the text here.
//! `Shift` leads from one to the other, and no key waits for the page.

use std::ops::Range;
use std::rc::Rc;

use gpui::{
    AppContext as _, Bounds, Context, Entity, EntityInputHandler as _, FocusHandle,
    InteractiveElement as _, IntoElement, MouseDownEvent, MouseMoveEvent, ParentElement as _,
    Pixels, Point, SharedString, StatefulInteractiveElement as _, Styled as _, Window, div, point,
    px, size,
};
use lanjut_core::page_text::{Shift, single_line};
use lanjut_core::rich_edit::RichText;
use lanjut_core::text::js_len;

use super::element::{LINE, Layout};
use super::history::History;
use super::{FIELD, Nest, RichEvent, RichField, Unnest};
use crate::word::Word;

/// How a field on the page differs from one in the side panel.
#[derive(Clone, Copy)]
pub struct PageMode {
    /// A plain text: one line, and no formatting.
    pub one_line: bool,
    /// The most letters that it takes, as a browser counts them.
    pub most: Option<usize>,
}

/// One printed line, in the coordinates of the window.
#[derive(Clone, Debug)]
pub struct PageLine {
    pub page: usize,
    pub row: usize,
    pub area: Bounds<Pixels>,
    /// The bytes of its row that a caret can stand before, with the x of each
    /// from the left of the line.
    pub stops: Vec<(usize, Pixels)>,
    /// The size of its letters, and the width of a space.
    pub letters: Pixels,
    pub space: Pixels,
}

/// Where the printed letters of one text are.
pub struct PageLines {
    /// The text that was printed.
    printed: String,
    /// The bytes of each of its lines.
    rows: Vec<Range<usize>>,
    lines: Vec<PageLine>,
}

/// The place of a caret on the page.
#[derive(Clone, Copy, Debug)]
pub struct Caret {
    pub page: usize,
    pub at: Point<Pixels>,
    pub height: Pixels,
    pub letters: Pixels,
}

impl PageLines {
    pub fn new(text: &RichText, one_line: bool, lines: Vec<PageLine>) -> Self {
        let printed = text.text().to_owned();
        let mut rows: Vec<_> = text.lines().map(|(range, _)| range).collect();
        // The page leaves out the spaces before a plain text.
        if let Some(first) = rows.first_mut().filter(|_| one_line) {
            first.start = printed.len() - printed.trim_start().len();
        }
        Self {
            printed,
            rows,
            lines,
        }
    }

    fn row(&self, line: &PageLine) -> Range<usize> {
        let end = self.printed.len()..self.printed.len();
        self.rows.get(line.row).cloned().unwrap_or(end)
    }

    fn start(&self, line: &PageLine) -> usize {
        let row = self.row(line);
        let col = line.stops.first().map_or(0, |stop| stop.0);
        (row.start + col).min(row.end)
    }

    fn end(&self, line: &PageLine) -> usize {
        let row = self.row(line);
        let col = line.stops.last().map_or(0, |stop| stop.0);
        (row.start + col).min(row.end)
    }

    /// The line of a place. At a wrap, one place is on two lines.
    fn line_of(&self, at: usize, ends_line: bool) -> Option<usize> {
        let starts = |line: &PageLine| self.start(line) <= at && at >= self.row(line).start;
        let found = self.lines.iter().rposition(starts);
        let index = found.or((!self.lines.is_empty()).then_some(0))?;
        let before = index.checked_sub(1).filter(|before| {
            let (line, before) = (&self.lines[index], &self.lines[*before]);
            ends_line && before.row == line.row && self.start(line) == at
        });
        Some(before.unwrap_or(index))
    }

    fn x(&self, line: &PageLine, at: usize) -> Pixels {
        let row = self.row(line);
        let col = at.min(row.end).saturating_sub(row.start);
        if let Some(stop) = line.stops.iter().find(|stop| stop.0 >= col) {
            return line.area.left() + stop.1;
        }
        // The page does not print the spaces at the end of a line.
        let spaces = self.printed.get(self.end(line)..at.min(row.end));
        let spaces = spaces.map_or(0, |spaces| spaces.chars().count());
        line.area.right() + line.space * spaces as f32
    }

    fn caret(&self, at: usize, ends_line: bool) -> Option<Caret> {
        let line = &self.lines[self.line_of(at, ends_line)?];
        Some(Caret {
            page: line.page,
            at: point(self.x(line, at), line.area.top()),
            height: line.area.size.height,
            letters: line.letters,
        })
    }

    fn on_line(&self, line: &PageLine, x: Pixels) -> usize {
        let far = |stop: &&(usize, Pixels)| f32::from(line.area.left() + stop.1 - x).abs();
        let stop = line
            .stops
            .iter()
            .min_by(|one, other| far(one).total_cmp(&far(other)));
        let row = self.row(line);
        (row.start + stop.map_or(0, |stop| stop.0)).min(row.end)
    }

    /// The closest place to a point, and whether it is the end of a line that
    /// goes on under it.
    fn closest(&self, at: Point<Pixels>) -> (usize, bool) {
        let away = |line: &PageLine| {
            let area = &line.area;
            f32::from((area.top() - at.y).max(at.y - area.bottom())).max(0.0)
        };
        let line = self
            .lines
            .iter()
            .min_by(|one, other| away(one).total_cmp(&away(other)));
        line.map_or((0, false), |line| {
            let place = self.on_line(line, at.x);
            (place, place == self.end(line) && place != self.start(line))
        })
    }

    /// The boxes that a range covers, each with its page.
    fn covered(&self, range: &Range<usize>) -> Vec<(usize, Bounds<Pixels>)> {
        let mut boxes = Vec::new();
        for line in &self.lines {
            let (start, end) = (self.start(line), self.row(line).end);
            let next = self.end(line);
            if range.end < start || range.start > end || (range.start >= next && next < end) {
                continue;
            }
            let from = self.x(line, range.start.max(start));
            let mut to = self.x(line, range.end.min(next.max(start)));
            // A line with no words that the selection goes past.
            if to <= from && range.end > end && range.start <= start {
                to = from + px(4.0);
            }
            if to > from {
                let area = Bounds::new(
                    point(from, line.area.top()),
                    size(to - from, line.area.size.height),
                );
                boxes.push((line.page, area));
            }
        }
        boxes
    }

    /// The box around all of its lines.
    pub fn bounds(&self) -> Bounds<Pixels> {
        let areas = self.lines.iter().map(|line| line.area);
        areas
            .reduce(|one, other| one.union(&other))
            .unwrap_or_default()
    }
}

/// The lines of a field, drawn by itself or by the page.
#[derive(Clone)]
pub(super) enum Lines {
    Own(Rc<Layout>),
    Page(Rc<PageLines>),
}

impl RichField {
    /// A field with no look of its own, for a text on the page.
    pub fn on_page(
        text: RichText,
        mode: PageMode,
        label: impl Into<SharedString>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let mut field = Self::new(None, Word::Own(""), Word::Own(""), window, cx);
        field.history = History::new(text.clone());
        field.text = text;
        field.label = label.into();
        field.page = Some(mode);
        field
    }

    pub const fn text(&self) -> &RichText {
        &self.text
    }

    pub const fn focus(&self) -> &FocusHandle {
        &self.focus
    }

    pub fn selection(&self) -> Range<usize> {
        self.selection.clone()
    }

    pub(super) fn is_one_line(&self) -> bool {
        self.page.is_some_and(|page| page.one_line)
    }

    /// Whether the person is still at this text. The popover of a link belongs
    /// to it.
    pub fn is_in_use(&self, window: &Window) -> bool {
        self.focus.is_focused(window) || self.link_open.is_some()
    }

    /// Takes the lines that the page shows now.
    pub fn follow_page(&mut self, lines: PageLines) {
        let bounds = lines.bounds();
        self.layout = Some((Lines::Page(Rc::new(lines)), bounds));
    }

    /// Where the text is in the window.
    pub fn page_bounds(&self) -> Option<Bounds<Pixels>> {
        self.layout.as_ref().map(|(_, bounds)| *bounds)
    }

    /// Whether the caret still has to come into view.
    pub const fn is_linking(&self) -> bool {
        self.link_open.is_some()
    }

    pub const fn wants_view(&self) -> bool {
        self.follow
    }

    pub const fn is_in_view(&mut self) {
        self.follow = false;
    }

    fn shift(&self, lines: &PageLines) -> Shift {
        Shift::between(&lines.printed, self.text.text(), self.head())
    }

    /// The top left corner of a caret, from the corner of the field.
    pub(super) fn point_of(&self, offset: usize) -> Option<Point<Pixels>> {
        let (lines, bounds) = self.layout.as_ref()?;
        match lines {
            Lines::Own(layout) => Some(layout.position(offset)),
            Lines::Page(lines) => {
                let at = self.shift(lines).to_old(offset);
                Some(lines.caret(at, self.ends_line)?.at - bounds.origin)
            }
        }
    }

    pub(super) fn height_at(&self, offset: usize) -> Pixels {
        match &self.layout {
            Some((Lines::Page(lines), _)) => {
                let at = self.shift(lines).to_old(offset);
                let caret = lines.caret(at, self.ends_line);
                caret.map_or(LINE, |caret| caret.height)
            }
            _ => LINE,
        }
    }

    /// The place in the text at a point of the window.
    pub(super) fn offset_at(&self, at: Point<Pixels>) -> (usize, bool) {
        match &self.layout {
            Some((Lines::Own(layout), bounds)) => (layout.offset(at - bounds.origin), false),
            Some((Lines::Page(lines), _)) => {
                let (place, ends_line) = lines.closest(at);
                let place = self.shift(lines).to_new(place).min(self.text.len());
                (self.floor(place), ends_line)
            }
            None => (0, false),
        }
    }

    /// The place one printed line up or down, under a column of the field.
    pub(super) fn page_step(&self, lines: &PageLines, column: Pixels, down: bool) -> usize {
        let shift = self.shift(lines);
        let Some(on) = lines.line_of(shift.to_old(self.head()), self.ends_line) else {
            return self.head();
        };
        let next = if down {
            Some(on + 1).filter(|next| *next < lines.lines.len())
        } else {
            on.checked_sub(1)
        };
        let Some(next) = next else {
            return if down { self.text.len() } else { 0 };
        };
        let x = lines.bounds().left() + column;
        let place = shift.to_new(lines.on_line(&lines.lines[next], x));
        self.floor(place.min(self.text.len()))
    }

    /// The start or the end of the printed line at the caret.
    pub(super) fn page_edge(&self, lines: &PageLines, end: bool) -> usize {
        let shift = self.shift(lines);
        let Some(on) = lines.line_of(shift.to_old(self.head()), self.ends_line) else {
            return self.head();
        };
        let line = &lines.lines[on];
        // The spaces after the last word of a text belong to its end.
        let goes_on = lines
            .lines
            .get(on + 1)
            .is_some_and(|next| next.row == line.row);
        let place = match (end, goes_on) {
            (false, _) => return self.floor(shift.to_new_start(lines.start(line))),
            (true, true) => lines.end(line),
            (true, false) => return self.text.line_range(self.head()).end,
        };
        self.floor(shift.to_new(place).min(self.text.len()))
    }

    /// The caret, when one shows: at no selection, and not in a blink.
    pub fn page_caret(&self) -> Option<Caret> {
        let (Lines::Page(lines), _) = self.layout.as_ref()? else {
            return None;
        };
        lines.caret(self.shift(lines).to_old(self.head()), self.ends_line)
    }

    pub const fn shows_caret(&self) -> bool {
        self.caret_shows && self.selection.start == self.selection.end
    }

    fn covered(&self, range: &Range<usize>) -> Vec<(usize, Bounds<Pixels>)> {
        let Some((Lines::Page(lines), _)) = &self.layout else {
            return Vec::new();
        };
        let shift = self.shift(lines);
        lines.covered(&(shift.to_old(range.start)..shift.to_old(range.end)))
    }

    /// What the selection covers on each page.
    pub fn selected(&self) -> Vec<(usize, Bounds<Pixels>)> {
        if self.selection.is_empty() {
            return Vec::new();
        }
        self.covered(&self.selection)
    }

    /// The part that an input method still composes.
    pub fn composed(&self) -> Vec<(usize, Bounds<Pixels>)> {
        self.marked
            .as_ref()
            .map_or_else(Vec::new, |range| self.covered(range))
    }

    /// What of a text has room in place of a range. A plain text takes no
    /// line breaks.
    pub(super) fn fitting(&self, range: &Range<usize>, text: &str) -> String {
        let Some(mode) = self.page.filter(|mode| mode.one_line) else {
            return text.into();
        };
        let mut words = single_line(text);
        if words.is_empty() && !text.is_empty() {
            words = " ".into();
        }
        let Some(most) = mode.most else {
            return words;
        };
        let now = js_len(self.text.text());
        let gone = js_len(&self.text.text()[range.clone()]);
        let mut room = most.max(now) - (now - gone);
        if now > most {
            room = room.min(gone);
        }
        let mut fits = String::new();
        for letter in words.chars() {
            let Some(left) = room.checked_sub(letter.len_utf16()) else {
                break;
            };
            room = left;
            fits.push(letter);
        }
        fits
    }

    /// Shows a text that changed in the résumé, such as by an undo. The caret
    /// stays at its letter.
    pub fn show_text(&mut self, text: RichText, window: &Window, cx: &mut Context<Self>) {
        let shift = Shift::between(self.text.text(), text.text(), text.len());
        let at = shift.to_new(self.head()).min(text.len());
        self.text = text;
        self.marked = None;
        self.next_style = None;
        self.rule = None;
        self.reversed = false;
        let at = self.floor(at);
        self.selection = at..at;
        self.follow = true;
        window.notify_text_input_changed(&self.focus);
        self.restart_blink(cx);
    }

    pub fn go_to_start(&mut self, window: &Window, cx: &mut Context<Self>) {
        self.go(0, false, window, cx);
    }

    pub fn go_to_end(&mut self, window: &Window, cx: &mut Context<Self>) {
        self.go(self.text.len(), false, window, cx);
    }

    /// Puts the caret at a point of the window.
    pub fn go_to_point(&mut self, at: Point<Pixels>, window: &Window, cx: &mut Context<Self>) {
        let (place, ends_line) = self.offset_at(at);
        self.go(place, false, window, cx);
        self.ends_line = ends_line;
    }

    /// What a key types into a text that opens for it.
    pub fn type_text(&mut self, text: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.replace_text_in_range(None, text, window, cx);
    }

    pub fn press(&mut self, event: &MouseDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        self.on_mouse_down(event, window, cx);
    }

    pub fn drag(&mut self, event: &MouseMoveEvent, window: &mut Window, cx: &mut Context<Self>) {
        self.on_drag(event, window, cx);
    }

    pub const fn release(&mut self) {
        self.dragging = false;
    }

    /// The keys that mean something else on the page. Undo and redo go to the
    /// résumé, whose steps are the only ones.
    pub(super) fn page_key(
        &mut self,
        key: &str,
        ctrl: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let one_line = self.is_one_line();
        match key {
            "escape" => cx.emit(RichEvent::Done),
            "enter" if one_line => cx.emit(RichEvent::Done),
            "k" if ctrl && one_line => cx.emit(RichEvent::Link),
            "k" if ctrl => self.open_link(window, cx),
            "b" | "i" if ctrl && one_line => {}
            _ => return false,
        }
        true
    }

    /// The link or the word at the caret, for a shortcut that needs a text.
    pub(super) fn open_link(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.selection.is_empty() {
            let linked = self.text.link_at(&self.selection).map(|link| link.0);
            let line = self.text.line_range(self.head());
            let text = &self.text.text()[line.clone()];
            let at = self.head() - line.start;
            let before = text[..at].rfind(char::is_whitespace).map_or(0, |space| {
                space + text[space..].chars().next().map_or(0, char::len_utf8)
            });
            let after = text[at..].find(char::is_whitespace);
            let after = after.map_or(text.len(), |space| at + space);
            let word = line.start + before..line.start + after;
            let range = linked.unwrap_or(word);
            if range.is_empty() {
                return;
            }
            self.selection = range;
            self.reversed = false;
            self.moved(window, cx);
        }
        self.show_link(Some(true), window, cx);
    }

    /// The keys of a text on the page. The page draws the text itself.
    pub(super) fn bare(&self, window: &Window, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let bubble = (!self.is_one_line()).then(|| self.bubble(window, cx));
        div()
            .absolute()
            .size_0()
            .child(
                div()
                    .id("page-text")
                    .role(gpui::Role::TextInput)
                    .aria_label(self.label.clone())
                    .key_context(FIELD)
                    .track_focus(&self.focus)
                    .on_action(cx.listener(|_, _: &Nest, _, cx| cx.emit(RichEvent::Next(true))))
                    .on_action(cx.listener(|_, _: &Unnest, _, cx| cx.emit(RichEvent::Next(false))))
                    .on_key_down(cx.listener(Self::on_key)),
            )
            .children(bubble.flatten())
    }
}

/// A field on the page, for the smoke test and for the editor.
pub fn field_on_page(
    text: RichText,
    mode: PageMode,
    label: String,
    window: &mut Window,
    cx: &mut Context<crate::editor::Editor>,
) -> Entity<RichField> {
    cx.new(|cx| RichField::on_page(text, mode, label, window, cx))
}

#[cfg(test)]
mod tests {
    use super::*;
    use lanjut_core::page_text::one_line;

    fn line(row: usize, y: f32, stops: &[(usize, f32)]) -> PageLine {
        let width = stops.last().map_or(0.0, |stop| stop.1);
        PageLine {
            page: 0,
            row,
            area: Bounds::new(point(px(100.0), px(y)), size(px(width), px(20.0))),
            stops: stops.iter().map(|(at, x)| (*at, px(*x))).collect(),
            letters: px(14.0),
            space: px(4.0),
        }
    }

    /// "one two  " on two lines, with "two" on the second one.
    fn wrapped() -> PageLines {
        let lines = vec![
            line(0, 0.0, &[(0, 0.0), (1, 10.0), (2, 20.0), (3, 30.0)]),
            line(0, 20.0, &[(4, 0.0), (5, 10.0), (6, 20.0), (7, 30.0)]),
        ];
        PageLines::new(&one_line("one two  "), true, lines)
    }

    #[test]
    fn a_wrap_has_two_places_for_the_caret() {
        let lines = wrapped();
        let at = |offset, ends| lines.caret(offset, ends).unwrap().at;
        assert_eq!(at(4, false), point(px(100.0), px(20.0)));
        assert_eq!(at(4, true), point(px(134.0), px(0.0)));
        assert_eq!(at(3, false), point(px(130.0), px(0.0)));
        // The spaces at the end show their width.
        assert_eq!(at(9, false), point(px(138.0), px(20.0)));
    }

    #[test]
    fn a_click_beside_a_line_goes_to_its_end() {
        let lines = wrapped();
        assert_eq!(lines.closest(point(px(900.0), px(5.0))), (3, true));
        assert_eq!(lines.closest(point(px(0.0), px(500.0))), (4, false));
        assert_eq!(lines.closest(point(px(112.0), px(-9.0))), (1, false));
    }

    #[test]
    fn a_selection_covers_only_its_part_of_each_line() {
        let covered = wrapped().covered(&(1..5));
        let sides: Vec<_> = covered
            .iter()
            .map(|(_, area)| (f32::from(area.left()), f32::from(area.right())))
            .collect();
        assert_eq!(sides, [(110.0, 130.0), (100.0, 110.0)]);
    }

    #[test]
    fn a_space_before_a_text_does_not_move_its_letters() {
        let lines = vec![line(0, 0.0, &[(0, 0.0), (3, 12.0), (6, 24.0)])];
        let lines = PageLines::new(&one_line(" 林晓"), true, lines);
        assert_eq!(lines.caret(4, false).unwrap().at.x, px(112.0));
        assert_eq!(lines.caret(0, false).unwrap().at.x, px(100.0));
        assert_eq!(lines.closest(point(px(500.0), px(0.0))).0, 7);
        assert!(
            PageLines::new(&one_line(""), true, Vec::new())
                .caret(0, false)
                .is_none()
        );
    }
}
