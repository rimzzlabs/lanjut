//! Things in a list that take another place: they glide there from where they
//! are. A new one fades in. A list that becomes wider or narrower lays its
//! things out at once, because then they all follow the window.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use gpui::{
    AnyElement, App, Bounds, Element, ElementId, GlobalElementId, InspectorElementId, IntoElement,
    LayoutId, Pixels, Point, SharedString, Size, Styled, Window, canvas, point,
    prelude::FluentBuilder, px,
};

use crate::motion;
use crate::moving::{Moving, ask_frame};

/// One thing of the list. `x` and `y` are how far it still is from its place.
struct Item {
    place: Option<Point<Pixels>>,
    size: Size<Pixels>,
    /// It lies over the others: a person holds it, or it glides home.
    lifted: bool,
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
            size: Size::default(),
            lifted: false,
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

/// The thing that a person holds. It is where the pointer brings it, and not
/// at its place.
struct Held {
    key: SharedString,
    start: Point<Pixels>,
    by: Point<Pixels>,
    /// Where the list was then. A list that scrolls does not take it along,
    /// unless it is at the end of its way.
    list: Option<Point<Pixels>>,
}

/// Where a thing of the list is, from the start of the list.
#[derive(Clone, Debug)]
pub struct Spot {
    pub key: SharedString,
    pub at: Bounds<Pixels>,
}

#[derive(Default)]
struct State {
    list: Bounds<Pixels>,
    items: HashMap<SharedString, Item>,
    /// It was drawn before, so what is new in it came just now.
    known: bool,
    at_once: bool,
    held: Option<Held>,
    /// What this frame draws at its end, over the rest.
    over: Vec<AnyElement>,
}

/// The things of one list, in this frame.
#[derive(Clone)]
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
        // What a person let go still glides home, and the others with it.
        let lifted = state.items.values().any(|item| item.lifted);
        state.at_once = (at_once && !lifted) || cx.reduce_motion();
    }
    Places(state)
}

impl Places {
    /// A place of the window as one of the list. It goes with what scrolls.
    pub fn inside(&self, at: Point<Pixels>) -> Point<Pixels> {
        at - self.0.borrow().list.origin
    }

    pub fn spots(&self) -> Vec<Spot> {
        let state = self.0.borrow();
        let spot = |(key, item): (&SharedString, &Item)| {
            Some(Spot {
                key: key.clone(),
                at: Bounds::new(item.place?, item.size),
            })
        };
        state.items.iter().filter_map(spot).collect()
    }

    /// The pointer takes a thing from where the eye sees it.
    pub fn hold(&self, key: &str) {
        let state = &mut *self.0.borrow_mut();
        let Some((key, item)) = state.items.get_key_value(key) else {
            return;
        };
        let off = point(px(item.x.value()), px(item.y.value()));
        state.held = Some(Held {
            key: key.clone(),
            start: item.place.unwrap_or_default() + off,
            by: Point::default(),
            list: None,
        });
    }

    /// Brings what it holds that far from where it took it.
    pub fn pull(&self, by: Point<Pixels>, is_free: bool) {
        let state = &mut *self.0.borrow_mut();
        if let Some(held) = &mut state.held {
            held.by = by;
            held.list = is_free.then_some(state.list.origin);
        }
    }

    /// Where a person sees the start of a thing, for the smoke test.
    pub fn seen(&self, key: &str) -> Option<Point<Pixels>> {
        let state = self.0.borrow();
        let item = state.items.get(key)?;
        let off = point(px(item.x.value()), px(item.y.value()));
        Some(state.list.origin + item.place? + off)
    }

    /// The middle of a thing in the window, for the smoke test.
    pub fn middle(&self, key: &str) -> Option<Point<Pixels>> {
        let state = self.0.borrow();
        let item = state.items.get(key)?;
        Some(state.list.origin + Bounds::new(item.place?, item.size).center())
    }

    /// How far it is from where the pointer took it.
    pub fn pulled(&self) -> Option<Point<Pixels>> {
        self.0.borrow().held.as_ref().map(|held| held.by)
    }

    /// It glides to its place from where it is.
    pub fn let_go(&self) {
        self.0.borrow_mut().held = None;
    }

    pub fn is_lifted(&self, key: &str) -> bool {
        let state = self.0.borrow();
        state.items.get(key).is_some_and(|item| item.lifted)
    }

    /// The last child of a list with things that a person can take.
    pub fn top(&self) -> Top {
        Top(self.0.clone())
    }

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
                    item.size = bounds.size;
                    let held = state.held.as_ref().filter(|held| held.key == self.key);
                    if let Some(held) = held {
                        let moved = held.list.map(|list| list - state.list.origin);
                        let off = held.start + held.by + moved.unwrap_or_default() - place;
                        item.x.hold(off.x.into());
                        item.y.hold(off.y.into());
                        item.lifted = true;
                        return point(off.x.into(), off.y.into());
                    }
                    if cx.reduce_motion() {
                        item.x.finish();
                        item.y.finish();
                    }
                    let off = point(item.x.frame(window, cx), item.y.frame(window, cx));
                    if item.lifted && item.x.rests() && item.y.rests() {
                        item.lifted = false;
                        // It takes its look at rest.
                        ask_frame(window);
                    }
                    off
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
        let state = &mut *self.state.borrow_mut();
        if state.items.get(&self.key).is_some_and(|item| item.lifted) {
            let child = std::mem::replace(&mut self.child, gpui::Empty.into_any_element());
            state.over.push(child);
            return;
        }
        self.child.paint(window, cx);
    }
}

/// Paints what lies over the other things of its list.
pub struct Top(Rc<RefCell<State>>);

impl IntoElement for Top {
    type Element = gpui::Canvas<()>;

    fn into_element(self) -> Self::Element {
        let state = self.0;
        canvas(
            |_, _, _| {},
            move |_, (), window, cx| {
                let over = std::mem::take(&mut state.borrow_mut().over);
                for mut child in over {
                    child.paint(window, cx);
                }
            },
        )
        .absolute()
        .size_0()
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
