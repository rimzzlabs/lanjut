//! The mark of the keyboard focus as a line around a control. GPUI fills the
//! whole box of a shadow, so [`focus_ring`] shows through a control that has
//! no ground of its own. A line never does.

use gpui::{
    App, BoxShadow, Div, InteractiveElement as _, IntoElement, ParentElement as _, RenderOnce,
    Stateful, Styled as _, Window, div, prelude::FluentBuilder as _, px,
};
use gpui_component::ActiveTheme as _;

use crate::tile;

/// The 3px ring around a control that has the focus and a ground of its own.
pub fn focus_ring(cx: &App) -> Vec<BoxShadow> {
    vec![super::wide_ring(cx.theme().ring.opacity(0.5), 3.0)]
}

/// Each with the radius of its control, as its web class draws it.
#[derive(Clone, Copy)]
pub enum Line {
    /// A soft line of 3px.
    Soft(f32),
    /// A soft line of 3px around a blue edge.
    Edged(f32),
    /// A full line of 2px around a control.
    Full(f32),
    /// A full line, 4px out from the paper of a tile and not around its name.
    Paper,
}

/// The line, over a control that is `relative` and has the focus.
pub fn line(shape: Line, cx: &App) -> Div {
    let ink = cx.theme().ring;
    let around = |out: f32| {
        div()
            .absolute()
            .top(px(-out))
            .bottom(px(-out))
            .left(px(-out))
            .right(px(-out))
    };
    match shape {
        Line::Soft(radius) => around(3.0)
            .rounded(px(radius + 3.0))
            .border(px(3.0))
            .border_color(ink.opacity(0.5)),
        Line::Edged(radius) => line(Line::Soft(radius), cx).child(
            div()
                .size_full()
                .rounded(px(radius))
                .border_1()
                .border_color(ink),
        ),
        Line::Full(radius) => around(2.0)
            .rounded(px(radius + 2.0))
            .border_2()
            .border_color(ink),
        Line::Paper => around(6.0)
            .bottom(px(tile::UNDER_PAPER - 6.0))
            .rounded(px(tile::CORNER + 5.0))
            .border_2()
            .border_color(ink),
    }
}

/// A stop of Tab that shows the line while it has the focus from a key.
#[derive(IntoElement)]
pub struct Outlined {
    body: Stateful<Div>,
    line: Line,
}

pub fn outlined(body: Stateful<Div>, line: Line) -> Outlined {
    Outlined { body, line }
}

impl RenderOnce for Outlined {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let focus = gpui::Element::id(&self.body).map(|id| {
            let key = (id, "outline");
            let own = window.use_keyed_state(key, cx, |_, cx| cx.focus_handle().tab_stop(true));
            own.read(cx).clone()
        });
        let is_marked = window.last_input_was_keyboard()
            && focus.as_ref().is_some_and(|focus| focus.is_focused(window));
        self.body
            .relative()
            .when_some(focus, |this, focus| this.track_focus(&focus))
            .when(is_marked, |this| this.child(line(self.line, cx)))
    }
}
