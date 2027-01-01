//! Rows: the parts that a page is stacked from.

use std::sync::Arc;

use crate::paragraph::{Line, Span, TextAlign, align_x, lines};
use crate::scene::Scene;

/// A part of a block that never splits over two pages.
#[derive(Default)]
pub(super) struct Row {
    pub gap: f32,
    pub height: f32,
    /// The height from here that stays on one page, when a page can hold it: an
    /// item with its first sub-point. 0 for a row that stands for itself.
    pub keep: f32,
    pub scene: Scene,
    /// The block that it belongs to, on a page of the screen.
    pub block: Option<Arc<str>>,
}

pub(super) fn plain_line(line: Line) -> Row {
    Row {
        height: line.height,
        scene: line.scene,
        ..Row::default()
    }
}

/// Lines of a paragraph as rows, aligned in a box.
pub(super) fn aligned(lines: Vec<Line>, align: TextAlign, width: f32) -> Vec<Row> {
    lines
        .into_iter()
        .map(|line| {
            let x = align_x(align, line.width, width);
            let mut row = Row {
                height: line.height,
                ..Row::default()
            };
            row.scene.place(line.scene, x, 0.0);
            row
        })
        .collect()
}

pub(super) fn height_of(rows: &[Row]) -> f32 {
    rows.iter().map(|row| row.gap + row.height).sum()
}

/// Stacks rows into one that cannot split.
pub(super) fn stack(rows: Vec<Row>) -> Row {
    let mut out = Row::default();
    for row in rows {
        out.height += row.gap;
        out.scene.place(row.scene, 0.0, out.height);
        out.height += row.height;
    }
    out
}

pub(super) fn with_gap(mut rows: Vec<Row>, gap: f32) -> Vec<Row> {
    if let Some(first) = rows.first_mut() {
        first.gap += gap;
    }
    rows
}

pub(super) fn widest(lines: &[Line]) -> f32 {
    lines.iter().map(|line| line.width).fold(0.0, f32::max)
}

/// Text on the left and text on the right, on one baseline.
pub(super) fn two_sides(left: &[Span], right: &[Span], width: f32, line_height: f32) -> Vec<Row> {
    let right = lines(right, width / 2.0, line_height);
    let room = if right.is_empty() {
        width
    } else {
        width - widest(&right) - 16.0
    };
    let left = lines(left, room, line_height);
    let baseline = |lines: &[Line]| lines.first().map_or(0.0, |line| line.baseline);
    let top = baseline(&left).max(baseline(&right));
    let (left_y, right_y) = (top - baseline(&left), top - baseline(&right));
    let mut row = Row::default();
    for (lines, start, is_right) in [(left, left_y, false), (right, right_y, true)] {
        let mut y = start;
        for line in lines {
            let x = if is_right { width - line.width } else { 0.0 };
            row.scene.place(line.scene, x, y);
            y += line.height;
        }
        row.height = row.height.max(y);
    }
    if row.height > 0.0 {
        vec![row]
    } else {
        Vec::new()
    }
}
