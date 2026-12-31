//! The motion of a tour. The lit part of the page is one shape, and the card is
//! one card: they travel from step to step, and turn to the newest one at once.

use std::cell::Cell;
use std::rc::Rc;
use std::time::Instant;

use gpui::{Bounds, Pixels, Point, Size, point, px, size};

use super::steps::{Side, Step, Tour};
use crate::motion;
use crate::moving::Moving;

/// The card.
pub const WIDTH: f32 = 320.0;
/// The room between the hole and the card, which the arrow fills.
const GAP: f32 = 19.0;
/// How far a card in a corner stands inside the edge of the hole.
const INSET: f32 = 6.0;
/// What the card keeps from the edge of the window.
const MARGIN: f32 = 8.0;
pub const RADIUS: f32 = 16.0;
/// Where the arrow is on a card in a corner, and what it always keeps from the
/// ends of a side.
const CORNER: f32 = 22.0;
/// So many frames a new page may need to say where its parts are.
const PATIENCE: u8 = 20;

/// What a frame has to show.
pub struct Goal {
    pub tour: Tour,
    pub index: usize,
    pub step: Step,
    /// Where the part is that the step is about, if it is on screen. It can
    /// reach out of the window, and the card stands beside the whole of it.
    pub hole: Option<Bounds<Pixels>>,
}

pub struct Light {
    /// The sides of the hole: left, top, right, and bottom.
    sides: [Moving; 4],
    radius: Moving,
    /// How dark the page is around the hole.
    shade: Moving,
    corner: [Moving; 2],
    height: Moving,
    /// Where the arrow comes out of the card, and where it points.
    arrow: [Moving; 4],
    arrow_shown: Moving,
    /// The height that the words need, from the last frame.
    pub measured: Rc<Cell<Option<f32>>>,
    /// The step that shows, also while the tour goes away.
    pub last: Option<(Tour, usize, Step)>,
    window: Size<Pixels>,
    waited: u8,
    /// The light went out to this step, so from now on it follows the part.
    aimed: bool,
    is_new: bool,
}

/// How the tour looks in this frame.
#[derive(Clone, Copy, Debug)]
pub struct Look {
    pub hole: Bounds<Pixels>,
    pub radius: f32,
    pub shade: f32,
    pub card: Point<Pixels>,
    /// Nothing until the words were measured.
    pub height: Option<f32>,
    pub card_shown: f32,
    pub arrow: Point<Pixels>,
    pub arrow_to: (f32, f32),
    pub arrow_shown: f32,
    pub moves: bool,
}

impl Default for Light {
    fn default() -> Self {
        let place = Moving::new(0.0, motion::PAPER, 0.3);
        let share = Moving::new(0.0, motion::PAPER, 0.004);
        Self {
            sides: [place; 4],
            radius: place,
            shade: share,
            corner: [place; 2],
            height: place,
            arrow: [place, place, share, share],
            arrow_shown: share,
            measured: Rc::default(),
            last: None,
            window: Size::default(),
            waited: 0,
            aimed: false,
            is_new: true,
        }
    }
}

fn sides_of(bounds: Bounds<Pixels>) -> [f32; 4] {
    [
        bounds.left().into(),
        bounds.top().into(),
        bounds.right().into(),
        bounds.bottom().into(),
    ]
}

