//! One place that shows one of several things, such as a place to drop a file
//! and then the file. The new one fades in, and the height goes on from the
//! old one, so that what is below never jumps.

use std::cell::Cell;
use std::rc::Rc;

use gpui::{
    AnyElement, App, ElementId, IntoElement, ParentElement as _, Pixels, RenderOnce, Styled as _,
    Window, canvas, div, px,
};

use crate::motion;
use crate::moving::{self, Moving, ask_frame};

#[derive(IntoElement)]
pub struct Swap {
    id: ElementId,
    shows: u8,
    content: AnyElement,
}

/// `shows` names what the content is now.
pub fn swap(id: impl Into<ElementId>, shows: u8, content: impl IntoElement) -> Swap {
    Swap {
        id: id.into(),
        shows,
        content: content.into_any_element(),
    }
}

struct Height {
    shows: u8,
    now: Moving,
    /// The height that the content takes by itself.
    full: Rc<Cell<Pixels>>,
    on_its_way: bool,
}

impl Height {
    /// The height of this frame, while it is not the one of the content.
    fn frame(&mut self, shows: u8, window: &Window, cx: &App) -> Option<f32> {
        let full = f32::from(self.full.get());
        if self.shows != shows {
            // The new content is measured in this frame.
            self.shows = shows;
            self.on_its_way = !cx.reduce_motion();
            ask_frame(window);
            return self.on_its_way.then_some(self.now.value());
        }
        self.now.to(full);
        if !self.on_its_way {
            self.now.finish();
            return None;
        }
        let height = self.now.frame(window, cx);
        self.on_its_way = !self.now.rests();
        self.on_its_way.then_some(height)
    }
}

impl RenderOnce for Swap {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = |part: &'static str| ElementId::from((self.id.clone(), part));
        let shown = moving::entrance(id("shown"), &self.shows, false, window, cx).opacity();
        let height = window.use_keyed_state(id("height"), cx, |_, _| Height {
            shows: self.shows,
            now: Moving::new(0.0, motion::PAGE, 0.5),
            full: Rc::default(),
            on_its_way: false,
        });
        let (now, full) = height.update(cx, |height, cx| {
            let now = height.frame(self.shows, window, cx);
            (now, height.full.clone())
        });
        let measure = canvas(
            move |bounds, _, _| full.set(bounds.size.height),
            |_, (), _, _| {},
        );
        let inside = div()
            .w_full()
            .opacity(shown)
            .child(self.content)
            .child(measure.absolute().inset_0().size_full());
        match now {
            Some(height) => div()
                .relative()
                .w_full()
                .h(px(height.round()))
                .overflow_hidden()
                .child(inside.absolute().top_0().left_0()),
            None => div().w_full().child(inside.relative()),
        }
    }
}
