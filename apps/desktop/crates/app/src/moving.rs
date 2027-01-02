//! A value on a spring that its owner keeps, for a motion that outlives one
//! element: a page that comes in, or a sheet of paper on its way. It keeps its
//! place and its speed when its target changes.

use std::cell::Cell;
use std::time::{Duration, Instant};

use gpui::{App, ElementId, Pixels, SpringConfig, SpringState, Window, px};

use crate::motion;
use crate::passage::opacity_of;

/// A frame that came late moves things on by no more than this. The motion
/// then goes on a little later, and does not jump.
const LONGEST: Duration = Duration::from_millis(34);

#[cfg(feature = "screenshots")]
thread_local! {
    static WAITING: std::cell::RefCell<Vec<gpui::EntityId>> = const { std::cell::RefCell::new(Vec::new()) };
}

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
    count_frame();
    next_frame(window);
}

/// Draws the view that draws now again in the next frame.
pub fn next_frame(window: &Window) {
    #[cfg(feature = "screenshots")]
    waits(window);
    window.request_animation_frame();
}

/// The view that draws now has asked Windows for a frame.
#[cfg(feature = "screenshots")]
pub fn waits(window: &Window) {
    WAITING.with_borrow_mut(|waiting| waiting.push(window.current_view()));
}

/// Whether a view waits for a frame.
#[cfg(feature = "screenshots")]
pub fn is_awaited() -> bool {
    WAITING.with_borrow(|waiting| !waiting.is_empty())
}

/// Gives the views the frame that they wait for. Windows gives a hidden window
/// none.
#[cfg(feature = "screenshots")]
pub fn wake(cx: &mut gpui::App) {
    for view in WAITING.take() {
        cx.notify(view);
    }
}

/// Something moves that gets its frames in another way.
pub fn count_frame() {
    FRAMES.set(FRAMES.get() + 1);
}

/// How many frames were asked for. It stands still when all is at rest.
pub fn frames() -> u64 {
    FRAMES.get()
}

/// The time that a motion has run, without the frames that came late.
#[derive(Clone, Copy, Debug, Default)]
pub struct Clock {
    passed: Duration,
    at: Option<Instant>,
}

impl Clock {
    pub fn tick(&mut self, now: Instant) -> Duration {
        let passed = now - self.at.replace(now).unwrap_or(now);
        self.passed += passed.min(STEP.get());
        self.passed
    }

    pub const fn passed(&self) -> Duration {
        self.passed
    }

    /// Goes on to `least`, when the frames came too slowly to get there.
    pub fn reach(&mut self, least: Duration) {
        self.passed = self.passed.max(least);
    }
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

    /// Something else, such as the pointer, says where it is.
    pub const fn hold(&mut self, value: f32) {
        self.state = SpringState {
            position: value,
            velocity: 0.0,
        };
        self.at = None;
    }

    /// Its target goes away from it by this much, and it keeps its speed.
    pub fn shift(&mut self, by: f32) {
        self.state.position += by;
    }

    /// Gives it a speed, in values a second.
    pub const fn push(&mut self, speed: f32) {
        self.state.velocity = speed;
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

/// How a new content comes into a place that keeps its size: another tab, or
/// another résumé.
#[derive(Clone, Copy, Debug)]
pub struct Entrance {
    share: f32,
    /// The new content lies after the old one.
    ahead: bool,
}

impl Entrance {
    /// So much is there in the first frame, so that nothing flashes.
    const START: f32 = 0.55;

    pub const fn share(self) -> f32 {
        self.share
    }

    pub fn opacity(self) -> f32 {
        opacity_of(self.share)
    }

    /// How far it still has to go, from the side that it comes from.
    pub fn off(self, full: f32, cx: &App) -> Pixels {
        let full = if self.ahead { full } else { -full };
        px(motion::distance(full, self.share, cx).round())
    }
}

struct Entering<K> {
    key: K,
    share: Moving,
    ahead: bool,
}

/// Brings in what `key` names, when it is not what the last frame had there.
/// While something else carries the eye it is there at once.
pub fn entrance<K: PartialOrd + Clone + 'static>(
    id: impl Into<ElementId>,
    key: &K,
    at_once: bool,
    window: &mut Window,
    cx: &mut App,
) -> Entrance {
    let state = window.use_keyed_state(id.into(), cx, |_, _| Entering {
        key: key.clone(),
        share: Moving::new(1.0, motion::PAGE, 0.002),
        ahead: true,
    });
    state.update(cx, |state, cx| {
        if state.key != *key {
            state.ahead = state.key < *key;
            state.key = key.clone();
            state.share = Moving::new(Entrance::START, motion::PAGE, 0.002);
            state.share.to(1.0);
        }
        if at_once {
            state.share.finish();
        }
        Entrance {
            share: state.share.frame(window, cx),
            ahead: state.ahead,
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::motion::PAGE;

    const FRAME: Duration = Duration::from_micros(16_667);

    #[test]
    fn a_clock_leaves_out_a_long_frame_and_can_still_catch_up() {
        let (start, mut clock) = (Instant::now(), Clock::default());
        let second = Duration::from_secs(1);
        clock.tick(start);
        assert_eq!(clock.tick(start + second), STEP.get());
        clock.reach(second);
        assert_eq!(clock.passed(), second);
        clock.reach(FRAME);
        assert_eq!(clock.passed(), second);
        assert_eq!(clock.tick(start + second + FRAME), second + FRAME);
    }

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
