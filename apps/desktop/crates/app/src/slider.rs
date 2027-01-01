//! A slider with the look of the web app: a 6px track and a 16px thumb.

use std::cell::Cell;
use std::rc::Rc;

use gpui::{
    App, Bounds, Context, Div, DragMoveEvent, Empty, FocusHandle, InteractiveElement as _,
    IntoElement, MouseButton, ParentElement as _, Pixels, Render, SharedString, Stateful,
    StatefulInteractiveElement as _, Styled as _, Window, canvas, div, prelude::FluentBuilder as _,
    px, relative,
};
use gpui_component::ActiveTheme as _;

use crate::word::Word;
use crate::{motion, ui};

/// What moves while a thumb is dragged. Nothing shows at the pointer.
struct Thumb(SharedString);

impl Render for Thumb {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        Empty
    }
}

/// The width of the thumb. It stays inside the ends of the track.
const THUMB: f32 = 16.0;
const WIDTH: f32 = 136.0;
/// What Page Up, Page Down, and Shift with an arrow add, as in the web app.
const BIG_STEP: f64 = 10.0;

/// Trims the noise of a stepped value.
fn shown(value: f64) -> String {
    ((value * 100.0).round() / 100.0).to_string()
}

/// Where the slider is, and how far from the middle of its thumb the pointer
/// holds it.
#[derive(Default)]
struct Hold {
    bounds: Cell<Bounds<Pixels>>,
    grab: Cell<f32>,
}

pub type Change = Rc<dyn Fn(f64, &mut Window, &mut App)>;

#[derive(Clone, Copy)]
pub struct Scale {
    pub low: f64,
    pub high: f64,
    pub step: f64,
}

impl Scale {
    fn at(self, share: f64) -> f64 {
        let raw = self.low + share.clamp(0.0, 1.0) * (self.high - self.low);
        self.snap(raw)
    }

    fn snap(self, value: f64) -> f64 {
        let steps = ((value - self.low) / self.step).round();
        // Steps of 0.05 leave noise far behind the point.
        let value = ((self.low + steps * self.step) * 1000.0).round() / 1000.0;
        value.clamp(self.low, self.high)
    }

    /// Where the middle of the thumb is on a slider of this width.
    fn thumb(self, value: f64, width: f32) -> f32 {
        THUMB / 2.0 + self.share(value) * (width - THUMB)
    }

    /// The value with the middle of the thumb at `x`.
    fn under(self, x: f32, width: f32) -> f64 {
        self.at(f64::from((x - THUMB / 2.0) / (width - THUMB).max(1.0)))
    }

    /// How far from its middle a press at `x` takes the thumb, or nothing for
    /// a press on the track.
    fn grab(self, value: f64, x: f32, width: f32) -> Option<f32> {
        let from = x - self.thumb(value, width);
        (from.abs() <= THUMB / 2.0 + 0.01).then_some(from)
    }

    fn share(self, value: f64) -> f32 {
        ((value - self.low) / (self.high - self.low)).clamp(0.0, 1.0) as f32
    }
}

