//! A drag that the whole window follows. An element hears of a release only
//! when it is under the pointer, so an element cannot end a drag by itself:
//! the release can be over another one, or outside the window.

use std::rc::Rc;

use gpui::{
    AnyElement, App, CursorStyle, DispatchPhase, Global, InteractiveElement as _, IntoElement,
    MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, ParentElement as _, Pixels, Point,
    Styled as _, Subscription, Window, canvas, deferred, div,
};

use crate::titlebar::ON_TOP;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum End {
    /// The button came up, or nobody holds it any more.
    Released,
    /// Escape: everything goes back to where it was.
    Cancelled,
}

type Moved = Rc<dyn Fn(Point<Pixels>, &mut Window, &mut App)>;
type Ended = Rc<dyn Fn(End, &mut Window, &mut App)>;

struct Grab {
    cursor: CursorStyle,
    moved: Moved,
    ended: Ended,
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
    moved: impl Fn(Point<Pixels>, &mut Window, &mut App) + 'static,
    ended: impl Fn(End, &mut Window, &mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) {
    end(End::Released, window, cx);
    let keys = cx.intercept_keystrokes(|event, window, cx| {
        if event.keystroke.key == "escape" {
            cx.stop_propagation();
            end(End::Cancelled, window, cx);
        }
    });
    let grab = Grab {
        cursor,
        moved: Rc::new(moved),
        ended: Rc::new(ended),
        was_active: window.is_window_active(),
        _keys: keys,
    };
    cx.default_global::<Held>().0 = Some(grab);
    window.refresh();
}

pub fn is_on(cx: &App) -> bool {
    cx.try_global::<Held>().is_some_and(|held| held.0.is_some())
}

/// Ends the drag that runs, if there is one.
pub fn end(how: End, window: &mut Window, cx: &mut App) {
    if let Some(grab) = cx.default_global::<Held>().0.take() {
        (grab.ended)(how, window, cx);
        window.refresh();
    }
}

/// Lies over the whole window during a drag, so that nothing else reacts to
/// the pointer.
pub fn layer(window: &mut Window, cx: &mut App) -> Option<AnyElement> {
    let grab = cx.try_global::<Held>()?.0.as_ref()?;
    let (cursor, moved) = (grab.cursor, grab.moved.clone());
    if grab.was_active && !window.is_window_active() {
        window.defer(cx, |window, cx| end(End::Released, window, cx));
    }
    let listen = canvas(
        |_, _, _| {},
        move |_, (), window, _| {
            window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
                if phase != DispatchPhase::Capture || !is_on(cx) {
                    return;
                }
                cx.stop_propagation();
                if event.pressed_button == Some(MouseButton::Left) {
                    moved(event.position, window, cx);
                } else {
                    end(End::Released, window, cx);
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
        .occlude()
        .cursor(cursor)
        .child(listen.size_full());
    Some(deferred(layer).with_priority(ON_TOP + 2).into_any_element())
}
