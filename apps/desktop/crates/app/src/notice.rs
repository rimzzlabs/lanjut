//! `Alert` of the web: a card with an icon, a title, and a quieter text. Only
//! an error has a color, so the text of a warning stays easy to read.

use gpui::{
    App, ElementId, FontWeight, InteractiveElement as _, IntoElement, ParentElement as _,
    RenderOnce, SharedString, StatefulInteractiveElement as _, Styled as _, Window, div,
    prelude::FluentBuilder as _, px,
};
use gpui_component::{ActiveTheme as _, h_flex, v_flex};

use crate::{icons, theme, ui};

#[derive(IntoElement)]
pub struct Notice {
    id: ElementId,
    title: Option<SharedString>,
    body: SharedString,
    is_error: bool,
}

impl Notice {
    fn new(id: impl Into<ElementId>, body: impl Into<SharedString>, is_error: bool) -> Self {
        Self {
            id: id.into(),
            title: None,
            body: body.into(),
            is_error,
        }
    }

    pub fn warning(id: impl Into<ElementId>, body: impl Into<SharedString>) -> Self {
        Self::new(id, body, false)
    }

    pub fn error(id: impl Into<ElementId>, body: impl Into<SharedString>) -> Self {
        Self::new(id, body, true)
    }

    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }
}

impl RenderOnce for Notice {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let (ink, quiet) = if self.is_error {
            (theme.danger, theme.danger.opacity(0.9))
        } else {
            (theme.foreground, theme.muted_foreground)
        };
        let label = match &self.title {
            Some(title) => format!("{title}. {}", self.body).into(),
            None => self.body.clone(),
        };
        h_flex()
            .id(self.id)
            .role(gpui::Role::Alert)
            .aria_label(label)
            .w_full()
            .items_start()
            .gap(px(10.0))
            .px(px(16.0))
            .py(px(12.0))
            .rounded(px(ui::RADIUS_LG))
            .border_1()
            .border_color(theme.border)
            .bg(theme::card(cx))
            .text_size(px(14.0))
            .line_height(px(20.0))
            .child(icons::icon("warning").mt(px(2.0)).text_color(ink))
            .child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .gap(px(2.0))
                    .when_some(self.title, |this, title| {
                        this.child(
                            div()
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(ink)
                                .child(title),
                        )
                    })
                    .child(div().text_color(quiet).child(self.body)),
            )
    }
}