/// The corner of the card beside a hole, inside the window.
fn card_at(
    hole: Option<Bounds<Pixels>>,
    side: Side,
    height: f32,
    window: Size<Pixels>,
) -> [f32; 2] {
    let (width, room) = (f32::from(window.width), f32::from(window.height));
    let Some(hole) = hole else {
        return [(width - WIDTH) / 2.0, (room - height) / 2.0];
    };
    let [left, top, right, bottom] = sides_of(hole);
    let middle = ((left + right - WIDTH) / 2.0, (top + bottom - height) / 2.0);
    let (above, below) = (top - GAP - height, bottom + GAP);
    let (x, y) = match side {
        Side::Middle => middle,
        Side::Left => (left - GAP - WIDTH, middle.1),
        Side::Right => (right + GAP, middle.1),
        Side::Top => (middle.0, above),
        Side::TopRight => (right - INSET - WIDTH, above),
        Side::Bottom => (middle.0, below),
        Side::BottomLeft => (left + INSET, below),
        Side::BottomRight => (right - INSET - WIDTH, below),
    };
    let inside = |at: f32, length: f32, room: f32| at.min(room - MARGIN - length).max(MARGIN);
    [inside(x, WIDTH, width), inside(y, height, room)]
}

/// Where the arrow leaves the card, and its direction. It is at the middle of
/// the hole, or near the corner that the card shares with it. A card that the
/// window pushes aside leaves the arrow where it was, as far as it reaches.
fn arrow_at(hole: Bounds<Pixels>, side: Side, card: [f32; 2], height: f32) -> [f32; 4] {
    let [left, _, right, _] = sides_of(hole);
    let x = match side {
        Side::BottomLeft => left + INSET + CORNER,
        Side::TopRight | Side::BottomRight => right - INSET - CORNER,
        _ => hole.center().x.into(),
    };
    let along =
        |at: f32, card: f32, length: f32| (at - card).clamp(CORNER, (length - CORNER).max(CORNER));
    let x = along(x, card[0], WIDTH);
    let y = along(hole.center().y.into(), card[1], height);
    match side {
        Side::Left => [WIDTH, y, 1.0, 0.0],
        Side::Right => [0.0, y, -1.0, 0.0],
        Side::Top | Side::TopRight => [x, height, 0.0, 1.0],
        Side::Middle | Side::Bottom | Side::BottomLeft | Side::BottomRight => [x, 0.0, 0.0, -1.0],
    }
}

fn aim<const N: usize>(values: &mut [Moving; N], goals: [f32; N], at_once: bool) {
    for (value, goal) in values.iter_mut().zip(goals) {
        value.to(goal);
        if at_once {
            value.finish();
        }
    }
}

impl Light {
    /// Whether something of a tour is still on screen.
    pub fn is_out(&self) -> bool {
        self.shade.target() == 0.0 && self.shade.rests()
    }

    /// Moves on by one frame. Without a goal the tour goes away. `still` is for
    /// a person who wants no motion: the places change at once.
    pub fn step(
        &mut self,
        goal: Option<Goal>,
        window: Size<Pixels>,
        still: bool,
        now: Instant,
    ) -> Look {
        let whole = Bounds::new(Point::default(), window);
        if self.is_out() {
            // The light closes in from the whole window.
            aim(&mut self.sides, sides_of(whole), true);
            self.radius.to(0.0);
            self.radius.finish();
            self.is_new = true;
            self.waited = 0;
        }
        let resized = self.window != window && !self.is_new;
        self.window = window;
        if let Some(goal) = goal {
            self.shade.to(1.0);
            self.follow(&goal, resized || still);
        } else {
            self.shade.to(0.0);
            aim(&mut self.sides, sides_of(whole), still);
            self.radius.to(0.0);
        }
        self.look(now)
    }

