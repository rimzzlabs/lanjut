//! A value on a spring that its owner keeps, for a motion that outlives one
//! element: a page that comes in, or a sheet of paper on its way. It keeps its
//! place and its speed when its target changes.

use std::cell::Cell;
use std::time::{Duration, Instant};

use gpui::{App, SpringConfig, SpringState, Window};

/// A frame that came late moves things on by no more than this. The motion
/// then goes on a little later, and does not jump.
const LONGEST: Duration = Duration::from_millis(34);

thread_local! {
    static FRAMES: Cell<u64> = const { Cell::new(0) };
    static STEP: Cell<Duration> = const { Cell::new(LONGEST) };
}

/// Moves things on by no more than this in a frame. The smoke test takes a
/// picture of each frame, which takes longer than the frame.
pub fn slow_down(step: Option<Duration>) {
    STEP.set(step.unwrap_or(LONGEST));
}

/// Asks for one more frame, because something still moves.
pub fn ask_frame(window: &Window) {
    FRAMES.set(FRAMES.get() + 1);
    window.request_animation_frame();
}

/// How many frames were asked for. It stands still when all is at rest.
pub fn frames() -> u64 {
    FRAMES.get()
}

#[derive(Clone, Copy, Debug)]
pub struct Moving {
    spring: SpringConfig,
    state: SpringState,
    target: f32,
    /// What is near enough to the target, in the units of the value.
    near: f32,
    at: Option<Instant>,
}

impl Moving {
    pub const fn new(value: f32, spring: SpringConfig, near: f32) -> Self {
        Self {
            spring,
            state: SpringState {
                position: value,
                velocity: 0.0,
            },
            target: value,
            near,
            at: None,
        }
    }

    pub const fn to(&mut self, target: f32) {
        self.target = target;
    }

    pub const fn value(&self) -> f32 {
        self.state.position
    }

    pub const fn target(&self) -> f32 {
        self.target
    }

    #[allow(clippy::float_cmp)] // It is set to the target when it comes to rest.
    pub fn rests(&self) -> bool {
        self.state.position == self.target && self.state.velocity == 0.0
    }

    /// Goes to the end at once.
    pub const fn finish(&mut self) {
        self.state = SpringState {
            position: self.target,
            velocity: 0.0,
        };
        self.at = None;
    }

    pub fn step(&mut self, now: Instant) -> f32 {
        if self.rests() {
            self.at = None;
            return self.target;
        }
        let passed = now - self.at.replace(now).unwrap_or(now);
        let passed = passed.min(STEP.get()).as_secs_f32();
        self.state = self.spring.step(self.state, self.target, passed);
        if self.spring.is_settled(self.state, self.target, self.near) {
            self.finish();
        }
        self.state.position
    }

    /// The value of this frame. It asks for the next frame while it moves.
    pub fn frame(&mut self, window: &Window, cx: &App) -> f32 {
        let value = self.step(cx.background_executor().now());
        if !self.rests() {
            ask_frame(window);
        }
        value
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::motion::PAGE;

    const FRAME: Duration = Duration::from_micros(16_667);

    fn run(moving: &mut Moving, at: &mut Instant, frames: u32) -> Vec<f32> {
        (0..frames)
            .map(|_| {
                *at += FRAME;
                moving.step(*at)
            })
            .collect()
    }

    #[test]
    fn it_comes_to_rest_at_its_target_in_time_and_never_passes_it() {
        let mut moving = Moving::new(0.0, PAGE, 0.001);
        moving.to(1.0);
        let mut at = Instant::now();
        moving.step(at);
        let values = run(&mut moving, &mut at, 30);
        assert!(
            values.windows(2).all(|pair| pair[1] >= pair[0]),
            "{values:?}"
        );
        assert!(moving.rests());
        assert!((moving.value() - 1.0).abs() < f32::EPSILON);
    }

    #[test]
    fn it_keeps_its_place_and_its_speed_when_it_turns_around() {
        let mut moving = Moving::new(0.0, PAGE, 0.001);
        moving.to(1.0);
        let mut at = Instant::now();
        moving.step(at);
        let before = run(&mut moving, &mut at, 5);
        let speed = before[4] - before[3];
        moving.to(0.0);
        let after = run(&mut moving, &mut at, 60);
        // It goes on for a moment, slower, and turns: no jump back.
        assert!(after[0] > before[4], "{before:?} {after:?}");
        assert!(after[0] - before[4] < speed);
        let steps = after.windows(2).map(|pair| (pair[1] - pair[0]).abs());
        assert!(steps.fold(0.0, f32::max) < 0.2);
        assert!(moving.rests() && moving.value().abs() < f32::EPSILON);
    }

    #[test]
    fn a_late_frame_makes_no_jump() {
        let mut moving = Moving::new(0.0, PAGE, 0.001);
        moving.to(1.0);
        let at = Instant::now();
        moving.step(at);
        assert!(moving.step(at + Duration::from_millis(400)) < 0.4);
    }

    #[test]
    fn at_rest_it_costs_no_time() {
        let mut moving = Moving::new(0.0, PAGE, 0.001);
        let at = Instant::now();
        moving.step(at);
        moving.to(1.0);
        // The rest before it does not count.
        assert!(moving.step(at + Duration::from_secs(5)).abs() < f32::EPSILON);
    }
}
