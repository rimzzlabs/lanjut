//! Where the pages of the carousel are: they glide to the chosen one, and a
//! drag moves them with the pointer.

use std::time::Instant;

use gpui::{App, Pixels, Window};

use crate::motion;
use crate::moving::Moving;

/// The space between two pages.
pub const GAP: f32 = 16.0;
/// What a throw needs, in pixels a second.
const THROW: f32 = 300.0;
/// Past the first and the last page they come along this much slower.
const PAST: f32 = 0.3;

/// The room of the carousel, and the width of one page in it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Room {
    pub view: f32,
    pub slide: f32,
    pub count: usize,
}

impl Room {
    fn most(self) -> f32 {
        let whole = (self.slide + GAP).mul_add(self.count as f32, -GAP);
        (whole - self.view).max(0.0)
    }

    /// How far the pages are moved to the left, so that one of them is in the
    /// middle. The first and the last one stay at their edge.
    pub fn moved(self, index: usize) -> f32 {
        let step = self.slide + GAP;
        let middle = step.mul_add(index as f32, -(self.view - self.slide) / 2.0);
        middle.clamp(0.0, self.most())
    }

    /// The page that a drag from the page `from` ends on.
    fn lands(self, from: usize, now: f32, speed: f32) -> usize {
        let far = |index: &usize| (self.moved(*index) - now).abs();
        let near = (0..self.count).min_by(|a, b| far(a).total_cmp(&far(b)));
        match near.unwrap_or(from) {
            near if near != from => near,
            _ if speed > THROW => (from + 1).min(self.count.saturating_sub(1)),
            _ if speed < -THROW => from.saturating_sub(1),
            _ => from,
        }
    }
}

struct Pull {
    from: Pixels,
    start: f32,
    at: Pixels,
    seen: Instant,
    /// To the left, in pixels a second.
    speed: f32,
}

pub struct Slides {
    room: Room,
    now: Moving,
    pull: Option<Pull>,
}

impl Slides {
    pub fn new() -> Self {
        Self {
            room: Room::default(),
            now: Moving::new(0.0, motion::PAPER, 0.3),
            pull: None,
        }
    }

    pub const fn value(&self) -> f32 {
        self.now.value()
    }

    /// The place of this frame, with the page `index` in the middle.
    pub fn frame(&mut self, index: usize, room: Room, window: &Window, cx: &App) -> f32 {
        let is_new = std::mem::replace(&mut self.room, room) != room;
        if self.pull.is_some() {
            return self.now.value();
        }
        self.now.to(room.moved(index));
        if is_new || cx.reduce_motion() {
            self.now.finish();
        }
        self.now.frame(window, cx)
    }

    /// The pointer is at `at`. The first call takes the pages.
    pub fn pull(&mut self, from: Pixels, at: Pixels, now: Instant) {
        let start = self.now.value();
        let pull = self.pull.get_or_insert(Pull {
            from,
            start,
            at: from,
            seen: now,
            speed: 0.0,
        });
        let passed = (now - pull.seen).as_secs_f32();
        if passed > 0.0 {
            pull.speed = f32::from(pull.at - at) / passed;
        }
        (pull.at, pull.seen) = (at, now);
        let free = pull.start + f32::from(pull.from - at);
        let inside = free.clamp(0.0, self.room.most());
        self.now.hold((free - inside).mul_add(PAST, inside));
    }

    /// Lets the pages go. Gives the one that comes to the middle.
    pub fn let_go(&mut self, index: usize, thrown: bool, now: Instant) -> usize {
        let Some(pull) = self.pull.take() else {
            return index;
        };
        // A pointer that rested before the release throws nothing.
        let rested = (now - pull.seen).as_millis() > 100;
        let speed = if rested || !thrown { 0.0 } else { pull.speed };
        self.now.push(speed);
        if thrown {
            self.room.lands(index, self.now.value(), speed)
        } else {
            index
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ROOM: Room = Room {
        view: 600.0,
        slide: 400.0,
        count: 5,
    };

    #[test]
    fn a_page_goes_to_the_middle_and_the_ends_stay_at_the_edge() {
        assert!(ROOM.moved(0).abs() < 0.1);
        assert!((ROOM.moved(2) - 732.0).abs() < 0.1);
        assert!((ROOM.moved(4) - ROOM.most()).abs() < 0.1);
    }

    #[test]
    fn a_drag_lands_on_the_nearest_page_and_a_throw_on_the_next() {
        let at = ROOM.moved(2);
        assert_eq!(ROOM.lands(2, at + 100.0, 0.0), 2);
        assert_eq!(ROOM.lands(2, at + 300.0, 0.0), 3);
        assert_eq!(ROOM.lands(2, at + 20.0, 900.0), 3);
        assert_eq!(ROOM.lands(2, at - 20.0, -900.0), 1);
        assert_eq!(ROOM.lands(0, 0.0, -900.0), 0);
        assert_eq!(ROOM.lands(4, ROOM.most(), 900.0), 4);
    }
}
