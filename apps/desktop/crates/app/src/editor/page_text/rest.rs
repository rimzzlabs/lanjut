//! The block of the page that has the focus while none of its texts is open:
//! which of its texts is the current one, its ring, and its place in the view.

use gpui::{Bounds, Context, Pixels, Window, point, px};
use lanjut_core::layout::PAGE_WIDTH;
use lanjut_core::page_text::Address;
use lanjut_core::spot::Place;

use super::{Editor, ROOM_ABOVE, ROOM_BELOW, view};
use crate::preview::Printed;

impl Editor {
    /// Follows the focus. A block that loses it forgets its current text, and
    /// that a mouse or Tab from an open text came to it. This asks where the
    /// focus is, because a key can come before any event of the window. The
    /// open text and an open list or form belong to their block.
    pub(super) fn settle_rest(&mut self, window: &Window) {
        if self.page.open.is_some() || self.page.value.is_some() {
            return;
        }
        let mut stops = self.page.stops.iter();
        let now = stops
            .find(|(_, focus)| focus.is_focused(window))
            .map(|(block, _)| block.clone());
        if now != self.page.resting {
            self.page.reveal = now.is_some();
            self.page.resting = now;
            self.page.at = None;
            self.page.quiet = false;
            self.page.tabbed = false;
        }
    }

    /// The texts of one block, each one once, on all its pages.
    pub(super) fn texts_of(&self, block: &Place, texts: &[Printed]) -> Vec<Printed> {
        let mut all: Vec<Printed> = Vec::new();
        for text in texts {
            // Each stop asks for this, so only the texts of its own block are
            // compared and copied.
            if view::block_of(&text.spot.place) == *block
                && !all.iter().any(|other| other.address == text.address)
                && self.is_offered(text)
            {
                all.push(text.clone());
            }
        }
        all
    }

    /// The text that has the focus of its block.
    fn resting(&self, texts: &[Printed]) -> Option<Printed> {
        if self.page.open.is_some() {
            return None;
        }
        let block = self.page.resting.as_ref()?;
        let texts = self.texts_of(block, texts);
        texts.get(self.rest_in(block, &texts)?).cloned()
    }

    /// The text that shows the ring of the keyboard.
    pub(super) fn ring_in(&self, texts: &[Printed], window: &Window) -> Option<Address> {
        let block = self.page.resting.as_ref()?;
        let has_focus = self.page.stops.get(block)?.is_focused(window);
        let text = self.resting(texts)?;
        (has_focus && !self.page.quiet).then_some(text.address)
    }

    /// The same for the pages that show now.
    pub fn page_ring(&self, window: &Window, cx: &gpui::App) -> Option<Address> {
        self.ring_in(&self.preview.read(cx).drawn().texts, window)
    }

    /// Scrolls the current text of the block that just got the focus into
    /// view, once its page has its place.
    pub(super) fn reveal_rest(&mut self, page: usize, window: &mut Window, cx: &mut Context<Self>) {
        if !self.page.reveal {
            return;
        }
        let preview = self.preview.read(cx);
        let drawn = preview.drawn().texts.clone();
        let Some(rest) = self.resting(&drawn) else {
            // Its page can still be on the way.
            self.page.reveal = !preview.is_drawn();
            return;
        };
        if rest.page != page {
            return;
        }
        let Some(paper) = preview.boxes().borrow().get(page).copied() else {
            return;
        };
        let scroll = preview.scroll().clone();
        self.page.reveal = false;
        let lines = drawn.iter();
        let lines = lines.filter(|line| line.page == page && line.address == rest.address);
        let (top, bottom) = lines.fold((f32::MAX, 0.0f32), |(top, bottom), line| {
            let spot = &line.spot;
            (top.min(spot.y), bottom.max(spot.y + spot.height))
        });
        let scale = paper.size.width / px(PAGE_WIDTH);
        let place = (
            paper.top() + px(top * scale),
            paper.top() + px(bottom * scale),
        );
        let by = way_into(scroll.bounds(), place);
        if by != px(0.0) {
            let offset = scroll.offset();
            scroll.set_offset(point(offset.x, (offset.y + by).min(px(0.0))));
            window.defer(cx, |window, _| window.refresh());
            window.refresh();
        }
    }
}

/// How far the pages move so that a text shows. A text higher than the view
/// shows its start.
fn way_into(view: Bounds<Pixels>, (top, bottom): (Pixels, Pixels)) -> Pixels {
    let above = view.top() + ROOM_ABOVE - top;
    let below = view.bottom() - ROOM_BELOW - bottom;
    if above > px(0.0) {
        above
    } else {
        below.clamp(above, px(0.0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::size;

    #[test]
    fn a_text_comes_into_view_with_the_shortest_way() {
        let view = Bounds::new(point(px(0.0), px(100.0)), size(px(500.0), px(600.0)));
        let way = |top: f32, bottom: f32| f32::from(way_into(view, (px(top), px(bottom))));
        assert_eq!(way(200.0, 220.0), 0.0);
        assert_eq!(way(50.0, 70.0), 74.0);
        assert_eq!(way(690.0, 710.0), -106.0);
        // Higher than the view: its first line stays the one on top.
        assert_eq!(way(300.0, 1200.0), -176.0);
    }
}
