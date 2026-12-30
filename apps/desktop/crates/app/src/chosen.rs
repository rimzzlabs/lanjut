//! The frame of a card that is chosen: 2 px of blue over its line.

use gpui::{
    App, Div, IntoElement, ParentElement as _, Styled as _, div, prelude::FluentBuilder as _, px,
};
use gpui_component::ActiveTheme as _;

/// A card with the frame over it, not a shadow under it. In a sheet that
/// fades, a shadow shows blue through the whole card.
pub fn chosen(card: impl IntoElement, on: bool, radius: f32, cx: &App) -> Div {
    // The ring of the web: 1 px outside the line of the card.
    const OUT: f32 = 1.0;
    div().relative().w_full().child(card).when(on, |this| {
        this.child(
            div()
                .absolute()
                .inset(px(-OUT))
                .rounded(px(radius + OUT))
                .border_2()
                .border_color(cx.theme().primary),
        )
    })
}
