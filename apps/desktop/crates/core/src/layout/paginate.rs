//! Puts the rows on pages.

use super::rows::{Row, height_of};
use super::{HEIGHT, MARGIN};
use crate::scene::{Piece, Scene};

/// Fills the pages. A group moves to the next page when it does not fit, and
/// only a group taller than a whole page splits, between two of its rows.
#[derive(Default)]
pub(super) struct Pages {
    pub done: Vec<Scene>,
    current: Scene,
    used: f32,
    /// One page that never ends, for a small picture of the first page.
    pub endless: bool,
}

impl Pages {
    pub fn endless() -> Self {
        Self {
            endless: true,
            ..Self::default()
        }
    }

    pub fn next(&mut self) {
        self.done.push(std::mem::take(&mut self.current));
        self.used = 0.0;
    }

    /// Whether the rows went past the foot of the sheet.
    pub fn is_past_the_sheet(&self) -> bool {
        self.used > HEIGHT + MARGIN
    }

    fn put(&mut self, row: Row) {
        let gap = if self.used == 0.0 { 0.0 } else { row.gap };
        self.used += gap;
        let (first, top) = (self.current.marks.len(), MARGIN + self.used);
        self.current.place(row.scene, MARGIN, top);
        self.used += row.height;
        let Some(id) = row.block else {
            return;
        };
        let (last, bottom) = (self.current.marks.len(), MARGIN + self.used);
        match self
            .current
            .pieces
            .last_mut()
            .filter(|piece| piece.id == id)
        {
            Some(piece) => (piece.marks.end, piece.bottom) = (last, bottom),
            None => self.current.pieces.push(Piece {
                id,
                marks: first..last,
                top,
                bottom,
            }),
        }
    }

    /// Adds a part of a letter. One that no page can hold starts where it is,
    /// and goes on over the pages between two of its rows.
    pub fn flow(&mut self, group: Vec<Row>) {
        // A rounded height can stand a fraction of a pixel over the page's end.
        const SLACK: f32 = 0.5;
        let gap = group.first().map_or(0.0, |row| row.gap);
        let height = height_of(&group) - gap;
        let kept = group.first().map_or(height, |row| height.max(row.keep));
        let needed = if kept > HEIGHT { height } else { kept };
        if height <= HEIGHT + SLACK && self.used > 0.0 && self.used + gap + needed > HEIGHT + SLACK
        {
            self.next();
        }
        for row in group {
            if self.used > 0.0 && self.used + row.gap + row.height > HEIGHT + SLACK {
                self.next();
            }
            self.put(row);
        }
    }

    pub fn add(&mut self, group: Vec<Row>) {
        const TOLERANCE: f32 = 0.01;
        if self.endless {
            group.into_iter().for_each(|row| self.put(row));
            return;
        }
        let height = height_of(&group);
        let first_gap = group.first().map_or(0.0, |row| row.gap);
        if self.used > 0.0 && self.used + height > HEIGHT + TOLERANCE {
            self.next();
        }
        let splits = height - first_gap > HEIGHT + TOLERANCE;
        for row in group {
            let keep = if row.keep > HEIGHT { 0.0 } else { row.keep };
            let needed = row.gap + row.height.max(keep);
            if splits && self.used > 0.0 && self.used + needed > HEIGHT {
                self.next();
            }
            self.put(row);
        }
    }
}
