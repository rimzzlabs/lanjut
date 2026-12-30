//! A scroll that the app makes by itself, to show something. It glides there.
//! A scroll of the person in the meantime ends it, and so does the end of
//! the area.

use gpui::{App, EntityId, Global, Pixels, ScrollHandle, Window, point, px};

use crate::motion;
use crate::moving::{self, Moving};

struct Way {
    scroll: ScrollHandle,
    /// The view that draws what is scrolled.
    view: EntityId,
    top: Moving,
    /// The offset that the last frame gave. Another one is of the person.
    last: Pixels,
}

#[derive(Default)]
struct Ways(Vec<Way>);

impl Global for Ways {}

/// Brings the scroll area to `top`, which is how far it is scrolled then.
pub fn to(scroll: &ScrollHandle, top: f32, view: EntityId, window: &mut Window, cx: &mut App) {
    let offset = scroll.offset();
    // The area itself holds it to its end, which it may not know yet.
    let top = top.max(0.0);
    if cx.reduce_motion() {
        scroll.set_offset(point(offset.x, px(-top)));
        return cx.notify(view);
    }
    let mut moving = Moving::new(-f32::from(offset.y), motion::PAGE, 0.4);
    moving.to(top);
    if moving.rests() {
        return;
    }
    let ways = &mut cx.default_global::<Ways>().0;
    let is_idle = ways.is_empty();
    // A new way in the same view takes over from where that one is.
    ways.retain(|way| way.view != view);
    ways.push(Way {
        scroll: scroll.clone(),
        view,
        top: moving,
        last: offset.y,
    });
    if is_idle {
        window.on_next_frame(tick);
    }
    window.refresh();
}

fn tick(window: &mut Window, cx: &mut App) {
    if go(cx) {
        window.on_next_frame(tick);
    }
}

/// Moves on by a frame. Gives whether something still moves.
fn go(cx: &mut App) -> bool {
    let now = cx.background_executor().now();
    let mut views = Vec::new();
    let ways = &mut cx.default_global::<Ways>().0;
    ways.retain_mut(|way| {
        let offset = way.scroll.offset();
        if (offset.y - way.last).abs() > px(0.5) {
            return false;
        }
        let top = way.top.step(now);
        way.scroll.set_offset(point(offset.x, px(-top)));
        way.last = way.scroll.offset().y;
        views.push(way.view);
        !way.top.rests()
    });
    let moves = !ways.is_empty();
    for view in views {
        cx.notify(view);
    }
    if moves {
        moving::count_frame();
    }
    moves
}

/// A window that nobody sees gets no frames, so its drawing moves it on.
pub fn wake(window: &mut Window, cx: &mut App) {
    let moves = cx
        .try_global::<Ways>()
        .is_some_and(|ways| !ways.0.is_empty());
    if moves {
        window.defer(cx, |_, cx| {
            go(cx);
        });
    }
}
