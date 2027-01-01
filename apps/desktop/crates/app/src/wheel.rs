//! Smooth steps for a mouse wheel. Windows reports a wheel in whole lines, and
//! a touchpad in pixels. Here the lines become a movement that starts fast and
//! comes to rest, and goes to the page as pixels, so each scroll area of the
//! app takes it. A touchpad already moves with the fingers and stays as it is.

use std::time::Instant;

use gpui::{
    App, DispatchPhase, Global, IntoElement, Modifiers, Pixels, PlatformInput, Point, ScrollDelta,
    ScrollEvent, Styled as _, TouchPhase, Window, canvas, point, px,
};

/// A step of a wheel is three lines, which move a page by this in a browser.
const LINE: f32 = 100.0 / 3.0;
/// How stiff the movement is. A step is there after about a sixth of a second.
const PULL: f32 = 30.0;
/// What is left is too little to see.
const REST: f32 = 0.4;

/// One direction of the movement.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Axis {
    /// What it still has to go.
    left: f32,
    speed: f32,
    /// What went by and was less than a pixel of the screen.
    part: f32,
}

impl Axis {
    /// Steps in one direction add up. One that goes back turns around at once.
    fn add(&mut self, by: f32) {
        if by * self.left < 0.0 {
            *self = Self::default();
        }
        self.left += by;
    }

    /// Moves on by `time` seconds, and gives the whole pixels for this frame.
    /// It is a spring that never swings back, and it keeps its speed when more
    /// is added.
    fn step(&mut self, time: f32, scale: f32) -> f32 {
        if self.left == 0.0 {
            return 0.0;
        }
        let off = -self.left;
        let pull = PULL.mul_add(off, self.speed);
        let fade = (-PULL * time).exp();
        let next = pull.mul_add(time, off) * fade;
        self.speed = (-PULL).mul_add(pull.mul_add(time, off), pull) * fade;
        self.part += next - off;
        self.left = -next;
        if self.left.abs() < REST {
            self.part += self.left;
            self.left = 0.0;
            self.speed = 0.0;
        }
        let whole = if self.left == 0.0 {
            (self.part * scale).round() / scale
        } else {
            (self.part * scale).trunc() / scale
        };
        self.part = if self.left == 0.0 {
            0.0
        } else {
            self.part - whole
        };
        whole
    }
}

#[derive(Default)]
struct Wheel {
    x: Axis,
    y: Axis,
    last: Option<Instant>,
    modifiers: Modifiers,
    /// What a wheel with Ctrl or Cmd turned, and is less than a step of the size.
    sizes: f32,
}

impl Global for Wheel {}

/// Catches the wheel before any scroll area. It belongs once in the window.
pub fn catcher() -> impl IntoElement {
    canvas(
        |_, _, _| (),
        |_, (), window, _| {
            window.on_mouse_event(|event: &ScrollEvent, phase, window, cx| {
                let sizes = crate::scale::CAN_RESIZE && crate::keys::commands(event.modifiers);
                if phase == DispatchPhase::Capture && sizes {
                    cx.stop_propagation();
                    let mut left = cx.default_global::<Wheel>().sizes;
                    crate::scale::turn(event.delta, &mut left, window, cx);
                    cx.default_global::<Wheel>().sizes = left;
                    return;
                }
                if phase == DispatchPhase::Capture
                    && let ScrollDelta::Lines(lines) = event.delta
                {
                    cx.stop_propagation();
                    // The size of the interface does not change how far a step goes.
                    let lines = lines.map(|part| part / crate::scale::factor());
                    turn(lines, event.modifiers, window, cx);
                }
            });
        },
    )
    .absolute()
    .size_0()
}

