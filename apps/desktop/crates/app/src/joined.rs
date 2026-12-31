//! A row of joined buttons of which one is on: `ToggleGroup` of the web.

use std::rc::Rc;

use gpui::{App, Div, ParentElement as _, Styled as _, Window, prelude::FluentBuilder as _, px};
use gpui_component::{ActiveTheme as _, h_flex};

use crate::theme;
use crate::ui::{self, Look};
use crate::word::Word;

/// It is as wide as its place.
pub fn joined(
    id: &'static str,
    labels: &[Word],
    chosen: usize,
    pick: impl Fn(usize, &mut Window, &mut App) + 'static,
    cx: &App,
) -> Div {
    let pick = Rc::new(pick);
    let count = labels.len();
    let line = theme::extra(cx).outline_border;
    h_flex()
        .w_full()
        .h(px(36.0))
        .rounded(px(ui::RADIUS_MD))
        .border_1()
        .border_color(line)
        .overflow_hidden()
        .children(labels.iter().enumerate().map(|(index, label)| {
            let (on, pick) = (index == chosen, pick.clone());
            ui::plain((id, index), Look::Ghost, *label, cx)
                .flex_1()
                .h_full()
                .rounded_none()
                // The row does not clip to its corners, so its ends round too.
                .when(index == 0, |this| this.rounded_l(px(ui::RADIUS_MD - 1.0)))
                .when(index + 1 == count, |this| {
                    this.rounded_r(px(ui::RADIUS_MD - 1.0))
                })
                .toggled(on)
                .over(cx.theme().muted)
                .when(index > 0, |this| this.border_l_1().border_color(line))
                .when(on, |this| this.bg(cx.theme().muted))
                .on_click(move |_, window, cx| pick(index, window, cx))
        }))
}
