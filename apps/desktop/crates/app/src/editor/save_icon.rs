//! The icon of a tab. For the open résumé it says how its save goes: a spinner
//! until the write lands, then a check for a moment, or a warning.

use gpui::{
    App, IntoElement, ParentElement as _, RenderOnce, Styled as _, Transformation, Window, div, px,
    size,
};
use gpui_component::{ActiveTheme as _, spinner::Spinner};

use crate::{icons, motion, moving};

#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub enum Sign {
    /// A tab that is not on the screen.
    Quiet,
    Rest,
    Saves,
    Landed,
    Failed,
}

#[derive(IntoElement)]
pub struct SaveIcon {
    pub sign: Sign,
}

impl RenderOnce for SaveIcon {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        // Another tab in front is no news of a save.
        let news = match self.sign {
            Sign::Quiet => Sign::Rest,
            sign => sign,
        };
        let shown = moving::entrance("save-icon", &news, false, window, cx);
        let theme = cx.theme();
        let (name, ink) = match self.sign {
            // As the name beside it, which the pointer darkens.
            Sign::Quiet => ("file-text", window.text_style().color),
            Sign::Landed => ("check-bold", theme.foreground),
            Sign::Failed => ("warning-fill", theme.danger),
            Sign::Rest | Sign::Saves => ("file-text", theme.foreground),
        };
        let icon = if self.sign == Sign::Saves {
            Spinner::new()
                .color(theme.muted_foreground)
                .into_any_element()
        } else {
            // It grows into its place, as on the web.
            let grown = 1.0 - motion::distance(0.25, shown.share(), cx);
            icons::icon(name)
                .text_color(ink)
                .with_transformation(Transformation::scale(size(grown, grown)))
                .into_any_element()
        };
        div()
            .flex_none()
            .size(px(16.0))
            .opacity(shown.opacity())
            .child(icon)
    }
}
