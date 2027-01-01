//! Where a dragged row can go, and whose place it takes. The rules of the tabs
//! are those of `tab-drag.ts` and `tab-row-scroll.ts` in the web app.

/// The curve of the active tab, the fade of a cut row, and the gap before the
/// "+".
const CURVE: f32 = 10.0;
const FADE: f32 = 16.0;
const GAP: f32 = 9.0;

/// Two edges, along the way of the list.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Span {
    pub start: f32,
    pub end: f32,
}

impl Span {
    pub const fn new(start: f32, end: f32) -> Self {
        Self { start, end }
    }

    fn middle(self) -> f32 {
        f32::midpoint(self.start, self.end)
    }
}

/// How much of the row of tabs shows, how long it is, and how far it scrolled.
#[derive(Clone, Copy, Debug)]
pub struct RowView {
    pub view: f32,
    pub row: f32,
    pub scrolled: f32,
}

impl RowView {
    /// How much is hidden before and after the part that shows.
    fn hidden(self) -> (f32, f32) {
        let far = |way: f32| if way < 1.0 { 0.0 } else { way };
        (
            far(self.scrolled),
            far(self.row - self.view - self.scrolled),
        )
    }
}

/// How far a dragged tab goes: never out of the row, and clear of the fades and
/// the gap before the "+". A tab that the row cuts already can stay where it
/// is, so it does not jump when the drag starts.
pub fn keep_in_row(x: f32, tab: Span, row_start: f32, row: RowView) -> f32 {
    let (before, after) = row.hidden();
    let first = row_start + CURVE + before.min(FADE);
    let last = row_start + row.view - GAP - after.min(FADE + CURVE);
    let least = (first - tab.start).min(0.0);
    let most = (last - tab.end).max(0.0);
    x.max(least).min(most)
}

/// A row goes from the first place of its list to the last one.
pub fn keep_in_list(y: f32, own: Span, spots: &[(String, Span)]) -> f32 {
    let first = spots.first().map_or(own.start, |(_, spot)| spot.start);
    let last = spots.last().map_or(own.end, |(_, spot)| spot.end);
    y.max((first - own.start).min(0.0))
        .min((last - own.end).max(0.0))
}

/// The row whose place the dragged one takes. Its front edge must pass the
/// middle of a row, so a wide one also gets past a narrow one at the end, where
/// it cannot go further. The spots are in their order.
pub fn under_drag(spots: &[(String, Span)], id: &str, drag: Span) -> Option<String> {
    let own = spots.iter().find(|(other, _)| other == id)?.1;
    let left = spots
        .iter()
        .find(|(_, spot)| spot.start < own.start && spot.middle() > drag.start);
    let right = spots
        .iter()
        .rfind(|(_, spot)| spot.start > own.start && spot.middle() < drag.end);
    let over = left.or(right).map_or(id, |(other, _)| other);
    Some(over.to_owned())
}

/// A row that shows less while it moves: what is after it comes closer.
pub fn fold(spots: &mut [(String, Span)], id: &str, height: f32) {
    let Some(at) = spots.iter().position(|(other, _)| other == id) else {
        return;
    };
    let own = spots[at].1;
    let less = (own.end - own.start - height).max(0.0);
    spots[at].1.end -= less;
    for (_, spot) in &mut spots[at + 1..] {
        spot.start -= less;
        spot.end -= less;
    }
}

/// How fast the list goes on by itself, from -1 to 1: faster the nearer the
/// pointer is to an end, or beyond it.
pub fn pace(at: f32, view: Span, zone: f32) -> f32 {
    let room = (view.end - view.start) * zone;
    if room <= 0.0 {
        return 0.0;
    }
    let before = (view.start + room - at) / room;
    let after = (at - view.end + room) / room;
    if before > 0.0 {
        -before.min(1.0)
    } else {
        after.clamp(0.0, 1.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SHORT: RowView = RowView {
        view: 300.0,
        row: 300.0,
        scrolled: 0.0,
    };
    const LONG: RowView = RowView {
        view: 300.0,
        row: 900.0,
        scrolled: 200.0,
    };

    fn keep(x: f32, tab: (f32, f32), row: RowView) -> f32 {
        keep_in_row(x, Span::new(tab.0, tab.1), 100.0, row)
    }

    #[test]
    fn a_tab_follows_the_pointer_inside_the_row_and_stops_at_its_ends() {
        let tab = (150.0, 250.0);
        for (x, there) in [
            (20.0, 20.0),
            (-20.0, -20.0),
            (-500.0, -40.0),
            (500.0, 141.0),
        ] {
            assert!((keep(x, tab, SHORT) - there).abs() < 0.01, "{x}");
        }
    }

    #[test]
    fn a_tab_stays_clear_of_the_fades_of_a_scrolled_row() {
        let tab = (150.0, 250.0);
        assert!((keep(-500.0, tab, LONG) + 24.0).abs() < 0.01);
        assert!((keep(500.0, tab, LONG) - 115.0).abs() < 0.01);
    }

    #[test]
    fn a_tab_that_the_row_cuts_does_not_jump() {
        for tab in [(80.0, 180.0), (350.0, 450.0)] {
            assert!(keep(0.0, tab, LONG).abs() < 0.01);
        }
    }

    fn spots() -> Vec<(String, Span)> {
        [("a", 0.0, 200.0), ("b", 204.0, 300.0), ("c", 304.0, 364.0)]
            .map(|(id, start, end)| (id.to_owned(), Span::new(start, end)))
            .to_vec()
    }

    #[test]
    fn the_front_edge_passes_the_middle_of_a_tab() {
        for (id, start, end, over) in [
            ("a", 50.0, 250.0, "a"),
            ("a", 60.0, 260.0, "b"),
            ("c", 260.0, 320.0, "c"),
            ("c", 240.0, 300.0, "b"),
            // A wide one gets past a narrow one at the end, and back.
            ("a", 164.0, 364.0, "c"),
            ("c", 10.0, 70.0, "a"),
        ] {
            let found = under_drag(&spots(), id, Span::new(start, end));
            assert_eq!(found.as_deref(), Some(over), "{id} at {start}");
        }
        assert_eq!(under_drag(&spots(), "gone", Span::new(0.0, 10.0)), None);
    }

    #[test]
    fn a_row_stays_in_its_list() {
        let spots = spots();
        assert!((keep_in_list(-900.0, spots[1].1, &spots) + 204.0).abs() < 0.01);
        assert!((keep_in_list(900.0, spots[1].1, &spots) - 64.0).abs() < 0.01);
        assert!((keep_in_list(12.0, spots[1].1, &spots) - 12.0).abs() < 0.01);
    }

    #[test]
    fn an_open_row_that_folds_brings_the_next_ones_closer() {
        let mut spots = spots();
        fold(&mut spots, "a", 50.0);
        assert_eq!(spots[0].1, Span::new(0.0, 50.0));
        assert_eq!(spots[1].1, Span::new(54.0, 150.0));
    }

    #[test]
    fn a_list_goes_on_at_its_ends_only() {
        let view = Span::new(0.0, 100.0);
        assert!(pace(50.0, view, 0.2).abs() < f32::EPSILON);
        assert!((pace(10.0, view, 0.2) + 0.5).abs() < 0.01);
        assert!((pace(90.0, view, 0.2) - 0.5).abs() < 0.01);
        assert!((pace(900.0, view, 0.2) - 1.0).abs() < 0.01);
    }
}
