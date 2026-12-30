//! How the dates, the levels, and the contacts look under the pointer, and the
//! controls that add what an entry does not have.

use gpui::{
    AnyElement, App, Context, InteractiveElement as _, IntoElement, MouseButton,
    ParentElement as _, Pixels, Point, SharedString, StatefulInteractiveElement as _, Styled as _,
    Window, div, prelude::FluentBuilder as _, px, relative,
};
use gpui_component::{h_flex, tooltip::Tooltip};
use lanjut_core::layout::{PAGE_HEIGHT, PAGE_WIDTH};
use lanjut_core::spot::{Part, Place};

use super::view::{block_of, ring_ink, sides};
use super::{Editor, words};
use crate::preview::Printed;
use crate::ui;

impl Editor {
    /// The quiet fill of a value under the pointer, with its chevron.
    pub(super) fn fill(text: &Printed, scale: f32, cx: &App) -> AnyElement {
        let across = |value: f32| relative(value / PAGE_WIDTH);
        let down = |value: f32| relative(value / PAGE_HEIGHT);
        let (left, right) = sides(text);
        let spot = &text.spot;
        let ground = ring_ink().opacity(0.08);
        let is_start = spot.place.part == Part::Start;
        let size = spot.style.size * 1.1;
        let edge = if is_start {
            left - 1.0 - size
        } else {
            right + 1.0
        };
        let chevron = spot.place.part.is_menu().then(|| {
            div()
                .absolute()
                .left(across(edge))
                .top(down(spot.y - 1.0))
                .w(across(size))
                .h(down(spot.height + 2.0))
                .bg(crate::page::paper(cx))
                .child(
                    h_flex().size_full().justify_center().bg(ground).child(
                        crate::icons::icon("caret-down")
                            .size(px(spot.style.size * 0.75 * scale))
                            .text_color(ring_ink()),
                    ),
                )
        });
        div()
            .absolute()
            .inset_0()
            .child(
                div()
                    .absolute()
                    .left(across(left - 1.0))
                    .top(down(spot.y - 1.0))
                    .w(across(right - left + 2.0))
                    .h(down(spot.height + 2.0))
                    .rounded(px(2.0))
                    .bg(ground),
            )
            .children(chevron)
            .into_any_element()
    }

    /// The control that adds a date or a level that an entry does not have. It
    /// takes no room, and shows while the person is at the entry.
    pub(super) fn add(
        &self,
        text: &Printed,
        scale: f32,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let place = &*text.spot.place;
        let block = block_of(place);
        let has_focus = self.page.stops.get(&block);
        let has_focus = has_focus.is_some_and(|focus| focus.is_focused(window));
        let open = self.page.open.as_ref();
        let shows = self.page.hover_block.as_ref() == Some(&block)
            || has_focus
            || self.is_open_value(text)
            || open.is_some_and(|open| block_of(&open.place) == block);
        if !shows {
            return None;
        }
        let label = words::add(self.resume(), place, &text.address);
        let spot = &text.spot;
        let is_end = place.part == Part::End;
        let is_current = has_focus && !self.page.quiet && self.page.at.as_ref() == Some(place);
        let picked = text.clone();
        let muted = gpui::rgb(0x73_73_73);
        let size = spot.style.size * scale;
        let control = h_flex()
            .id(SharedString::from(format!(
                "add-{}-{:?}",
                place.entry, place.part
            )))
            .role(gpui::Role::Button)
            .aria_label(label.clone())
            .px(px(3.0))
            .gap(px(2.0))
            .rounded(px(2.0))
            .cursor_pointer()
            .bg(crate::page::paper(cx).blend(ring_ink().opacity(0.08)))
            .text_size(px(size * 0.95))
            .line_height(px(size * 1.3))
            .text_color(muted)
            .whitespace_nowrap()
            .when(is_current, |this| {
                this.shadow(vec![ui::ring(ring_ink()), ui::shadow(0.0, 0.0, 2.0, 1.0)])
            })
            .child(crate::icons::icon("plus").size(px(size)).text_color(muted))
            .when(!is_end, |this| this.child(label.clone()))
            .when(is_end, |this| {
                this.tooltip(move |window, cx| Tooltip::new(label.clone()).build(window, cx))
            })
            .on_mouse_down(MouseButton::Left, |_, window, cx| {
                window.prevent_default();
                cx.stop_propagation();
            })
            .on_click(cx.listener(move |this, _, window, cx| {
                this.open_value(&picked, true, window, cx);
            }));
        let row = div()
            .absolute()
            .top(relative(spot.y / PAGE_HEIGHT))
            .h(relative(spot.height / PAGE_HEIGHT))
            .flex()
            .items_center()
            .child(control);
        let row = if place.part == Part::Level {
            row.left(relative(spot.x / PAGE_WIDTH)).ml(px(8.0 * scale))
        } else if is_end {
            row.left(relative(spot.x / PAGE_WIDTH))
        } else {
            row.right(relative(1.0 - spot.x / PAGE_WIDTH))
        };
        Some(row.into_any_element())
    }

    /// What shows over the values of one page.
    pub(super) fn values(
        &self,
        texts: &[Printed],
        (index, scale): (usize, f32),
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let values = texts
            .iter()
            .filter(|text| text.page == index && self.is_offered(text))
            .filter(|text| !text.spot.place.part.is_typed());
        values
            .filter_map(|text| {
                if text.spot.stops.is_empty() {
                    return self.add(text, scale, window, cx);
                }
                let place = &*text.spot.place;
                let focus = self.page.stops.get(&block_of(place));
                let is_current = !self.page.quiet
                    && self.page.at.as_ref() == Some(place)
                    && focus.is_some_and(|focus| focus.is_focused(window));
                let shows = is_current
                    || self.page.hover.as_ref() == Some(place)
                    || self.is_open_value(text);
                shows.then(|| Self::fill(text, scale, cx))
            })
            .collect()
    }

    /// The block whose lines are at the height of the pointer.
    pub(super) fn block_under(&self, at: Point<Pixels>, cx: &App) -> Option<Place> {
        let preview = self.preview.read(cx);
        let boxes = preview.boxes().borrow();
        let page = boxes.iter().position(|page| page.contains(&at))?;
        let scale = boxes[page].size.width / px(PAGE_WIDTH);
        let y = f32::from((at - boxes[page].origin).y) / scale;
        let mut blocks: Vec<(Place, f32, f32)> = Vec::new();
        for text in preview
            .drawn()
            .texts
            .iter()
            .filter(|text| text.page == page)
        {
            let block = block_of(&text.spot.place);
            let (top, bottom) = (text.spot.y, text.spot.y + text.spot.height);
            match blocks.iter_mut().find(|(other, ..)| *other == block) {
                Some(known) => (known.1, known.2) = (known.1.min(top), known.2.max(bottom)),
                None => blocks.push((block, top, bottom)),
            }
        }
        let mut under = blocks.into_iter();
        let under = under.find(|(_, top, bottom)| (*top..*bottom).contains(&y));
        under.map(|(block, ..)| block)
    }
}
