//! A slider with the look of the web app: a 6px track and a 16px thumb.

use std::cell::Cell;
use std::rc::Rc;

use gpui::{
    App, Bounds, Context, DragMoveEvent, Empty, FocusHandle, InteractiveElement as _, IntoElement,
    MouseButton, ParentElement as _, Pixels, Render, SharedString, StatefulInteractiveElement as _,
    Styled as _, Window, canvas, div, prelude::FluentBuilder as _, px, relative,
};
use gpui_component::ActiveTheme as _;

use crate::ui;

/// What moves while a thumb is dragged. Nothing shows at the pointer.
struct Thumb(SharedString);

impl Render for Thumb {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        Empty
    }
}

type Change = Rc<dyn Fn(f64, &mut Window, &mut App)>;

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

    fn share(self, value: f64) -> f32 {
        ((value - self.low) / (self.high - self.low)).clamp(0.0, 1.0) as f32
    }
}

pub fn slider(
    id: &'static str,
    label: &'static str,
    value: f64,
    scale: Scale,
    change: Change,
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
            Rc::new(Cell::new(Bounds::<Pixels>::default()))
        })
        .read(cx)
        .clone();
    let move_to = {
        let change = change.clone();
        move |x: Pixels, bounds: Bounds<Pixels>, window: &mut Window, cx: &mut App| {
            let share = (x - bounds.left()) / bounds.size.width.max(px(1.0));
            let next = scale.at(f64::from(share));
            if (next - value).abs() > f64::EPSILON {
                change(next, window, cx);
            }
        }
    };
    let (pressed, dragged) = (move_to.clone(), move_to);
    let (measured, handle) = (place.clone(), focus.clone());
    let focused = focus.is_focused(window);
    let share = scale.share(value);
    let blue = cx.theme().primary;
    div()
        .id(id)
        .aria_label(label)
        .track_focus(&focus)
        .relative()
        .w(px(136.0))
        .h(px(16.0))
        .flex_none()
        .on_mouse_down(MouseButton::Left, move |event, window, cx| {
            handle.focus(window, cx);
            pressed(event.position.x, place.get(), window, cx);
        })
        .on_drag(Thumb(id.into()), |thumb, _, _, cx| {
            gpui::AppContext::new(cx, |_| Thumb(thumb.0.clone()))
        })
        .on_drag_move(move |event: &DragMoveEvent<Thumb>, window, cx| {
            if event.drag(cx).0 == id {
                dragged(event.event.position.x, event.bounds, window, cx);
            }
        })
        .on_key_down(move |event, window, cx| {
            let next = match event.keystroke.key.as_str() {
                "left" | "down" => value - scale.step,
                "right" | "up" => value + scale.step,
                "home" => scale.low,
                "end" => scale.high,
                _ => return,
            };
            cx.stop_propagation();
            change(scale.snap(next), window, cx);
        })
        .child(
            canvas(move |bounds, _, _| measured.set(bounds), |_, (), _, _| {})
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
                .child(div().h_full().w(relative(share)).rounded_full().bg(blue)),
        )
        .child(
            // The thumb stays inside the ends of the track.
            div()
                .absolute()
                .left_0()
                .right_0()
                .mr(px(16.0))
                .h_full()
                .child(
                    div()
                        .absolute()
                        .left(relative(share))
                        .size(px(16.0))
                        .rounded_full()
                        .border_1()
                        .border_color(blue)
                        .bg(gpui::white())
                        .shadow(ui::shadow_xs())
                        .when(focused, |this| this.shadow(ui::focus_ring(cx))),
                ),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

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
