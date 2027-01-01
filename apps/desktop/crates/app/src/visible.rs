//! The part of the window that a person sees. On Linux the app draws the shadow
//! and the edge of the window itself, and both are inside the window of GPUI.
//! So that window is larger than the page in it.
//!
//! The pointer, an open menu, and the place that a `canvas` gets all count from
//! the corner of the window of GPUI. What is `absolute` in the page counts from
//! the corner of the page. On Windows and macOS the two are the same.

use gpui::{Bounds, Edges, Pixels, Point, Size, Window, point, px, size};

#[cfg(target_os = "linux")]
use crate::linux::edges;

/// What the frame takes at each side of the window.
#[cfg(not(target_os = "linux"))]
fn edges(_: &Window) -> Edges<Pixels> {
    Edges::default()
}

/// What is left of some bounds without their edges.
pub fn inside(whole: Bounds<Pixels>, edges: Edges<Pixels>) -> Bounds<Pixels> {
    Bounds::new(
        whole.origin + point(edges.left, edges.top),
        size(
            whole.size.width - edges.left - edges.right,
            whole.size.height - edges.top - edges.bottom,
        ),
    )
}

/// The page, as the pointer counts.
pub fn area(window: &Window) -> Bounds<Pixels> {
    let whole = Bounds::new(Point::default(), window.viewport_size());
    inside(whole, edges(window))
}

/// The room that the page has.
pub fn room(window: &Window) -> Size<Pixels> {
    area(window).size
}

/// What an open menu keeps free at each side of the window, so that it stays
/// this far inside the page.
pub fn margin(margin: f32, window: &Window) -> Edges<Pixels> {
    edges(window) + Edges::all(px(margin))
}