    fn follow(&mut self, goal: &Goal, at_once: bool) {
        let same =
            matches!(self.last, Some((tour, index, _)) if (tour, index) == (goal.tour, goal.index));
        if !same || self.is_new {
            self.waited = 0;
            self.aimed = false;
        }
        self.last = Some((goal.tour, goal.index, goal.step));
        if goal.step.spot.is_some() && goal.hole.is_none() && self.waited < PATIENCE {
            // The page is not laid out yet. The light waits where it is.
            self.waited += 1;
            return;
        }
        self.waited = 0;
        // What moves on the page takes its light along.
        let rests = self.sides.iter().chain(&self.corner).all(Moving::rests);
        let at_once = at_once || (self.aimed && rests);
        let middle = point(self.window.width / 2.0, self.window.height / 2.0);
        let hole = goal
            .hole
            .unwrap_or(Bounds::new(middle, size(px(0.0), px(0.0))));
        let whole = Bounds::new(Point::default(), self.window);
        aim(&mut self.sides, sides_of(hole.intersect(&whole)), at_once);
        self.aimed = true;
        self.radius.to(RADIUS);
        let Some(height) = self.measured.get() else {
            return;
        };
        let first = self.is_new;
        self.is_new = false;
        self.height.to(height);
        let card = card_at(goal.hole, goal.step.side, height, self.window);
        aim(&mut self.corner, card, at_once || first);
        if at_once || first {
            self.height.finish();
        }
        let area = Bounds::new(point(px(card[0]), px(card[1])), size(px(WIDTH), px(height)));
        let points = goal
            .hole
            .filter(|hole| goal.step.side != Side::Middle && !hole.intersects(&area));
        self.arrow_shown
            .to(if points.is_some() { 1.0 } else { 0.0 });
        if let Some(hole) = points {
            // An arrow that nobody sees yet has no way to go.
            let hidden = self.arrow_shown.value() == 0.0;
            let arrow = arrow_at(hole, goal.step.side, card, height);
            aim(&mut self.arrow, arrow, at_once || first || hidden);
        }
    }

