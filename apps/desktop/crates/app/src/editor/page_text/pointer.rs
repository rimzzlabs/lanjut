//! What a press, a drag, and a click on the page do.

use gpui::{
    Context, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, Point, Window,
    point, px,
};
use lanjut_core::layout::PAGE_WIDTH;
use lanjut_core::page_text::{TextLine, nearest};

use super::{Arrival, Editor, Open, Press};
use crate::preview::Printed;

/// A press that moves more than this is no click.
const STILL: Pixels = px(4.0);

impl Editor {
    /// The text or the value under a point of the window.
    pub(super) fn under(&self, at: Point<Pixels>, cx: &gpui::App) -> Option<Printed> {
        let preview = self.preview.read(cx);
        let boxes = preview.boxes().borrow();
        let page = boxes.iter().position(|page| page.contains(&at))?;
        let scale = boxes[page].size.width / px(PAGE_WIDTH);
        let inside = at - boxes[page].origin;
        let (x, y) = (f32::from(inside.x) / scale, f32::from(inside.y) / scale);
        let on_page = preview
            .drawn()
            .texts
            .iter()
            .filter(|text| text.page == page);
        let mut hits = on_page.filter(|text| {
            let (left, right) = self.sides(text);
            let spot = &text.spot;
            self.is_offered(text)
                && (left..right).contains(&x)
                && (spot.y..spot.y + spot.height).contains(&y)
        });
        hits.next().cloned()
    }

    pub fn page_down(
        &mut self,
        event: &MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.page.on || event.button != MouseButton::Left {
            return;
        }
        cx.stop_propagation();
        window.prevent_default();
        self.page.press = None;
        let closes = self.page.form_shown.get();
        let hit = self.under(event.position, cx);
        // A press in the open text belongs to it, also beside its last word.
        let typed = hit.as_ref().filter(|text| text.spot.place.part.is_typed());
        if let Some(text) = typed {
            let is_open = |open: &Open| open.address == text.address;
            if !self.page.open.as_ref().is_some_and(is_open) {
                let arrival = Arrival::Point(event.position);
                if !self.open_text(text, arrival, true, window, cx) {
                    return;
                }
            }
            if let Some(open) = &self.page.open {
                let field = open.field.clone();
                field.update(cx, |field, cx| field.press(event, window, cx));
            }
            return;
        }
        self.end_text(false, window, cx);
        self.focus.focus(window, cx);
        if event.click_count == 1 && (hit.is_some() || !(event.modifiers.shift || closes)) {
            self.page.press = Some(Press {
                at: event.position,
                on: hit,
            });
        }
    }

    pub fn page_move(
        &mut self,
        event: &MouseMoveEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.page.on {
            return;
        }
        if event.pressed_button == Some(MouseButton::Left) {
            if let Some(open) = &self.page.open {
                let field = open.field.clone();
                field.update(cx, |field, cx| field.drag(event, window, cx));
            }
            return;
        }
        let hover = self.under(event.position, cx);
        let hover = hover.map(|text| (*text.spot.place).clone());
        let block = self.block_under(event.position, cx);
        if hover != self.page.hover || block != self.page.hover_block {
            self.page.hover = hover;
            self.page.hover_block = block;
            self.repaint(cx);
        }
    }

    /// The pointer is no longer over the desk.
    pub fn page_leave(&mut self, cx: &mut Context<Self>) {
        let had_text = self.page.hover.take().is_some();
        let had_block = self.page.hover_block.take().is_some();
        if had_text || had_block {
            self.repaint(cx);
        }
    }

    pub const fn page_is_hovered(&self) -> bool {
        self.page.hover_block.is_some()
    }

    /// The button came up somewhere else.
    pub fn page_out(&mut self, cx: &mut Context<Self>) {
        self.page.press = None;
        if let Some(open) = &self.page.open {
            open.field.clone().update(cx, |field, _| field.release());
        }
    }

    pub fn page_up(&mut self, event: &MouseUpEvent, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(open) = &self.page.open {
            open.field
                .clone()
                .update(cx, |field, cx| field.clicked(window, cx));
        }
        let Some(press) = self.page.press.take() else {
            return;
        };
        let moved = event.position - press.at;
        if moved.x.abs() > STILL || moved.y.abs() > STILL {
            return;
        }
        match press.on {
            Some(value) => self.open_value(&value, true, window, cx),
            None => self.open_nearest(event.position, window, cx),
        }
    }

    /// A click beside the texts puts the caret in the nearest one on that page.
    pub(super) fn open_nearest(
        &mut self,
        at: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let preview = self.preview.read(cx);
        let near = {
            let boxes = preview.boxes().borrow();
            let Some(page) = boxes.iter().position(|page| page.contains(&at)) else {
                return;
            };
            let (origin, scale) = (boxes[page].origin, boxes[page].size.width / px(PAGE_WIDTH));
            let texts = preview.drawn().texts.iter();
            let texts: Vec<_> = texts
                .filter(|text| text.page == page && text.spot.place.part.is_typed())
                .collect();
            let lines: Vec<_> = texts
                .iter()
                .map(|text| {
                    let spot = &text.spot;
                    TextLine {
                        left: spot.x,
                        right: spot.x + spot.width,
                        top: spot.y,
                        bottom: spot.y + spot.height,
                    }
                })
                .collect();
            let inside = at - origin;
            let inside = (f32::from(inside.x) / scale, f32::from(inside.y) / scale);
            nearest(inside, &lines).map(|index| {
                let line = lines[index];
                // Inside the line, so the caret goes to its closest letter.
                let x = inside.0.clamp(line.left, line.right);
                let y = f32::midpoint(line.top, line.bottom);
                (
                    texts[index].clone(),
                    origin + point(px(x * scale), px(y * scale)),
                )
            })
        };
        if let Some((text, at)) = near {
            self.open_text(&text, Arrival::Point(at), true, window, cx);
            if let Some(field) = self.page_field() {
                field.update(cx, |field, cx| field.take_placeholder(window, cx));
            }
        }
    }
}
