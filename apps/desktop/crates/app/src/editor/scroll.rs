//! What the side panel scrolls to: an entry that moved, a row that the keyboard
//! moves, or a block that a check names.

use std::cell::RefCell;
use std::rc::Rc;

use gpui::{Context, IntoElement, Pixels, Styled as _, canvas, px};

use super::Editor;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Goal {
    id: String,
    /// It goes to the top of the panel, and not only into view.
    to_top: bool,
}

pub(super) type Aim = Rc<RefCell<Option<Goal>>>;

/// How far the panel scrolls to bring `place` into `view`. Both go from a top
/// to a bottom.
fn way(view: (Pixels, Pixels), place: (Pixels, Pixels), to_top: bool) -> Pixels {
    let (above, below) = (view.0 - place.0, view.1 - place.1);
    let tall = place.1 - place.0 > view.1 - view.0;
    if to_top || tall || above > px(0.0) {
        above
    } else {
        below.min(px(0.0))
    }
}

impl Editor {
    pub(super) fn scroll_to(&self, id: &str, to_top: bool, cx: &mut Context<Self>) {
        let id = id.to_owned();
        *self.aim.borrow_mut() = Some(Goal { id, to_top });
        cx.notify();
    }

    /// How far the panel is scrolled.
    pub(crate) fn scrolled(&self) -> Pixels {
        -self.panel_scroll.offset().y
    }

    /// Marks the place of what `scroll_to` names. It fills its parent, which
    /// must be `relative`.
    pub(super) fn anchor(&self, id: &str) -> impl IntoElement + use<> {
        let (aim, scroll, id) = (self.aim.clone(), self.panel_scroll.clone(), id.to_owned());
        canvas(
            move |bounds, window, cx| {
                let goal = aim.borrow().clone();
                let Some(goal) = goal.filter(|goal| goal.id == id) else {
                    return;
                };
                *aim.borrow_mut() = None;
                let view = scroll.bounds();
                let by = way(
                    (view.top(), view.bottom()),
                    (bounds.top(), bounds.bottom()),
                    goal.to_top,
                );
                if by != px(0.0) {
                    let offset = scroll.offset();
                    // The panel holds it to its end when it draws: the end that
                    // the handle knows can be the one of the tab before.
                    let y = (offset.y + by).min(px(0.0));
                    let view = window.current_view();
                    window.defer(cx, move |window, cx| {
                        crate::glide::to(&scroll, -f32::from(y), view, window, cx);
                    });
                    window.refresh();
                }
            },
            |_, (), _, _| {},
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_panel_scrolls_no_more_than_it_must() {
        let go = |top: f32, bottom: f32, to_top| {
            let place = (px(top), px(bottom));
            f32::from(way((px(100.0), px(500.0)), place, to_top))
        };
        assert_eq!(go(200.0, 300.0, false), 0.0);
        assert_eq!(go(450.0, 600.0, false), -100.0);
        assert_eq!(go(20.0, 80.0, false), 80.0);
        assert_eq!(go(300.0, 900.0, false), -200.0);
        assert_eq!(go(200.0, 300.0, true), -100.0);
    }
}
