//! The mark of the choice that is on: the raised row of the sidebar, the pill
//! of a segmented control, the line under a tab. One mark belongs to a group
//! and slides from choice to choice, also when the next choice comes while it
//! is still on its way.

use std::cell::Cell;
use std::collections::HashMap;
use std::rc::Rc;

use gpui::{
    App, Bounds, BoxShadow, Corners, Div, ElementId, Global, Hsla, IntoElement, ParentElement as _,
    Pixels, RenderOnce, SpringConfig, Styled as _, Window, canvas, div, fill, point, px, size,
};

use crate::motion;
use crate::moving::{Moving, ask_frame};

/// Where the choice that is on lies, and which one it is.
#[derive(Clone, Default)]
pub struct At(Rc<Cell<Chosen>>);

type Chosen = Option<(usize, Bounds<Pixels>)>;

impl At {
    /// A choice that is a button, with its mark behind the whole of it. A
    /// button keeps its padding from what is put in it, so its place is taken
    /// from around it.
    pub fn around(&self, choice: Option<usize>, button: impl IntoElement) -> Div {
        div()
            .relative()
            .child(button)
            .children(choice.map(|choice| self.here(choice)))
    }

    /// Goes into the choice that is on. It fills the choice, which must be a
    /// `relative` box, and not a button: see `around`.
    pub fn here(&self, choice: usize) -> impl IntoElement + use<> {
        let at = self.clone();
        canvas(
            move |bounds, _, _| at.0.set(Some((choice, bounds))),
            |_, (), _, _| {},
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full()
    }
}

/// Where each mark was drawn last. Only the smoke test keeps this.
#[derive(Default)]
pub struct Drawn(pub HashMap<String, Bounds<Pixels>>);

impl Global for Drawn {}

/// What a mark looks like.
#[derive(Clone, Default)]
pub struct Shape {
    pub color: Hsla,
    pub radius: f32,
    pub border: Option<Hsla>,
    pub shadows: Vec<BoxShadow>,
    /// Only a line of 2 pixels, on the line under the choices.
    pub is_line: bool,
}

/// The group's mark. It is the first child of the group, which must be
/// `relative`, so that the choices lie on it.
#[derive(IntoElement)]
pub struct Mark {
    id: ElementId,
    at: At,
    shape: Shape,
    spring: SpringConfig,
}

impl Mark {
    pub fn new(id: impl Into<ElementId>, at: &At, shape: Shape) -> Self {
        Self {
            id: id.into(),
            at: at.clone(),
            shape,
            spring: motion::MARK,
        }
    }

    pub const fn spring(mut self, spring: SpringConfig) -> Self {
        self.spring = spring;
        self
    }
}

struct State {
    choice: Option<usize>,
    /// The sides of the mark in its group: left, top, right, and bottom.
    sides: [Moving; 4],
}

impl State {
    /// Takes the place of the choice that is on. A choice that only got
    /// another size takes its mark along.
    fn aim(&mut self, choice: usize, sides: [f32; 4], still: bool) {
        let same = self.choice == Some(choice);
        let rests = self.sides.iter().all(Moving::rests);
        let jumps = still || self.choice.is_none() || same && rests;
        self.choice = Some(choice);
        for (side, goal) in self.sides.iter_mut().zip(sides) {
            side.to(goal);
            if jumps {
                side.finish();
            }
        }
    }
}

impl RenderOnce for Mark {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (at, shape, spring) = (self.at, self.shape, self.spring);
        let name = self.id.to_string();
        let state = window.use_keyed_state(self.id, cx, |_, _| State {
            choice: None,
            sides: [Moving::new(0.0, spring, 0.2); 4],
        });
        canvas(
            |_, _, _| {},
            move |group, (), window, cx| {
                let Some((choice, place)) = at.0.get() else {
                    // With nothing on, the next choice gets its mark at once.
                    return state.update(cx, |state, _| state.choice = None);
                };
                let from = [group.left(), group.top(), group.left(), group.top()];
                let to = [place.left(), place.top(), place.right(), place.bottom()];
                let goal = std::array::from_fn(|side| f32::from(to[side] - from[side]));
                let still = cx.reduce_motion();
                let now = cx.background_executor().now();
                let (sides, moves) = state.update(cx, |state, _| {
                    state.aim(choice, goal, still);
                    let sides: [f32; 4] = std::array::from_fn(|side| state.sides[side].step(now));
                    (sides, state.sides.iter().any(|side| !side.rests()))
                });
                if moves {
                    ask_frame(window);
                }
                let corner = group.origin + point(px(sides[0]), px(sides[1]));
                let whole = size(px(sides[2] - sides[0]), px(sides[3] - sides[1]));
                let bounds = Bounds::new(corner, whole);
                if cx.has_global::<Drawn>() {
                    cx.global_mut::<Drawn>().0.insert(name.clone(), bounds);
                }
                paint(&shape, bounds, window);
            },
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full()
    }
}

fn paint(shape: &Shape, mut bounds: Bounds<Pixels>, window: &mut Window) {
    if shape.is_line {
        bounds.origin.y = bounds.bottom() - px(1.0);
        bounds.size.height = px(2.0);
    }
    let corners = Corners::all(px(shape.radius));
    window.paint_drop_shadows(bounds, corners, &shape.shadows);
    let mut quad = fill(bounds, shape.color).corner_radii(corners);
    if let Some(border) = shape.border {
        quad = quad.border_widths(px(1.0)).border_color(border);
    }
    window.paint_quad(quad);
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use super::*;

    fn state() -> State {
        State {
            choice: None,
            sides: [Moving::new(0.0, motion::MARK, 0.2); 4],
        }
    }

    #[test]
    fn a_mark_shows_at_once_and_then_slides() {
        let mut state = state();
        let mut now = Instant::now();
        state.aim(0, [0.0, 0.0, 50.0, 30.0], false);
        assert!(state.sides.iter().all(Moving::rests));
        state.aim(1, [50.0, 0.0, 90.0, 30.0], false);
        state.sides[0].step(now);
        now += Duration::from_millis(30);
        let left = state.sides[0].step(now);
        assert!(left > 0.0 && left < 50.0, "{left}");
        // The person picks another one before it is there.
        state.aim(2, [90.0, 0.0, 140.0, 30.0], false);
        assert!((state.sides[0].value() - left).abs() < f32::EPSILON);
    }

    #[test]
    fn a_choice_that_grows_takes_its_mark_along() {
        let mut state = state();
        state.aim(0, [0.0, 0.0, 50.0, 30.0], false);
        state.aim(0, [0.0, 0.0, 70.0, 30.0], false);
        assert!((state.sides[2].value() - 70.0).abs() < f32::EPSILON);
    }

    #[test]
    fn with_reduced_motion_it_is_there_at_once() {
        let mut state = state();
        state.aim(0, [0.0, 0.0, 50.0, 30.0], true);
        state.aim(1, [50.0, 0.0, 90.0, 30.0], true);
        assert!(state.sides.iter().all(Moving::rests));
    }
}
