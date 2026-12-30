//! Where the printed letters of one text are, for the caret and the selection.

use std::ops::Range;

use gpui::{Bounds, Pixels, Point, point, px, size};
use lanjut_core::letter_words::placeholder_spans;
use lanjut_core::rich_edit::RichText;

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
    pub(super) printed: String,
    /// The bytes of each of its lines.
    rows: Vec<Range<usize>>,
    pub(super) lines: Vec<PageLine>,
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

    pub(super) fn row(&self, line: &PageLine) -> Range<usize> {
        let end = self.printed.len()..self.printed.len();
        self.rows.get(line.row).cloned().unwrap_or(end)
    }

    pub(super) fn start(&self, line: &PageLine) -> usize {
        let row = self.row(line);
        let col = line.stops.first().map_or(0, |stop| stop.0);
        (row.start + col).min(row.end)
    }

    pub(super) fn end(&self, line: &PageLine) -> usize {
        let row = self.row(line);
        let col = line.stops.last().map_or(0, |stop| stop.0);
        (row.start + col).min(row.end)
    }

    /// The line of a place. At a wrap, one place is on two lines.
    pub(super) fn line_of(&self, at: usize, ends_line: bool) -> Option<usize> {
        let starts = |line: &PageLine| self.start(line) <= at && at >= self.row(line).start;
        let found = self.lines.iter().rposition(starts);
        let index = found.or((!self.lines.is_empty()).then_some(0))?;
        let before = index.checked_sub(1).filter(|before| {
            let (line, before) = (&self.lines[index], &self.lines[*before]);
            ends_line && before.row == line.row && self.start(line) == at
        });
        Some(before.unwrap_or(index))
    }

    pub(super) fn x(&self, line: &PageLine, at: usize) -> Pixels {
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

    pub(super) fn caret(&self, at: usize, ends_line: bool) -> Option<Caret> {
        let line = &self.lines[self.line_of(at, ends_line)?];
        Some(Caret {
            page: line.page,
            at: point(self.x(line, at), line.area.top()),
            height: line.area.size.height,
            letters: line.letters,
        })
    }

    pub(super) fn on_line(&self, line: &PageLine, x: Pixels) -> usize {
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
    pub(super) fn closest(&self, at: Point<Pixels>) -> (usize, bool) {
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
    pub(super) fn covered(&self, range: &Range<usize>) -> Vec<(usize, Bounds<Pixels>)> {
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

    /// The boxes behind the placeholders of a letter, each with its page. They
    /// are as high as the letters, as a browser draws them.
    pub fn placeholders(&self) -> Vec<(usize, Bounds<Pixels>)> {
        let spans = placeholder_spans(&self.printed).into_iter();
        let boxes = spans.flat_map(|span| self.covered(&span));
        let letters = self.lines.first().map_or(px(0.0), |line| line.letters);
        let height = letters * 1.21;
        boxes
            .map(|(page, area)| {
                let top = area.top() + (area.size.height - height) / 2.0;
                let corner = point(area.left(), top);
                (page, Bounds::new(corner, size(area.size.width, height)))
            })
            .collect()
    }

    /// The box around all of its lines.
    pub fn bounds(&self) -> Bounds<Pixels> {
        let areas = self.lines.iter().map(|line| line.area);
        areas
            .reduce(|one, other| one.union(&other))
            .unwrap_or_default()
    }
}
