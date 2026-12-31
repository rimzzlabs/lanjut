//! How much of something is done, as a ring that fills from the top.

use std::f32::consts::{FRAC_PI_2, TAU};

use gpui::{App, Bounds, Hsla, IntoElement, Pixels, Styled as _, Window, point, px};
use gpui_component::ActiveTheme as _;

/// The ring of the web is drawn in a box of 36: a radius of 15.5, a line of 3.
const BOX: f32 = 36.0;
const RADIUS: f32 = 15.5;
const LINE: f32 = 3.0;

pub fn progress_ring(percent: u32, size: f32, cx: &App) -> impl IntoElement {
    let (track, ink) = (cx.theme().muted, cx.theme().primary);
    gpui::canvas(
        |_, _, _| (),
        move |bounds, (), window, _| {
            arc(1.0, track, bounds, window);
            if percent > 0 {
                arc(percent.min(100) as f32 / 100.0, ink, bounds, window);
            }
        },
    )
    .size(px(size))
    .flex_none()
}

/// A share of the circle, with round ends.
fn arc(share: f32, color: Hsla, bounds: Bounds<Pixels>, window: &mut Window) {
    let one = f32::from(bounds.size.width) / BOX;
    let steps = (share * 96.0).ceil().max(1.0) as usize;
    let at = |step: usize| {
        let angle = share * TAU * step as f32 / steps as f32 - FRAC_PI_2;
        let radius = RADIUS * one;
        bounds.center() + point(px(angle.cos() * radius), px(angle.sin() * radius))
    };
    let line = gpui::StrokeOptions {
        line_width: LINE * one,
        line_cap: gpui::LineCap::Round,
        line_join: gpui::LineJoin::Round,
        ..Default::default()
    };
    let mut path =
        gpui::PathBuilder::stroke(px(LINE * one)).with_style(gpui::PathStyle::Stroke(line));
    path.move_to(at(0));
    for step in 1..=steps {
        path.line_to(at(step));
    }
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}
