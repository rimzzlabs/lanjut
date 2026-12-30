//! A text whose lines are about the same length: `text-balance` of the web.
//! Without it, a hint can leave one word alone on its last line.

use std::cell::RefCell;
use std::rc::Rc;

use gpui::{
    App, AvailableSpace, Bounds, Element, ElementId, GlobalElementId, InspectorElementId, LayoutId,
    Pixels, SharedString, Style, Window, WrappedLine, px, size,
};

/// More lines than this stay as they are, as in a browser.
const MOST_LINES: usize = 6;

type Lines = Rc<RefCell<Vec<WrappedLine>>>;

pub struct Balanced(pub SharedString);

fn rows(lines: &[WrappedLine]) -> usize {
    lines
        .iter()
        .map(|line| line.wrap_boundaries().len() + 1)
        .sum()
}

/// The smallest width that needs no more rows than `width` does.
fn narrowest(width: f32, rows_at: impl Fn(f32) -> usize) -> f32 {
    let rows = rows_at(width);
    if !(2..=MOST_LINES).contains(&rows) {
        return width;
    }
    let (mut low, mut high) = (width / 2.0, width);
    while high - low > 1.0 {
        let middle = f32::midpoint(low, high);
        if rows_at(middle) > rows {
            low = middle;
        } else {
            high = middle;
        }
    }
    high
}

impl Element for Balanced {
    type RequestLayoutState = Lines;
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
        _: &mut App,
    ) -> (LayoutId, Lines) {
        let shaped = Lines::default();
        let (text, kept) = (self.0.clone(), shaped.clone());
        let font = window.text_style();
        let font_size = font.font_size.to_pixels(window.rem_size());
        let row = window.line_height();
        let runs = vec![font.to_run(text.len())];
        let layout =
            window.request_measured_layout(Style::default(), move |known, room, window, _| {
                let room = known.width.or(match room.width {
                    AvailableSpace::Definite(width) => Some(width),
                    _ => None,
                });
                let shape = |width: Option<Pixels>| {
                    let system = window.text_system();
                    let lines = system.shape_text(text.clone(), font_size, &runs, width, None);
                    lines.map(Vec::from_iter).unwrap_or_default()
                };
                let width = room.map(|room| {
                    px(narrowest(room.into(), |width| {
                        rows(&shape(Some(px(width))))
                    }))
                });
                let lines = shape(width);
                let widest = lines.iter().map(|line| line.size(row).width);
                let widest = widest.fold(px(0.0), Pixels::max);
                let height = row * rows(&lines) as f32;
                *kept.borrow_mut() = lines;
                size(room.map_or(widest, |room| room.min(widest)).ceil(), height)
            });
        (layout, shaped)
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut Lines,
        _: &mut Window,
        _: &mut App,
    ) {
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        lines: &mut Lines,
        (): &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let row = window.line_height();
        let align = window.text_style().text_align;
        let mut at = bounds.origin;
        for line in lines.borrow().iter() {
            line.paint(at, row, align, Some(bounds), window, cx).ok();
            at.y += line.size(row).height;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::narrowest;

    #[test]
    fn two_rows_take_the_width_that_fills_both() {
        // A text of 340 px that can break anywhere.
        let rows = |width: f32| (340.0 / width).ceil() as usize;
        let width = narrowest(336.0, rows);
        assert!((170.0..172.0).contains(&width), "{width}");
    }

    #[test]
    fn one_row_and_long_texts_keep_the_width() {
        assert!((narrowest(336.0, |_| 1) - 336.0).abs() < f32::EPSILON);
        assert!((narrowest(336.0, |_| 7) - 336.0).abs() < f32::EPSILON);
    }
}
