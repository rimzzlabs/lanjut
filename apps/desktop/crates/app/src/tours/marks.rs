//! Where the things are that a tour points at.

use std::collections::HashMap;

use gpui::{
    App, Bounds, Global, IntoElement, ParentElement as _, Pixels, Styled as _, canvas, div,
};

use super::steps::Spot;

#[derive(Default)]
pub struct Marks {
    places: HashMap<Spot, Bounds<Pixels>>,
    /// A tour shows, so it has to follow what moves.
    pub follow: bool,
}

impl Global for Marks {}

impl Marks {
    pub fn place(spot: Spot, cx: &App) -> Option<Bounds<Pixels>> {
        cx.try_global::<Self>()?.places.get(&spot).copied()
    }

    /// Forgets the places, so what is not on screen any more has none.
    pub fn clear(follow: bool, cx: &mut App) {
        let marks = cx.default_global::<Self>();
        marks.places.clear();
        marks.follow = follow;
    }
}

/// Goes into an element that is `relative`, and notes where that one is.
pub fn mark(spot: Spot) -> impl IntoElement {
    canvas(
        move |bounds, window, cx| {
            let marks = cx.default_global::<Marks>();
            if marks.places.insert(spot, bounds) != Some(bounds) && marks.follow {
                window.defer(cx, |window, _| window.refresh());
            }
        },
        |_, (), _, _| {},
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

/// An element with a mark around it.
pub fn marked(spot: Spot, element: impl IntoElement) -> gpui::Div {
    div().relative().child(element).child(mark(spot))
}