    fn look(&mut self, now: Instant) -> Look {
        let all = self
            .sides
            .iter_mut()
            .chain(&mut self.corner)
            .chain(&mut self.arrow)
            .chain([
                &mut self.radius,
                &mut self.shade,
                &mut self.height,
                &mut self.arrow_shown,
            ]);
        let mut moves = self.waited > 0 && self.waited < PATIENCE;
        for value in all {
            value.step(now);
            moves |= !value.rests();
        }
        let at = |value: &Moving| px(value.value());
        let [left, top, right, bottom] = self.sides.each_ref().map(at);
        let shade = self.shade.value().clamp(0.0, 1.0);
        Look {
            hole: Bounds::from_corners(point(left, top), point(right.max(left), bottom.max(top))),
            radius: self.radius.value().max(0.0),
            shade,
            card: point(at(&self.corner[0]), at(&self.corner[1])),
            height: (!self.is_new).then(|| self.height.value()),
            card_shown: if self.is_new {
                0.0
            } else {
                2.5f32.mul_add(shade, -1.5).clamp(0.0, 1.0)
            },
            arrow: point(at(&self.arrow[0]), at(&self.arrow[1])),
            arrow_to: (self.arrow[2].value(), self.arrow[3].value()),
            arrow_shown: self.arrow_shown.value().clamp(0.0, 1.0),
            moves,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    const WINDOW: Size<Pixels> = Size {
        width: px(1440.0),
        height: px(900.0),
    };

    fn hole(left: f32, top: f32) -> Bounds<Pixels> {
        Bounds::new(point(px(left), px(top)), size(px(100.0), px(40.0)))
    }

    fn goal(index: usize, at: Option<Bounds<Pixels>>) -> Option<Goal> {
        let step = Tour::Library.steps()[index];
        Some(Goal {
            tour: Tour::Library,
            index,
            step,
            hole: at,
        })
    }

    struct Run {
        light: Light,
        now: Instant,
    }

    impl Run {
        fn new() -> Self {
            let light = Light::default();
            light.measured.set(Some(150.0));
            let now = Instant::now();
            Self { light, now }
        }

        fn frames(&mut self, count: usize, goal: impl Fn() -> Option<Goal>) -> Vec<Look> {
            let mut frame = || {
                self.now += Duration::from_millis(16);
                self.light.step(goal(), WINDOW, false, self.now)
            };
            (0..count).map(|_| frame()).collect()
        }
    }

    #[test]
    fn the_light_closes_in_from_the_whole_window() {
        let mut run = Run::new();
        let looks = run.frames(60, || goal(1, Some(hole(1000.0, 200.0))));
        assert!(looks[0].hole.size.width > px(1200.0));
        assert!(looks[0].card_shown < 0.01);
        let last = looks.last().unwrap();
        assert_eq!((last.hole, last.moves), (hole(1000.0, 200.0), false));
        assert_eq!((last.card_shown, last.shade), (1.0, 1.0));
    }

    #[test]
    fn a_fast_press_turns_to_the_newest_step_from_where_it_is() {
        let mut run = Run::new();
        run.frames(60, || goal(1, Some(hole(1000.0, 200.0))));
        let away = run.frames(6, || goal(2, Some(hole(20.0, 700.0))));
        let on_the_way = away.last().unwrap().hole;
        let back = run.frames(60, || goal(1, Some(hole(1000.0, 200.0))));
        assert!((back[0].hole.left() - on_the_way.left()).abs() < px(80.0));
        assert_eq!(back.last().unwrap().hole, hole(1000.0, 200.0));
    }

    #[test]
    fn it_waits_for_a_page_that_is_not_there_yet() {
        let mut run = Run::new();
        run.frames(60, || goal(1, Some(hole(1000.0, 200.0))));
        let looks = run.frames(3, || goal(2, None));
        assert!(
            looks
                .iter()
                .all(|look| look.hole == hole(1000.0, 200.0) && look.moves)
        );
        let looks = run.frames(60, || goal(2, Some(hole(20.0, 700.0))));
        assert!(looks[2].hole.left() > px(500.0), "it jumped");
        assert_eq!(looks.last().unwrap().hole, hole(20.0, 700.0));
    }

    #[test]
    fn it_follows_its_part_and_a_new_size_at_once() {
        let mut run = Run::new();
        run.frames(60, || goal(1, Some(hole(1000.0, 200.0))));
        let moved = run.frames(1, || goal(1, Some(hole(900.0, 210.0))));
        assert_eq!((moved[0].hole, moved[0].moves), (hole(900.0, 210.0), false));
        run.frames(2, || goal(2, Some(hole(20.0, 700.0))));
        let window = size(px(1000.0), px(700.0));
        let look = run
            .light
            .step(goal(2, Some(hole(20.0, 500.0))), window, false, run.now);
        assert_eq!(look.hole, hole(20.0, 500.0));
    }

    #[test]
    fn the_end_opens_the_light_and_leaves_nothing() {
        let mut run = Run::new();
        run.frames(60, || goal(1, Some(hole(1000.0, 200.0))));
        let looks = run.frames(60, || None);
        assert!(looks[4].hole.size.width > px(200.0) && looks[4].shade < 1.0);
        assert!(run.light.is_out() && !looks.last().unwrap().moves);
    }

    #[test]
    fn the_card_stays_in_the_window_and_the_arrow_points_at_the_part() {
        let at = hole(1330.0, 850.0);
        let card = card_at(Some(at), Side::BottomRight, 150.0, WINDOW);
        assert_eq!(card, [1104.0, 742.0]);
        let at = hole(1000.0, 100.0);
        let card = card_at(Some(at), Side::BottomRight, 150.0, WINDOW);
        assert_eq!(card, [774.0, 159.0]);
        let arrow = arrow_at(at, Side::BottomRight, card, 150.0);
        assert_eq!(arrow, [298.0, 0.0, 0.0, -1.0]);
        // At the edge the card gives way, and the arrow stays at the part.
        let at = hole(1340.0, 100.0);
        let card = card_at(Some(at), Side::Bottom, 150.0, WINDOW);
        assert_eq!(card, [1112.0, 159.0]);
        assert_eq!(arrow_at(at, Side::Bottom, card, 150.0)[0], 278.0);
        let card = card_at(Some(at), Side::Middle, 20.0, WINDOW);
        assert_eq!(card[1], 110.0);
    }
}
