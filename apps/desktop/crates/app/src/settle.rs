//! Things in a list that take another place: they glide there from where they
//! are. A new one fades in. A list that becomes wider or narrower lays its
//! things out at once, because then they all follow the window.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use gpui::{
    AnyElement, App, Bounds, Element, ElementId, GlobalElementId, InspectorElementId, IntoElement,
    LayoutId, Pixels, Point, SharedString, Styled, Window, canvas, point, prelude::FluentBuilder,
    px,
};

use crate::motion;
use crate::moving::Moving;

/// One thing of the list. `x` and `y` are how far it still is from its place.
struct Item {
    place: Option<Point<Pixels>>,
    x: Moving,
    y: Moving,
    shown: Moving,
    drawn: bool,
}

impl Item {
    fn new(comes: bool) -> Self {
        let mut shown = Moving::new(if comes { 0.0 } else { 1.0 }, motion::ENTRANCE, 0.004);
        shown.to(1.0);
        Self {
            place: None,
            x: Moving::new(0.0, motion::PAPER, 0.2),
            y: Moving::new(0.0, motion::PAPER, 0.2),
            shown,
            drawn: true,
        }
    }

    /// Its place is another one now. It stays where the eye sees it.
    fn go_to(&mut self, place: Point<Pixels>, at_once: bool) {
        let old = self.place.replace(place);
        if let Some(old) = old.filter(|_| !at_once) {
            let (x, y) = (f32::from(old.x - place.x), f32::from(old.y - place.y));
            self.x.shift(x);
            self.y.shift(y);
        }
    }
}

#[derive(Default)]
struct State {
    list: Bounds<Pixels>,
    items: HashMap<SharedString, Item>,
    /// It was drawn before, so what is new in it came just now.
    known: bool,
    at_once: bool,
}

/// The things of one list, in this frame.
pub struct Places(Rc<RefCell<State>>);

/// `at_once`: something else moves the list, such as a change of its page.
pub fn places(
    id: impl Into<ElementId>,
    at_once: bool,
    window: &mut Window,
    cx: &mut App,
) -> Places {
    let state = window.use_keyed_state(id.into(), cx, |_, _| {
        Rc::new(RefCell::new(State::default()))
    });
    let state = state.read(cx).clone();
    {
        let state = &mut *state.borrow_mut();
        // What the last frame did not have is gone.
        state
            .items
            .retain(|_, item| std::mem::take(&mut item.drawn));
        state.at_once = at_once || cx.reduce_motion();
    }
    Places(state)
}

impl Places {
    /// The first child of the list, which must be `relative`. `grows`: its
    /// width is that of the things in it.
    pub fn frame(&self, grows: bool) -> impl IntoElement + use<> {
        let state = self.0.clone();
        canvas(
            move |bounds, _, _| {
                let state = &mut *state.borrow_mut();
                let resized = !grows && state.list.size.width != bounds.size.width;
                state.at_once |= resized;
                state.list = bounds;
                state.known = true;
            },
            |_, (), _, _| {},
        )
        .absolute()
        // A list that scrolls would count more than a point at its first thing
        // as something to scroll to.
        .when(!grows, |this| this.top_0().left_0().size_full())
    }

    /// A thing of the list. The key is its own and stays the same.
    pub fn item<E: IntoElement + Styled>(
        &self,
        key: impl Into<SharedString>,
        element: E,
        window: &Window,
        cx: &App,
    ) -> Settle {
        let key = key.into();
        let state = &mut *self.0.borrow_mut();
        let comes = state.known;
        let item = state.items.entry(key.clone());
        let item = item.or_insert_with(|| Item::new(comes));
        item.drawn = true;
        let shown = item.shown.frame(window, cx);
        Settle {
            key,
            state: self.0.clone(),
            child: element
                .when(shown < 1.0, |this| this.opacity(shown))
                .into_any_element(),
        }
    }
}

pub struct Settle {
    key: SharedString,
    state: Rc<RefCell<State>>,
    child: AnyElement,
}

impl Element for Settle {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        (self.child.request_layout(window, cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        (): &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let off = {
            let state = &mut *self.state.borrow_mut();
            let place = bounds.origin - state.list.origin;
            state
                .items
                .get_mut(&self.key)
                .map_or(point(0.0, 0.0), |item| {
                    item.go_to(place, state.at_once);
                    point(item.x.frame(window, cx), item.y.frame(window, cx))
                })
        };
        let scale = window.scale_factor();
        let whole = |value: f32| px((value * scale).round() / scale);
        window.with_element_offset(point(whole(off.x), whole(off.y)), |window| {
            self.child.prepaint(window, cx);
        });
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        (): &mut (),
        (): &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.child.paint(window, cx);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(x: f32, y: f32) -> Point<Pixels> {
        point(px(x), px(y))
    }

    #[test]
    fn a_thing_stays_where_it_is_seen_when_its_place_changes() {
        let mut item = Item::new(false);
        item.go_to(at(10.0, 0.0), false);
        assert!(item.x.rests(), "the first place is no move");
        item.go_to(at(110.0, 40.0), false);
        assert!((item.x.value() + 100.0).abs() < f32::EPSILON);
        assert!((item.y.value() + 40.0).abs() < f32::EPSILON);
        // Back again before it left: it is at home.
        item.go_to(at(10.0, 0.0), false);
        assert!(item.x.value().abs() < f32::EPSILON);
    }

    #[test]
    fn a_list_that_changes_its_width_moves_nothing() {
        let mut item = Item::new(false);
        item.go_to(at(10.0, 0.0), false);
        item.go_to(at(90.0, 0.0), true);
        assert!(item.x.rests() && item.x.value().abs() < f32::EPSILON);
    }
}
