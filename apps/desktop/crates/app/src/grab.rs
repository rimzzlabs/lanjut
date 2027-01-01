//! A drag that the whole window follows. An element hears of a release only
//! when it is under the pointer, so an element cannot end a drag by itself:
//! the release can be over another one, or outside the window.

use std::rc::Rc;

use gpui::{
    AnyElement, App, CursorStyle, DispatchPhase, Global, IntoElement, MouseButton, MouseDownEvent,
    MouseMoveEvent, MouseUpEvent, ParentElement as _, Pixels, Point, Styled as _, Subscription,
    Window, canvas, deferred, div, prelude::FluentBuilder as _,
};

use crate::titlebar::ON_TOP;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum End {
    /// The button came up, or nobody holds it any more.
    Released,
    /// Escape: everything goes back to where it was.
    Cancelled,
}

/// How far the pointer goes before the drag starts. Until then a press is
/// still a click.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Start {
    AtOnce,
    Sideways(f32),
    Anywhere(f32),
}

impl Start {
    fn is_far(self, way: Point<Pixels>) -> bool {
        let (x, y) = (f32::from(way.x), f32::from(way.y));
        match self {
            Self::AtOnce => true,
            Self::Sideways(least) => x.abs() >= least,
            Self::Anywhere(least) => x.hypot(y) >= least,
        }
    }
}

type Moved = Rc<dyn Fn(Point<Pixels>, &mut Window, &mut App)>;
type Ended = Rc<dyn Fn(End, &mut Window, &mut App)>;

struct Grab {
    cursor: CursorStyle,
    /// Where it was pressed, while it still can be a click.
    waits: Option<(Point<Pixels>, Start)>,
    moved: Moved,
    ended: Ended,
    /// Escape ended it, and the button is still down. Its release is no click.
    spent: bool,
    /// The window had the focus at the start. When it loses that, the release
    /// can go to another window.
    was_active: bool,
    _keys: Subscription,
}

#[derive(Default)]
struct Held(Option<Grab>);

impl Global for Held {}

/// Starts a drag. Call it when the left button goes down.
pub fn start(
    cursor: CursorStyle,
    starts: Start,
    moved: impl Fn(Point<Pixels>, &mut Window, &mut App) + 'static,
    ended: impl Fn(End, &mut Window, &mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) {
    end(End::Released, window, cx);
    let keys = cx.intercept_keystrokes(|event, window, cx| {
        if event.keystroke.key == "escape" && is_on(cx) {
            cx.stop_propagation();
            end(End::Cancelled, window, cx);
        }
    });
    let waits = (starts != Start::AtOnce).then(|| (window.mouse_position(), starts));
    let grab = Grab {
        cursor,
        waits,
        moved: Rc::new(moved),
        ended: Rc::new(ended),
        spent: false,
        was_active: window.is_window_active(),
        _keys: keys,
    };
    cx.default_global::<Held>().0 = Some(grab);
    window.refresh();
}

pub fn is_on(cx: &App) -> bool {
    let held = cx.try_global::<Held>().and_then(|held| held.0.as_ref());
    held.is_some_and(|grab| grab.waits.is_none() && !grab.spent)
}

/// The drag starts when the pointer is far enough from the press.
fn begins(at: Point<Pixels>, window: &mut Window, cx: &mut App) -> bool {
    let Some(grab) = &mut cx.default_global::<Held>().0 else {
        return false;
    };
    if let Some((from, starts)) = grab.waits {
        if !starts.is_far(at - from) {
            return false;
        }
        grab.waits = None;
        window.refresh();
    }
    true
}

/// Ends the drag that runs, if there is one.
pub fn end(how: End, window: &mut Window, cx: &mut App) {
    let held = &mut cx.default_global::<Held>().0;
    let Some(grab) = held else {
        return;
    };
    let ran = grab.waits.is_none() && !grab.spent;
    let ended = ran.then(|| grab.ended.clone());
    if how == End::Cancelled {
        grab.spent = true;
    } else {
        *held = None;
    }
    if let Some(ended) = ended {
        ended(how, window, cx);
    }
    window.refresh();
}

/// Lies over the whole window during a drag, so that nothing else reacts to
/// the pointer.
pub fn layer(window: &mut Window, cx: &mut App) -> Option<AnyElement> {
    let grab = cx.try_global::<Held>()?.0.as_ref()?;
    let (cursor, moved) = (grab.cursor, grab.moved.clone());
    let (begun, spent) = (grab.waits.is_none(), grab.spent);
    if grab.was_active && !window.is_window_active() {
        window.defer(cx, |window, cx| end(End::Released, window, cx));
    }
    let listen = canvas(
        |_, _, _| {},
        move |_, (), window, _| {
            window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
                if phase != DispatchPhase::Capture {
                    return;
                }
                if event.pressed_button != Some(MouseButton::Left) {
                    end(End::Released, window, cx);
                } else if spent {
                    cx.stop_propagation();
                } else if begins(event.position, window, cx) {
                    cx.stop_propagation();
                    moved(event.position, window, cx);
                }
            });
            window.on_mouse_event(|_: &MouseUpEvent, phase, window, cx| {
                if phase == DispatchPhase::Capture {
                    end(End::Released, window, cx);
                }
            });
            window.on_mouse_event(|_: &MouseDownEvent, phase, window, cx| {
                if phase == DispatchPhase::Capture {
                    end(End::Released, window, cx);
                }
            });
        },
    );
    let layer = div()
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .when(begun, gpui::InteractiveElement::occlude)
        .when(begun && !spent, |this| this.cursor(cursor))
        .child(listen.size_full());
    Some(deferred(layer).with_priority(ON_TOP + 2).into_any_element())
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{point, px};

    #[test]
    fn a_small_move_is_still_a_click() {
        let way = |x, y| point(px(x), px(y));
        assert!(Start::AtOnce.is_far(way(0.0, 0.0)));
        assert!(!Start::Sideways(5.0).is_far(way(4.0, 200.0)));
        assert!(Start::Sideways(5.0).is_far(way(-5.0, 0.0)));
        assert!(!Start::Anywhere(8.0).is_far(way(5.0, 5.0)));
        assert!(Start::Anywhere(8.0).is_far(way(0.0, -8.0)));
    }
}
