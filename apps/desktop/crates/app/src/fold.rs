//! A part that opens under its head and closes again. Its height follows a
//! spring, so what is below moves along, and a press in the middle turns it
//! around.

use std::cell::Cell;
use std::f32::consts::PI;
use std::rc::Rc;

use gpui::{
    AnyElement, App, ElementId, IntoElement, ParentElement as _, Pixels, Styled as _, Svg,
    Transformation, Window, canvas, div, radians,
};

use crate::motion;
use crate::moving::Moving;
use crate::slide::ghost;

struct State {
    share: Moving,
    /// The height of all that is in it.
    full: Rc<Cell<Pixels>>,
}

/// How far a part is open in this frame.
pub struct Fold {
    open: bool,
    share: f32,
    full: Rc<Cell<Pixels>>,
}

/// `at_once`: there is nothing to see of the way.
pub fn fold(
    id: impl Into<ElementId>,
    open: bool,
    at_once: bool,
    window: &mut Window,
    cx: &mut App,
) -> Fold {
    let end = if open { 1.0 } else { 0.0 };
    let state = window.use_keyed_state(id.into(), cx, |_, _| State {
        share: Moving::new(end, motion::PAGE, 0.002),
        full: Rc::default(),
    });
    state.update(cx, |state, cx| {
        state.share.to(end);
        if at_once || cx.reduce_motion() {
            state.share.finish();
        }
        Fold {
            open,
            share: state.share.frame(window, cx),
            full: state.full.clone(),
        }
    })
}

impl Fold {
    pub const fn share(&self) -> f32 {
        self.share
    }

    /// Whether any of it shows.
    pub fn shows(&self) -> bool {
        self.open || self.share > 0.0
    }

    /// The caret of the head points down, and up when it is open.
    pub fn turn(&self, caret: Svg) -> Svg {
        caret.with_transformation(Transformation::rotate(radians(self.share * PI)))
    }

    pub fn content(self, content: AnyElement) -> AnyElement {
        let full = self.full.clone();
        let measure = canvas(
            move |bounds, _, _| full.set(bounds.size.height),
            |_, (), _, _| {},
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full();
        let inside = div().w_full().child(content).child(measure);
        if self.open && self.share >= 1.0 {
            return inside.relative().into_any_element();
        }
        let inside = inside.absolute().top_0().left_0();
        div()
            .relative()
            .w_full()
            .h((self.full.get() * self.share).round())
            .overflow_hidden()
            // What closes takes no more presses.
            .child(ghost(inside, !self.open))
            .into_any_element()
    }
}
