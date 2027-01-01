//! How much of something is done, as a ring that fills from the top.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use gpui::{App, Bounds, Hsla, IntoElement, PathBuilder, Pixels, Styled as _, Window, point, px};
use gpui_component::ActiveTheme as _;

/// The ring of the web is drawn in a box of 36: a radius of 15.5, a line of 3.
const BOX: f32 = 36.0;
const RADIUS: f32 = 15.5;
const LINE: f32 = 3.0;
/// The widest angle of one curve. It leaves a circle by 2 parts in 10,000.
const STEP: f32 = TAU / 16.0;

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

/// A share of the circle, with round ends. It is the outline of the line in few
/// curves, because the window works it out again in every frame, and the
/// library has a ring on each card.
fn arc(share: f32, color: Hsla, bounds: Bounds<Pixels>, window: &mut Window) {
    let one = f32::from(bounds.size.width) / BOX;
    let (start, end) = (-FRAC_PI_2, share.mul_add(TAU, -FRAC_PI_2));
    let middle = (0.0, 0.0);
    let tip = |angle: f32| (angle.cos() * RADIUS, angle.sin() * RADIUS);
    let (outer, inner, round) = (RADIUS + LINE / 2.0, RADIUS - LINE / 2.0, LINE / 2.0);
    // The ends can lie over each other, and then both are filled.
    let filled = gpui::FillOptions {
        fill_rule: gpui::FillRule::NonZero,
    };
    let mut path = PathBuilder::fill().with_style(gpui::PathStyle::Fill(filled));
    let mut turn = |center: (f32, f32), radius: f32, from: f32, to: f32, is_first: bool| {
        let at = |angle: f32, radius: f32| {
            let (x, y) = (
                angle.cos().mul_add(radius, center.0),
                angle.sin().mul_add(radius, center.1),
            );
            bounds.center() + point(px(x * one), px(y * one))
        };
        if is_first {
            path.move_to(at(from, radius));
        }
        let steps = ((to - from).abs() / STEP).ceil().max(1.0);
        let step = (to - from) / steps;
        for index in 0..steps as usize {
            let next = step.mul_add(index as f32 + 1.0, from);
            let bend = at(next - step / 2.0, radius / (step / 2.0).cos());
            path.curve_to(at(next, radius), bend);
        }
    };
    let is_whole = share >= 1.0;
    turn(middle, outer, start, end, true);
    if !is_whole {
        turn(tip(end), round, end, end + PI, false);
    }
    turn(middle, inner, end, start, is_whole);
    if !is_whole {
        turn(tip(start), round, start + PI, start + TAU, false);
    }
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}
