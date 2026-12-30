//! What changes its look under the pointer in more than a color of its
//! ground. GPUI lays the text out before it knows where the pointer is, so a
//! `group_hover` can neither color a text nor move a thing.

use std::cell::Cell;
use std::rc::Rc;

use gpui::{
    AnyElement, App, InteractiveElement as _, IntoElement, ParentElement as _, RenderOnce,
    Styled as _, Window, div,
};

use crate::control::{leaves, note};
use crate::motion;

type Draw = Box<dyn FnOnce(f32, &App) -> AnyElement>;

/// Draws with the share of the hovered look, from 0 to 1. The element around
/// it needs an id of its own.
#[derive(IntoElement)]
pub struct Over(Draw);

impl Over {
    pub fn new<E: IntoElement>(draw: impl FnOnce(f32, &App) -> E + 'static) -> Self {
        Self(Box::new(move |share, cx| {
            draw(share, cx).into_any_element()
        }))
    }
}

impl RenderOnce for Over {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let hovered = window.use_keyed_state("over", cx, |_, _| false);
        let on = *hovered.read(cx);
        let share = motion::fade("over-share", on, motion::TOUCH, window, cx);
        let here = Rc::new(Cell::new(false));
        let (is_here, enters) = (here.clone(), hovered.clone());
        div()
            .relative()
            .w_full()
            .on_mouse_move(move |_, _, cx| {
                is_here.set(true);
                if !*enters.read(cx) {
                    enters.update(cx, note(true));
                }
            })
            .child((self.0)(share, cx))
            .child(leaves(here, hovered))
    }
}