fn turn(lines: Point<f32>, modifiers: Modifiers, window: &mut Window, cx: &mut App) {
    // "One screen at a time" in Windows comes as a very large number of lines.
    let most = f32::from(crate::visible::room(window).height) * 0.85;
    let far = |lines: f32| (lines * LINE).clamp(-most, most);
    let (x, y) = (far(lines.x), far(lines.y));
    if cx.reduce_motion() {
        send(point(px(x), px(y)), modifiers, window, cx);
        return;
    }
    let now = cx.background_executor().now();
    let wheel = cx.default_global::<Wheel>();
    wheel.x.add(x);
    wheel.y.add(y);
    wheel.modifiers = modifiers;
    if wheel.last.is_none() {
        wheel.last = Some(now);
        window.on_next_frame(tick);
    }
}

/// Moves what is in motion, once for each frame.
fn tick(window: &mut Window, cx: &mut App) {
    if go(window, cx) {
        window.on_next_frame(tick);
    }
}

fn go(window: &mut Window, cx: &mut App) -> bool {
    let now = cx.background_executor().now();
    let scale = window.scale_factor();
    let wheel = cx.default_global::<Wheel>();
    let Some(last) = wheel.last else {
        return false;
    };
    let time = now.saturating_duration_since(last).as_secs_f32();
    let by = point(px(wheel.x.step(time, scale)), px(wheel.y.step(time, scale)));
    let moves = wheel.x.left != 0.0 || wheel.y.left != 0.0;
    wheel.last = moves.then_some(now);
    let modifiers = wheel.modifiers;
    if by != Point::default() {
        send(by, modifiers, window, cx);
    }
    moves
}

/// A window that nobody sees gets no frames, so its drawing moves the wheel.
pub fn wake(window: &mut Window, cx: &mut App) {
    if cx
        .try_global::<Wheel>()
        .is_some_and(|wheel| wheel.last.is_some())
    {
        window.defer(cx, |window, cx| {
            go(window, cx);
        });
    }
}

fn send(by: Point<Pixels>, modifiers: Modifiers, window: &mut Window, cx: &mut App) {
    let event = ScrollEvent {
        position: window.mouse_position(),
        delta: ScrollDelta::Pixels(by),
        modifiers,
        touch_phase: TouchPhase::Moved,
        ..ScrollEvent::default()
    };
    window.dispatch_event(PlatformInput::Scroll(event), cx);
}

#[cfg(test)]
mod tests {
    use super::*;

    const FRAME: f32 = 1.0 / 60.0;

    fn run(axis: &mut Axis) -> Vec<f32> {
        let mut steps = Vec::new();
        while axis.left != 0.0 && steps.len() < 200 {
            steps.push(axis.step(FRAME, 1.0));
        }
        steps
    }

    #[test]
    fn a_step_goes_all_the_way_in_a_short_time() {
        let mut axis = Axis::default();
        axis.add(100.0);
        let steps = run(&mut axis);
        assert_eq!(steps.iter().sum::<f32>(), 100.0);
        assert!(steps.len() < 20, "{} frames", steps.len());
        assert!(steps.iter().all(|step| *step >= 0.0 && step.fract() == 0.0));
    }

    #[test]
    fn steps_in_a_row_add_up_and_keep_the_speed() {
        let mut axis = Axis::default();
        axis.add(100.0);
        let mut gone = axis.step(FRAME, 1.0) + axis.step(FRAME, 1.0) + axis.step(FRAME, 1.0);
        let speed = axis.speed;
        axis.add(100.0);
        assert_eq!(axis.speed, speed);
        gone += run(&mut axis).iter().sum::<f32>();
        assert_eq!(gone, 200.0);
    }

    #[test]
    fn a_step_back_turns_around_at_once() {
        let mut axis = Axis::default();
        axis.add(300.0);
        axis.step(FRAME, 1.0);
        axis.add(-100.0);
        assert_eq!(run(&mut axis).iter().sum::<f32>(), -100.0);
    }

    #[test]
    fn a_sharper_screen_gets_finer_steps() {
        let mut axis = Axis::default();
        axis.add(1.0);
        let steps = run(&mut axis);
        assert_eq!(steps.iter().sum::<f32>(), 1.0);
        let mut fine = Axis::default();
        fine.add(10.0);
        assert_eq!((fine.step(FRAME, 2.0) * 2.0).fract(), 0.0);
    }
}
