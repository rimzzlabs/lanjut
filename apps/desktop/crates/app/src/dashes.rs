//! A dashed line along the edge of a box, as a browser draws it: dashes of three
//! widths with gaps of two. The own dashes of GPUI are so close that they look
//! solid.

use gpui::{
    Bounds, Hsla, IntoElement, PathBuilder, Pixels, Point, Styled as _, Window, canvas, fill,
    point, px, size,
};

const DASH: f32 = 3.0;
const GAP: f32 = 2.0;

/// Lies over the box that it goes into, which needs `relative` and no border.
pub fn dashes(radius: f32, width: f32, color: Hsla) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |bounds, (), window, _| {
            // Whole pixels, or one side gets one and the other two.
            let pixel = 1.0 / window.scale_factor();
            let width = f32::from(window.pixel_snap(px(width))).max(pixel);
            sides(bounds, radius, width, color, window);
            corners(bounds, radius, width, color, window);
        },
    )
    .absolute()
    .inset_0()
}

/// Where the dashes of a side start, and how long one is with its gap. A side
/// starts and ends with half a gap, so it meets the corners evenly.
fn places(length: f32, width: f32) -> (usize, f32) {
    let count = (length / ((DASH + GAP) * width)).round().max(1.0);
    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    (count as usize, length / count)
}

/// Rectangles and no path: a path has soft edges here.
fn sides(at: Bounds<Pixels>, radius: f32, width: f32, color: Hsla, window: &mut Window) {
    let (least, most, r, w) = (at.origin, at.bottom_right(), px(radius), px(width));
    let (across, down) = (at.size.width - r * 2.0, at.size.height - r * 2.0);
    for is_across in [true, false] {
        let length = f32::from(if is_across { across } else { down });
        if length <= 0.0 {
            continue;
        }
        let (count, step) = places(length, width);
        for index in 0..count {
            #[expect(clippy::cast_precision_loss)]
            let along = r + px((index as f32 + 0.5) * step - DASH * width / 2.0);
            let dash = px(DASH * width);
            let (one, other, area) = if is_across {
                let x = least.x + along;
                (point(x, least.y), point(x, most.y - w), size(dash, w))
            } else {
                let y = least.y + along;
                (point(least.x, y), point(most.x - w, y), size(w, dash))
            };
            for origin in [one, other] {
                window.paint_quad(fill(Bounds::new(origin, area), color));
            }
        }
    }
}

fn corners(at: Bounds<Pixels>, radius: f32, width: f32, color: Hsla, window: &mut Window) {
    let half = px(width / 2.0);
    let (least, most, r) = (at.origin, at.bottom_right(), px(radius));
    let round = r - half;
    let mut corner = |from: Point<Pixels>, to: Point<Pixels>| {
        let mut path =
            PathBuilder::stroke(px(width)).dash_array(&[px(width * DASH), px(width * GAP)]);
        path.move_to(from);
        path.arc_to(point(round, round), px(0.0), false, true, to);
        if let Ok(path) = path.build() {
            window.paint_path(path, color);
        }
    };
    let (left, top) = (least.x + half, least.y + half);
    let (right, bottom) = (most.x - half, most.y - half);
    corner(point(left, least.y + r), point(least.x + r, top));
    corner(point(most.x - r, top), point(right, least.y + r));
    corner(point(right, most.y - r), point(most.x - r, bottom));
    corner(point(least.x + r, bottom), point(left, most.y - r));
}

#[cfg(test)]
mod tests {
    use super::places;

    #[test]
    fn the_dashes_fill_the_side_with_even_gaps() {
        let (count, step) = places(343.0, 1.0);
        assert_eq!(count, 69);
        assert!((step * 69.0 - 343.0).abs() < 0.01);
        assert_eq!(places(2.0, 1.0).0, 1);
    }
}
