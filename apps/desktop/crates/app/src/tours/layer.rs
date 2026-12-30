//! What a tour draws over the page: the shade with a hole for the part that the
//! step is about, and the card beside it.

use gpui::{
    Anchor, AnyElement, Bounds, Context, InteractiveElement as _, IntoElement, KeyDownEvent,
    ParentElement as _, PathBuilder, Pixels, Point, StatefulInteractiveElement as _, Styled as _,
    Window, anchored, canvas, div, point, prelude::FluentBuilder as _, px,
};
use gpui_component::{FocusTrapElement as _, h_flex, v_flex};

use super::marks::Marks;
use super::steps::Side;
use super::words;
use crate::theme;
use crate::ui::{self, Look};
use crate::word::Word::Key;
use crate::workspace::Workspace;

/// The room between the part and the edge of the hole.
const PADDING: f32 = 12.0;
const RADIUS: f32 = 16.0;
/// The room between the hole and the card.
const GAP: f32 = 12.0;
/// What the card keeps from the edge of the window.
const MARGIN: f32 = 16.0;
const WIDTH: f32 = 320.0;

/// The corner of the card that `position` names, for a hole.
fn place(hole: Bounds<Pixels>, side: Side) -> (Anchor, Point<Pixels>) {
    let gap = px(GAP);
    let middle = hole.center();
    match side {
        Side::Left => (Anchor::RightCenter, point(hole.left() - gap, middle.y)),
        Side::Right => (Anchor::LeftCenter, point(hole.right() + gap, middle.y)),
        Side::Top => (Anchor::BottomCenter, point(middle.x, hole.top() - gap)),
        Side::TopRight => (Anchor::BottomRight, point(hole.right(), hole.top() - gap)),
        Side::Bottom => (Anchor::TopCenter, point(middle.x, hole.bottom() + gap)),
        Side::BottomLeft => (Anchor::TopLeft, point(hole.left(), hole.bottom() + gap)),
        Side::BottomRight => (Anchor::TopRight, point(hole.right(), hole.bottom() + gap)),
    }
}

/// The window without the hole.
fn shade(hole: Option<Bounds<Pixels>>, color: gpui::Hsla) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |whole, (), window, _| {
            // Two outlines: what is inside both stays clear.
            let mut path = PathBuilder::fill();
            path.move_to(whole.origin);
            path.line_to(whole.top_right());
            path.line_to(whole.bottom_right());
            path.line_to(whole.bottom_left());
            path.close();
            if let Some(hole) = hole {
                let r = px(RADIUS)
                    .min(hole.size.width / 2.0)
                    .min(hole.size.height / 2.0);
                let (left, right) = (hole.left(), hole.right());
                let (top, bottom) = (hole.top(), hole.bottom());
                path.move_to(point(left + r, top));
                path.line_to(point(right - r, top));
                path.curve_to(point(right, top + r), point(right, top));
                path.line_to(point(right, bottom - r));
                path.curve_to(point(right - r, bottom), point(right, bottom));
                path.line_to(point(left + r, bottom));
                path.curve_to(point(left, bottom - r), point(left, bottom));
                path.line_to(point(left, top + r));
                path.curve_to(point(left + r, top), point(left, top));
                path.close();
            }
            if let Ok(path) = path.build() {
                window.paint_path(path, color);
            }
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

impl Workspace {
    pub(crate) fn tour_layer(&self, window: &Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let (tour, index, step) = self.tours.step()?;
        let size = window.viewport_size();
        let whole = Bounds::new(Point::default(), size);
        let hole = step.spot.and_then(|spot| Marks::place(spot, cx));
        let hole = hole.map(|place| place.dilate(px(PADDING)).intersect(&whole));
        let (anchor, position) = hole.map_or_else(
            || {
                let up = point(size.width / 2.0 - px(WIDTH / 2.0), size.height / 2.0);
                (Anchor::LeftCenter, up)
            },
            |hole| place(hole, step.side),
        );
        let color = if theme::extra(cx).dark {
            gpui::white().opacity(0.15)
        } else {
            gpui::black().opacity(0.2)
        };
        let last = index + 1 == tour.steps().len();
        let card = ui::popover(cx)
            .id("tour-card")
            .role(gpui::Role::Dialog)
            .aria_label(words::title(tour, step.id))
            .w(px(WIDTH))
            .p(px(16.0))
            .occlude()
            .child(
                v_flex()
                    .gap(px(6.0))
                    .child(ui::label(words::title(tour, step.id)))
                    .child(ui::muted(words::content(tour, step.id), 14.0, cx).whitespace_normal()),
            )
            .child(
                h_flex()
                    .pt(px(16.0))
                    .gap(px(6.0))
                    .child(ui::muted(
                        format!("{} / {}", index + 1, tour.steps().len()),
                        12.0,
                        cx,
                    ))
                    .child(div().flex_1())
                    .when(!last, |this| {
                        this.child(
                            ui::small(ui::plain(
                                "tour-skip",
                                Look::Ghost,
                                Key("tour.controls.skip"),
                                cx,
                            ))
                            .on_click(cx.listener(|this, _, window, cx| this.end_tour(window, cx))),
                        )
                    })
                    .when(index > 0, |this| {
                        this.child(
                            ui::small(ui::plain(
                                "tour-back",
                                Look::Outline,
                                Key("tour.controls.back"),
                                cx,
                            ))
                            .on_click(
                                cx.listener(|this, _, window, cx| {
                                    this.move_tour(false, window, cx)
                                }),
                            ),
                        )
                    })
                    .child(
                        ui::small(ui::plain(
                            "tour-next",
                            Look::Primary,
                            if last {
                                Key("tour.controls.done")
                            } else {
                                Key("tour.controls.next")
                            },
                            cx,
                        ))
                        .track_focus(&self.tours.primary)
                        .on_click(
                            cx.listener(|this, _, window, cx| this.move_tour(true, window, cx)),
                        ),
                    ),
            );
        let layer = div()
            .size_full()
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                cx.stop_propagation();
                match event.keystroke.key.as_str() {
                    "escape" => this.end_tour(window, cx),
                    "right" => this.move_tour(true, window, cx),
                    "left" => this.move_tour(false, window, cx),
                    _ => {}
                }
            }))
            .child(shade(hole, color))
            .child(
                anchored()
                    .anchor(anchor)
                    .position(position)
                    .snap_to_window_with_margin(px(MARGIN))
                    .child(card),
            )
            .focus_trap("tour", &self.tours.focus);
        Some(
            div()
                .absolute()
                .top_0()
                .left_0()
                .size_full()
                .occlude()
                .child(layer)
                .into_any_element(),
        )
    }
}
