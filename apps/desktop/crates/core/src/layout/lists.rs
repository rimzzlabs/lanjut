//! Draws the paragraphs and the lists of a rich text. It mirrors
//! `resume-rich-text.tsx` and, for a letter, `letter-measure.ts`.

use super::rows::{Row, height_of, with_gap};
use super::{Painter, WIDTH};
use crate::paragraph::{Span, lines};
use crate::rich::{RichBlock, RichList};
use crate::rich_rows::{RichRow, Sign, printed_lists, rows_of};

/// The space between two items, and between the parts of an item.
pub(super) const GAP: f32 = 4.0;
/// The step of one level. The sign stands in it.
const INDENT: f32 = 20.0;
/// From this level on, a sub-point has no more indent.
const DEEPEST_INDENT: usize = 3;

impl Painter<'_> {
    /// One item, or one more paragraph of it, as the rows of its lines. `run`
    /// counts the runs of the whole text.
    fn list_row(&self, row: &RichRow, square: bool, run: &mut usize) -> Vec<Row> {
        let indent = INDENT * row.level.min(DEEPEST_INDENT) as f32;
        let mut style = self.body(self.prose.color);
        let text = match row.sign {
            _ if row.is_more => String::new(),
            Sign::Number(number) => format!("{number}."),
            Sign::Dot => {
                if square {
                    // A font whose "•" is a square, so the sign stays plain text.
                    style.family = crate::fonts::SQUARE_BULLET;
                }
                "•".into()
            }
        };
        let sign = Span {
            text,
            style,
            from: Vec::new(),
        };
        let mut sign = lines(&[sign], WIDTH, self.line_height).into_iter().next();
        let spans = self.run_spans(row.runs, run);
        let lines = lines(&spans, self.width - indent, self.line_height);
        let drawn = lines.into_iter().map(|line| {
            let mut out = Row {
                height: line.height,
                ..Row::default()
            };
            // The sign comes before its text, so a parser reads it first.
            if let Some(sign) = sign.take() {
                let x = indent - 6.0 - sign.width;
                out.scene
                    .place(sign.scene, x, line.baseline - sign.baseline);
            }
            out.scene.place(line.scene, indent, 0.0);
            out
        });
        drawn.collect()
    }

    /// The rows of a list. A page break never parts an item from the first
    /// sub-point under it.
    fn list_rows(&self, list: &RichList, square: bool, run: &mut usize) -> Vec<Row> {
        let rows = rows_of(list);
        let has_levels = rows.len() > list.items.len();
        let mut out: Vec<Row> = Vec::new();
        for group in rows.chunk_by(|before, row| !row.starts_group(before)) {
            let mut drawn: Vec<Row> = Vec::new();
            for row in group {
                let gap = if drawn.is_empty() { 0.0 } else { GAP };
                drawn.extend(with_gap(self.list_row(row, square, run), gap));
            }
            let height = height_of(&drawn);
            if let Some(first) = drawn.first_mut().filter(|_| has_levels) {
                first.keep = height;
            }
            let gap = if out.is_empty() { 0.0 } else { GAP };
            out.extend(with_gap(drawn, gap));
        }
        out
    }

    pub(super) fn rich(&self, blocks: &[RichBlock], square: bool) -> Vec<Row> {
        let mut rows: Vec<Row> = Vec::new();
        let mut run = 0;
        let mut push = |next: Vec<Row>| {
            let gap = if rows.is_empty() { 0.0 } else { GAP };
            rows.extend(with_gap(next, gap));
        };
        for block in blocks {
            match block {
                RichBlock::Paragraph(runs) => push(self.spans(&self.run_spans(runs, &mut run))),
                RichBlock::List(list) => {
                    for list in printed_lists(list) {
                        push(self.list_rows(&list, square, &mut run));
                    }
                }
            }
        }
        rows
    }

    /// The parts of a list in a letter that a page break goes around: an item
    /// with its own paragraphs, each sub-point, and a paragraph after them.
    fn list_units(&self, list: &RichList, run: &mut usize) -> Vec<Vec<Row>> {
        let rows = rows_of(list);
        let mut units: Vec<(usize, Vec<Row>)> = Vec::new();
        let mut before: Option<&RichRow> = None;
        for row in &rows {
            let drawn = self.list_row(row, false, run);
            let joins = row.is_more && before.is_some_and(|before| before.level == row.level);
            let gap = if units.is_empty() { 0.0 } else { GAP };
            let drawn = with_gap(drawn, gap);
            match units.last_mut().filter(|_| joins) {
                Some((_, unit)) => unit.extend(drawn),
                // A paragraph after a sub-list has no sub-point of its own.
                None => units.push((if row.is_more { 0 } else { row.level }, drawn)),
            }
            before = Some(row);
        }
        for index in (0..units.len().saturating_sub(1)).rev() {
            let (level, next) = (units[index].0, units[index + 1].0);
            if level == 0 || next <= level {
                continue;
            }
            let under = &units[index + 1].1;
            let first = under.first().map_or((0.0, 0.0), |row| (row.gap, row.keep));
            let under = height_of(under).max(first.0 + first.1);
            let unit = &mut units[index].1;
            let gap = unit.first().map_or(0.0, |row| row.gap);
            let keep = height_of(unit) - gap + under;
            if let Some(first) = unit.first_mut() {
                first.keep = keep;
            }
        }
        units.into_iter().map(|(_, unit)| unit).collect()
    }

    /// The parts of the body of a letter, with the space above each one.
    pub(super) fn prose_units(&self, body: &[RichBlock], between: f32) -> Vec<Vec<Row>> {
        let mut units: Vec<Vec<Row>> = Vec::new();
        let mut run = 0;
        let mut push = |mut next: Vec<Vec<Row>>| {
            let gap = if units.is_empty() { 0.0 } else { between };
            if let Some(first) = next.first_mut() {
                *first = with_gap(std::mem::take(first), gap);
            }
            units.append(&mut next);
        };
        for block in body {
            match block {
                RichBlock::Paragraph(runs) => {
                    push(vec![self.spans(&self.run_spans(runs, &mut run))]);
                }
                RichBlock::List(list) => {
                    for list in printed_lists(list) {
                        push(self.list_units(&list, &mut run));
                    }
                }
            }
        }
        units
    }
}
