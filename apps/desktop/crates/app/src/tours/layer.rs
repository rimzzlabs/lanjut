//! What a tour draws over the page: the shade with a hole for the part that the
//! step is about, and the card beside it.

use gpui::{
    AnyElement, Bounds, Context, FontWeight, InteractiveElement as _, IntoElement, KeyDownEvent,
    ParentElement as _, PathBuilder, Pixels, StatefulInteractiveElement as _, Styled as _, Window,
    canvas, div, point, prelude::FluentBuilder as _, px,
};
use gpui_component::{ActiveTheme as _, FocusTrapElement as _, h_flex, v_flex};

use super::light::{Goal, Look as LightLook, WIDTH};
use super::marks::Marks;
use super::words;
use crate::bar;
use crate::moving::{self, ask_frame};
use crate::theme;
use crate::ui::{self, Look};
use crate::word::Word::Key;
use crate::workspace::Workspace;

/// The room between the part and the edge of the hole.
const PADDING: f32 = 12.0;
/// The arrow: how far it comes out of the card, and half of its foot.
const ARROW: (f32, f32) = (11.0, 12.0);
/// `rounded-2xl` of the web, with the border on the inside.
const CORNERS: f32 = 28.8;
const BORDER: f32 = 1.0;
/// The window without the hole.
fn shade(hole: Bounds<Pixels>, radius: f32, color: gpui::Hsla) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |whole, (), window, _| {
            let hole = hole + whole.origin;
            // Two outlines: what is inside both stays clear.
            let mut path = PathBuilder::fill();
            path.move_to(whole.origin);
            path.line_to(whole.top_right());
            path.line_to(whole.bottom_right());
            path.line_to(whole.bottom_left());
            path.close();
            if hole.size.width > px(1.0) && hole.size.height > px(1.0) {
                let r = px(radius)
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

/// The arrow of the card.
fn arrow(look: &LightLook, color: gpui::Hsla) -> impl IntoElement + use<> {
    let (from, (x, y)) = (look.card + look.arrow, look.arrow_to);
    canvas(
        |_, _, _| (),
        move |page, (), window, _| {
            let from = page.origin + from;
            let at = |ahead: f32, aside: f32| {
                let off = point(
                    px(x.mul_add(ahead, -y * aside)),
                    px(y.mul_add(ahead, x * aside)),
                );
                from + off
            };
            let mut path = PathBuilder::fill();
            path.move_to(at(-1.0, -ARROW.1));
            path.line_to(at(ARROW.0, 0.0));
            path.line_to(at(-1.0, ARROW.1));
            path.close();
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
    /// The buttons of a step. They stay together at the right.
    fn tour_buttons(&self, index: usize, last: bool, cx: &mut Context<Self>) -> gpui::Div {
        h_flex()
            .flex_none()
            .ml_auto()
            .gap(px(6.0))
            .relative()
            .children(bar::note(&"tour-buttons".into(), (0.0, 0.0), cx))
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
                    .on_click(cx.listener(|this, _, window, cx| this.move_tour(false, window, cx))),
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
                .on_click(cx.listener(|this, _, window, cx| this.move_tour(true, window, cx))),
            )
    }

    pub(crate) fn tour_layer(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let page = crate::visible::area(window);
        let goal = self.tours.step().map(|(tour, index, step)| {
            let hole = step.spot.and_then(|spot| Marks::place(spot, cx));
            // The mark counts from the window, and the card from the page.
            let hole = hole.map(|place| (place - page.origin).dilate(px(PADDING)));
            Goal {
                tour,
                index,
                step,
                hole,
            }
        });
        let shows = goal.is_some();
        if !shows && self.tours.light.is_out() {
            return None;
        }
        let (now, still) = (cx.background_executor().now(), cx.reduce_motion());
        let look = self.tours.light.step(goal, page.size, still, now);
        if look.moves {
            ask_frame(window);
        }
        let (tour, index, step) = self.tours.light.last?;
        let words = moving::entrance("tour-step", &index, false, window, cx).opacity();
        let color = if theme::extra(cx).dark {
            gpui::white().opacity(0.15)
        } else {
            gpui::black().opacity(0.2)
        };
        let color = color.opacity(look.shade);
        let last = index + 1 == tour.steps().len();
        let measured = self.tours.light.measured.clone();
        let content = div()
            .relative()
            .w(px(WIDTH - 2.0 * BORDER))
            .p(px(16.0))
            .child(
                canvas(
                    move |bounds, window, cx| {
                        let height = f32::from(bounds.size.height) + 2.0 * BORDER;
                        if measured.replace(Some(height)) != Some(height) {
                            window.defer(cx, |window, _| window.refresh());
                        }
                    },
                    |_, (), _, _| {},
                )
                .absolute()
                .top_0()
                .left_0()
                .size_full(),
            )
            .child(
                v_flex()
                    .opacity(words)
                    .gap(px(6.0))
                    .child(
                        ui::label(words::title(tour, step.id))
                            .line_height(px(20.0))
                            .min_h(px(20.0))
                            .font_weight(FontWeight::SEMIBOLD),
                    )
                    .child(ui::muted(words::content(tour, step.id), 14.0, cx).whitespace_normal()),
            )
            .child(
                // Buttons that leave the counter no room go to a row of their own.
                h_flex()
                    .pt(px(16.0))
                    .flex_wrap()
                    .gap(px(8.0))
                    .child(
                        ui::muted(format!("{} / {}", index + 1, tour.steps().len()), 12.0, cx)
                            .opacity(words)
                            .flex_none()
                            .whitespace_nowrap()
                            .relative()
                            .children(bar::note(&"tour-counter".into(), (0.0, 0.0), cx)),
                    )
                    .child(self.tour_buttons(index, last, cx)),
            );
        // Its height follows the words, which lie in it as they are.
        let card = div()
            .bg(theme::card(cx))
            .border_1()
            .border_color(cx.theme().border)
            .rounded(px(CORNERS))
            .overflow_hidden()
            .shadow(vec![
                ui::shadow(10.0, 15.0, -3.0, 0.1),
                ui::shadow(4.0, 6.0, -4.0, 0.1),
            ])
            .id("tour-card")
            .role(gpui::Role::Dialog)
            .aria_label(words::title(tour, step.id))
            .absolute()
            .left(look.card.x)
            .top(look.card.y)
            .w(px(WIDTH))
            .when_some(look.height, |this, height| this.h(px(height)))
            .when(shows, |this| this.occlude())
            .child(content.flex_none());
        let card = div()
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .opacity(look.card_shown * if still { words } else { 1.0 })
            .child(card)
            // Over the border, so the two are one shape.
            .when(look.arrow_shown > 0.0, |this| {
                let color = theme::card(cx).opacity(look.arrow_shown);
                this.child(arrow(&look, color))
            });
        let whole = div().absolute().top_0().left_0().size_full();
        let shade = shade(look.hole, look.radius, color);
        if !shows {
            // The page answers at once, while the tour goes.
            return Some(whole.child(shade).child(card).into_any_element());
        }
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
            .child(shade)
            .child(card)
            .focus_trap("tour", &self.tours.focus);
        Some(whole.occlude().child(layer).into_any_element())
    }
}
