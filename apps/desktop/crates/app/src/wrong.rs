//! What is wrong with a field, under it. The line opens when there is
//! something to say and closes when it is right again, so that what is below
//! moves along and never jumps.

use gpui::{
    App, ElementId, IntoElement, ParentElement as _, RenderOnce, SharedString, Styled as _, Window,
    div, px,
};

use crate::fold::fold;
use crate::ui;

#[derive(IntoElement)]
pub struct Wrong {
    id: ElementId,
    says: Option<SharedString>,
    gap: f32,
}

/// `gap` is the one of the column that it is in. A line that is closed takes
/// no room of it.
pub fn wrong(id: impl Into<ElementId>, says: Option<impl Into<SharedString>>, gap: f32) -> Wrong {
    Wrong {
        id: id.into(),
        says: says.map(Into::into),
        gap,
    }
}

impl RenderOnce for Wrong {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = |part: &'static str| ElementId::from((self.id.clone(), part));
        let last = window.use_keyed_state(id("words"), cx, |_, _| SharedString::default());
        let is_open = self.says.is_some();
        let line = fold(id("fold"), is_open, false, window, cx);
        // What closes keeps its words until it is closed.
        let says = self.says.unwrap_or_else(|| last.read(cx).clone());
        last.update(cx, |last, _| *last = says.clone());
        let share = line.share();
        let place = div().w_full().mt(px((share - 1.0) * self.gap));
        if line.shows() {
            let words = ui::error(says, cx).opacity(share);
            place.child(line.content(words.into_any_element()))
        } else {
            place
        }
    }
}
