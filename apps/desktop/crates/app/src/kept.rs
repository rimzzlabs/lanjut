//! A part of a view that keeps its last frame while only another part moves.
//!
//! GPUI draws a view again when the view or something in it changes, and a view
//! draws all that it holds. So each frame of a page that moves would draw the
//! forms beside it too. A part draws again when its view changes, when
//! something in the part moves, and when the whole window does. A part must
//! not show anything that changes without one of these three.

use gpui::{
    AnyElement, App, AppContext as _, Context, Entity, IntoElement, Render, StyleRefinement,
    WeakEntity, Window,
};

type Draw<V> = fn(&mut V, &mut Window, &mut Context<V>) -> AnyElement;

pub struct Kept<V> {
    of: WeakEntity<V>,
    draw: Draw<V>,
}

impl<V: 'static> Kept<V> {
    pub fn new(of: &Entity<V>, draw: Draw<V>, cx: &mut App) -> Entity<Self> {
        cx.new(|cx| {
            cx.observe(of, |_, _, cx| cx.notify()).detach();
            Self {
                of: of.downgrade(),
                draw,
            }
        })
    }
}

impl<V: 'static> Render for Kept<V> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let draw = self.draw;
        self.of
            .update(cx, |view, cx| draw(view, window, cx))
            .unwrap_or_else(|_| gpui::Empty.into_any_element())
    }
}

/// The part, in the box that `size` gives it. What is in it never changes the
/// size of the box.
pub fn kept<V: 'static>(
    part: &Entity<Kept<V>>,
    size: StyleRefinement,
) -> impl IntoElement + use<V> {
    part.clone().cached(size)
}