pub fn slider(
    id: &'static str,
    label: Word,
    value: f64,
    scale: Scale,
    change: Option<Change>,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let focus: FocusHandle = window
        .use_keyed_state(SharedString::from(format!("{id}-focus")), cx, |_, cx| {
            cx.focus_handle().tab_stop(true)
        })
        .read(cx)
        .clone();
    let place = window
        .use_keyed_state(SharedString::from(format!("{id}-place")), cx, |_, _| {
            Rc::new(Hold::default())
        })
        .read(cx)
        .clone();
    let measured = place.clone();
    let key = |part: &str| SharedString::from(format!("{id}-{part}"));
    let hovered = window.use_keyed_state(key("over"), cx, |_, _| false);
    let is_focused = focus.is_focused(window);
    let ringed = change.is_some() && *hovered.read(cx) || is_focused;
    let ring = motion::fade(key("ring"), ringed, motion::TOUCH, window, cx);
    let number = motion::fade(key("number"), is_focused, motion::TOUCH, window, cx);
    let share = scale.share(value);
    let blue = cx.theme().primary;
    let is_off = change.is_none();
    let strength = if is_off { 0.5 } else { 1.0 };
    div()
        .id(id)
        .aria_label(label)
        .relative()
        .w(px(WIDTH))
        .h(px(16.0))
        .flex_none()
        .when_some(change, |this, change| {
            hold(
                this.track_focus(&focus),
                id,
                (value, scale),
                change,
                (place, focus.clone()),
            )
        })
        .child(
            canvas(
                move |bounds, _, _| measured.bounds.set(bounds),
                |_, (), _, _| {},
            )
            .absolute()
            .size_full(),
        )
        .child(
            div()
                .absolute()
                .top(px(5.0))
                .w_full()
                .h(px(6.0))
                .rounded_full()
                .bg(cx.theme().muted)
                .opacity(strength)
                .child(
                    div()
                        .h_full()
                        .w(px(scale.thumb(value, WIDTH)))
                        .rounded_full()
                        .bg(blue),
                ),
        )
        .child(
            // The thumb stays inside the ends of the track.
            div()
                .absolute()
                .left_0()
                .right_0()
                .mr(px(THUMB))
                .h_full()
                .child(
                    div()
                        .id("thumb")
                        .absolute()
                        .left(relative(share))
                        .size(px(THUMB))
                        .when(ring > 0.0, |this| this.child(halo(ring, cx)))
                        // The track must not show through a half clear thumb.
                        .when(is_off, |this| {
                            let ground = cx.theme().background;
                            this.child(div().absolute().inset_0().rounded_full().bg(ground))
                        })
                        .child(
                            div()
                                .size_full()
                                .rounded_full()
                                .border_1()
                                .border_color(blue)
                                .bg(gpui::white())
                                .opacity(strength)
                                .shadow(ui::shadow_xs()),
                        )
                        .when(number > 0.0, |this| {
                            this.child(bubble(value, cx).opacity(number))
                        })
                        .on_hover(move |on, _, cx| {
                            hovered.update(cx, |hovered, cx| {
                                *hovered = *on;
                                cx.notify();
                            });
                        }),
                ),
        )
}

/// What the pointer and the keys do to a slider that the person can use.
fn hold(
    track: Stateful<Div>,
    id: &'static str,
    (value, scale): (f64, Scale),
    change: Change,
    (place, focus): (Rc<Hold>, FocusHandle),
) -> Stateful<Div> {
    let move_to = {
        let change = change.clone();
        move |x: f32, width: Pixels, window: &mut Window, cx: &mut App| {
            let next = scale.under(x, width.into());
            if (next - value).abs() > f64::EPSILON {
                change(next, window, cx);
            }
        }
    };
    let (pressed, dragged) = (move_to.clone(), move_to);
    let (held, handle) = (place.clone(), focus);
    track
        .on_mouse_down(MouseButton::Left, move |event, window, cx| {
            handle.focus(window, cx);
            let bounds = place.bounds.get();
            let x = f32::from(event.position.x - bounds.left());
            let grab = scale.grab(value, x, bounds.size.width.into());
            place.grab.set(grab.unwrap_or(0.0));
            if grab.is_none() {
                pressed(x, bounds.size.width, window, cx);
            }
        })
        .on_drag(Thumb(id.into()), |thumb, _, _, cx| {
            gpui::AppContext::new(cx, |_| Thumb(thumb.0.clone()))
        })
        .on_drag_move(move |event: &DragMoveEvent<Thumb>, window, cx| {
            if event.drag(cx).0 == id {
                if event.event.pressed_button != Some(MouseButton::Left) {
                    // The release went to another window.
                    cx.stop_active_drag(window);
                    return;
                }
                let x = f32::from(event.event.position.x - event.bounds.left());
                dragged(x - held.grab.get(), event.bounds.size.width, window, cx);
            }
        })
        .on_key_down(move |event, window, cx| {
            let step = if event.keystroke.modifiers.shift {
                BIG_STEP
            } else {
                scale.step
            };
            let next = match event.keystroke.key.as_str() {
                "left" | "down" => value - step,
                "right" | "up" => value + step,
                "pageup" => value + BIG_STEP,
                "pagedown" => value - BIG_STEP,
                "home" => scale.low,
                "end" => scale.high,
                _ => return,
            };
            cx.stop_propagation();
            change(scale.snap(next), window, cx);
        })
}

