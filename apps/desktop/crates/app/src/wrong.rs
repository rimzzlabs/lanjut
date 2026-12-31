//! What is wrong with a field, under it. The line opens when there is
//! something to say and closes when it is right again, so that what is below
//! moves along and never jumps.

use gpui::{
    App, Div, ElementId, IntoElement, ParentElement as _, RenderOnce, SharedString, Styled, Window,
    div, px,
};

use gpui_component::ActiveTheme as _;
use gpui_component::input::{Input, Textarea};

use crate::fold::fold;
use crate::{theme, ui};

/// A text field with the red frame of the web while its value is wrong, with
/// or without the focus.
pub trait Framed: Styled + IntoElement {
    /// Without the blue frame that the field draws for the focus.
    fn plain(self) -> Self;

    fn framed(self, is_wrong: bool, cx: &App) -> Div {
        const RING: f32 = 3.0;
        let place = div().relative().w_full();
        if !is_wrong {
            return place.child(self.border_color(cx.theme().input));
        }
        let (line, ring) = if theme::extra(cx).dark {
            (0.5, 0.4)
        } else {
            (1.0, 0.2)
        };
        let danger = cx.theme().danger;
        // Not a shadow, which would show through the ground of the field.
        let ring = div()
            .absolute()
            .inset(px(-RING))
            .rounded(px(ui::RADIUS_MD + RING))
            .border_3()
            .border_color(danger.opacity(ring));
        place
            .child(self.plain().border_color(danger.opacity(line)))
            .child(ring)
    }
}

impl Framed for Input {
    fn plain(self) -> Self {
        self.focus_bordered(false)
    }
}

impl Framed for Textarea {
    fn plain(self) -> Self {
        // It has no switch for the frame alone.
        self.bordered(false).border_1()
    }
}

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
