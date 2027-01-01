//! Where the cards of the library are: the columns, the rows, and the room that
//! each text has.

use std::sync::Arc;

use gpui::{App, Window, point, px};
use lanjut_core::layout::{PAGE_HEIGHT, PAGE_WIDTH};
use lanjut_core::model::Resume;

use super::card_facts::{Grid, Row};
use super::padding;
use crate::library::LibraryView;
use crate::shell::BAR;
use crate::titlebar::STRIP;

pub const GAP: f32 = 24.0;
/// The button with the menu of a card.
pub const MENU: f32 = 32.0;
/// What it takes from the width of the text beside it: it reaches 6 px out of
/// the card, after a gap of 4 px.
pub const BESIDE_TEXT: f32 = 4.0 + MENU - 6.0;
/// What a row of the list holds beside its text: the padding, the page, the
/// readiness, the menu, and the gaps. The row is 16 px wider than the page.
pub const BESIDE_ROW: f32 = 8.0 + 12.0 + 44.0 + 128.0 + MENU + 3.0 * 16.0 - 16.0;
/// The height of a row of the list with the gap under it.
const LIST_ROW: f32 = 82.2;

/// As in the web app: the columns follow the width that the list has.
fn columns(width: f32) -> u16 {
    match width {
        ..672.0 => 2,
        ..896.0 => 3,
        ..1408.0 => 4,
        _ => 5,
    }
}

impl LibraryView {
    /// How many cards a row of the grid has, and how wide each one is.
    pub(crate) fn card_width(&self) -> (usize, f32) {
        let width = 2.0f32.mul_add(-padding(self.room), self.room);
        let count = usize::from(columns(width));
        let card = (width - GAP * (count - 1) as f32) / count as f32;
        (count, card)
    }

    /// How many cards a row of the grid has, and where each row is.
    pub(crate) fn rows_of_grid(&self, found: &[Arc<Resume>], window: &Window) -> (usize, Vec<Row>) {
        let (count, card) = self.card_width();
        let view = f32::from(crate::visible::room(window).height);
        let top = -f32::from(self.scroll.offset().y);
        let grid = Grid {
            count,
            page: card * PAGE_HEIGHT / PAGE_WIDTH + 16.0,
            column: card - BESIDE_TEXT,
            from: top - view,
            to: top + view * 2.0,
        };
        let latest = self.resumes().first().map(|resume| resume.id.clone());
        let mut facts = self.facts.borrow_mut();
        let rows = facts.rows(found, latest.as_deref(), &grid, window, |resume| {
            self.facts_of(resume)
        });
        (count, rows)
    }

    /// Where the first card is on the page.
    pub(crate) fn start_of_cards(&self) -> f32 {
        padding(self.room) + 36.0 + GAP
    }

    /// Scrolls the page of a résumé into view. False means that the résumé is
    /// not in the list that shows.
    pub(crate) fn reveal(&self, id: &str, window: &Window, cx: &App) -> bool {
        let found = self.found(&self.resumes(), cx);
        let Some(at) = found.iter().position(|resume| resume.id == id) else {
            return false;
        };
        let (top, height) = if self.list {
            (at as f32 * LIST_ROW, LIST_ROW - 4.0)
        } else {
            let (count, rows) = self.rows_of_grid(&found, window);
            let row = rows[at / count];
            (row.top, row.height)
        };
        let start = self.start_of_cards() + top;
        let end = start + height;
        let room = f32::from(crate::visible::room(window).height) - STRIP - BAR;
        let offset = self.scroll.offset();
        let top = -f32::from(offset.y);
        let next = if start - GAP < top {
            start - GAP
        } else if end + GAP > top + room {
            end + GAP - room
        } else {
            return true;
        };
        self.scroll.set_offset(point(offset.x, px(-next.max(0.0))));
        true
    }
}
