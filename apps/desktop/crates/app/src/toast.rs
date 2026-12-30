//! A short message in the corner, with the measures of the web app.

use gpui::{App, FontWeight, ParentElement as _, SharedString, Styled as _, Window, div, px};
use gpui_component::{
    ActiveTheme as _, Icon, WindowExt as _,
    button::{Button, ButtonCustomVariant, ButtonVariants as _},
    notification::Notification,
};

use crate::word::Word;
use crate::{icons, theme, ui};

pub fn show(note: Notification, window: &mut Window, cx: &mut App) {
    let note = note
        .px(px(16.0))
        .py(px(18.0))
        // The library puts 12 px after its button.
        .pr(px(4.0))
        .font_weight(FontWeight::MEDIUM)
        .gap(px(6.0))
        .rounded(px(ui::RADIUS_LG))
        .bg(theme::card(cx))
        .text_color(cx.theme().foreground)
        .shadow(vec![ui::shadow(4.0, 12.0, 0.0, 0.1)]);
    window.push_notification(note, cx);
}

/// The mark of a note is in the color of its text, as on the web.
fn marked(note: Notification, icon: &str) -> Notification {
    note.icon(Icon::empty().path(icons::path(icon)))
}

pub fn success(text: impl Into<SharedString>) -> Notification {
    marked(Notification::success(text.into()), "check-circle")
}

pub fn info(text: impl Into<SharedString>) -> Notification {
    marked(Notification::info(text.into()), "info")
}

pub fn warning(text: impl Into<SharedString>) -> Notification {
    marked(Notification::warning(text.into()), "warning")
}

pub fn error(text: impl Into<SharedString>) -> Notification {
    marked(Notification::error(text.into()), "x-circle")
}

/// The small dark button at the end of a note.
pub fn action(id: &'static str, label: Word, cx: &App) -> Button {
    let (ground, ink) = (cx.theme().foreground, cx.theme().background);
    let look = ButtonCustomVariant::new(cx)
        .color(ground)
        .foreground(ink)
        .hover(ground.opacity(0.9))
        .hover_foreground(ink)
        .active(ground.opacity(0.9));
    Button::new(id)
        .custom(look)
        // The library shows a custom color at a fifth of its strength.
        .bg(ground)
        .accessibility_label(label)
        .h(px(24.0))
        .px(px(8.0))
        .rounded(px(4.0))
        .child(
            div()
                .text_size(px(12.0))
                .line_height(px(18.0))
                .font_weight(FontWeight::MEDIUM)
                .child(label),
        )
}
