//! The buttons that open a list of choices, and the ground that they stand on.

use gpui::{
    App, ElementId, FontWeight, IntoElement, ParentElement as _, SharedString, Styled as _,
};

use super::{Control, Look, button, content, quiet_icon};
use crate::theme;

/// For a list on the tint of an open section. The light border is clear there
/// only around a white ground. The dark theme has one ground for every list.
pub fn raised(id: impl Into<ElementId>, cx: &App) -> Control {
    if theme::extra(cx).dark {
        sunken(id, cx)
    } else {
        button(id, Look::Outline, cx)
    }
}

pub fn sunken(id: impl Into<ElementId>, cx: &App) -> Control {
    let colors = theme::extra(cx);
    button(id, Look::Ghost, cx)
        .border_1()
        .border_color(colors.outline_border)
        .bg(colors.field)
}

/// The button of a list of choices on a ground that the caller picks.
pub fn select_on(
    ground: Control,
    label: impl Into<SharedString>,
    shown: impl IntoElement,
    cx: &App,
) -> Control {
    ground.accessibility_label(label).child(
        content()
            .w_full()
            .justify_between()
            .font_weight(FontWeight::NORMAL)
            .child(shown)
            .child(quiet_icon("caret-down", cx)),
    )
}