/// The ring around the thumb, which grows out of it. A shadow would keep the
/// corners of the thumb and so become a square.
fn halo(share: f32, cx: &App) -> Div {
    let room = 4.0 * share;
    div()
        .absolute()
        .left(px(-room))
        .top(px(-room))
        .size(px(THUMB + 2.0 * room))
        .rounded_full()
        .bg(cx.theme().ring.opacity(0.5 * share))
}

/// The value over the thumb while the slider has the focus.
fn bubble(value: f64, cx: &App) -> Div {
    div()
        .absolute()
        .left(px(-24.0))
        .bottom(px(THUMB + 4.0))
        .w(px(THUMB + 46.0))
        .flex()
        .justify_center()
        .child(
            div()
                .px(px(6.0))
                .py(px(2.0))
                .rounded(px(ui::RADIUS_MD))
                .bg(cx.theme().foreground)
                .text_color(cx.theme().background)
                .text_size(px(11.0))
                .line_height(px(11.0))
                .font_weight(gpui::FontWeight::MEDIUM)
                .child(shown(value)),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    const PERCENT: Scale = Scale {
        low: 0.0,
        high: 100.0,
        step: 1.0,
    };

    #[test]
    fn a_press_on_the_thumb_takes_it_where_it_is() {
        for value in [0.0, 1.0, 37.0, 50.0, 99.0, 100.0] {
            let middle = PERCENT.thumb(value, WIDTH);
            assert!((8.0..=128.0).contains(&middle));
            for offset in [-8.0, -3.0, 0.0, 5.0, 8.0] {
                let grab = PERCENT.grab(value, middle + offset, WIDTH);
                let grab = grab.expect("the thumb is 16 pixels wide");
                let held = middle + offset - grab;
                assert_eq!(PERCENT.under(held, WIDTH), value, "{value} at {offset}");
                let moved = PERCENT.under(held + 12.0, WIDTH);
                assert_eq!(moved, (value + 10.0).min(100.0));
            }
        }
    }

    #[test]
    fn a_press_on_the_track_brings_the_thumb_under_the_pointer() {
        assert_eq!(PERCENT.grab(0.0, 68.0, WIDTH), None);
        let places = [
            (0.0, 0.0),
            (8.0, 0.0),
            (68.0, 50.0),
            (128.0, 100.0),
            (136.0, 100.0),
        ];
        for (x, value) in places {
            assert_eq!(PERCENT.under(x, WIDTH), value, "{x}");
        }
    }

    #[test]
    fn the_number_over_the_thumb_has_no_noise() {
        assert_eq!(shown(56.0), "56");
        assert_eq!(shown(1.0500001), "1.05");
    }

    #[test]
    fn a_slider_stops_at_its_steps_and_its_ends() {
        let scale = Scale {
            low: 0.8,
            high: 1.2,
            step: 0.05,
        };
        assert_eq!(scale.at(0.5), 1.0);
        assert_eq!(scale.at(0.61), 1.05);
        assert_eq!(scale.at(7.0), 1.2);
        assert_eq!(scale.snap(0.7), 0.8);
        assert_eq!(scale.share(1.2), 1.0);
    }
}
