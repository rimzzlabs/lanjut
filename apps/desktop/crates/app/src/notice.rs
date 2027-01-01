//! `Alert` of the web: a card with an icon, a title, and a quieter text. Only
//! an error has a color, so the text of a warning stays easy to read.

use gpui::{
    AnyElement, App, ElementId, FontWeight, InteractiveElement as _, IntoElement,
    ParentElement as _, RenderOnce, SharedString, StatefulInteractiveElement as _, Styled as _,
    Window, div, prelude::FluentBuilder as _, px,
};
use gpui_component::{ActiveTheme as _, h_flex, v_flex};

use crate::editor::code::MONO;
use crate::{icons, theme, ui};

#[derive(IntoElement)]
pub struct Notice {
    id: ElementId,
    title: Option<SharedString>,
    body: SharedString,
    action: Option<AnyElement>,
    lines: Vec<Line>,
    is_error: bool,
    /// It changes while the person types, so it is not an alert.
    is_status: bool,
}

/// One of several problems: where it is, in the font of code, and what it is.
pub struct Line {
    pub place: Option<SharedString>,
    pub says: SharedString,
    pub is_code: bool,
}

impl Notice {
    fn new(id: impl Into<ElementId>, body: impl Into<SharedString>, is_error: bool) -> Self {
        Self {
            id: id.into(),
            title: None,
            body: body.into(),
            action: None,
            lines: Vec::new(),
            is_error,
            is_status: false,
        }
    }

    pub fn warning(id: impl Into<ElementId>, body: impl Into<SharedString>) -> Self {
        Self::new(id, body, false)
    }

    pub fn error(id: impl Into<ElementId>, body: impl Into<SharedString>) -> Self {
        Self::new(id, body, true)
    }

    /// A list of problems that follows what the person types.
    pub fn problems(id: impl Into<ElementId>, lines: Vec<Line>) -> Self {
        let said: Vec<_> = lines.iter().map(|line| line.says.to_string()).collect();
        let mut notice = Self::new(id, said.join(". "), true);
        notice.lines = lines;
        notice.is_status = true;
        notice
    }

    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// A button under the text.
    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.action = Some(action.into_any_element());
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
            .role(if self.is_status {
                gpui::Role::Status
            } else {
                gpui::Role::Alert
            })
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
            .child(
                icons::icon(if self.is_status {
                    "warning-circle"
                } else {
                    "warning"
                })
                .mt(px(2.0))
                .text_color(ink),
            )
            .child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .gap(px(2.0))
                    // The grid of the web keeps the gap to a second row.
                    .when(self.title.is_none(), |this| this.pb(px(2.0)))
                    .when_some(self.title, |this, title| {
                        this.child(
                            div()
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(ink)
                                .child(title),
                        )
                    })
                    .when(self.lines.is_empty(), |this| {
                        this.child(div().text_color(quiet).child(self.body))
                    })
                    .children(self.lines.into_iter().map(|line| {
                        let code = |text| {
                            div()
                                .font_family(MONO)
                                .text_size(px(12.0))
                                .line_height(px(20.0))
                                .child(text)
                        };
                        h_flex()
                            .w_full()
                            .items_start()
                            .text_color(quiet)
                            .children(line.place.map(|place| code(place).flex_none()))
                            .child(
                                if line.is_code {
                                    // The web's small text, with no other text beside it.
                                    code(line.says).line_height(px(16.0))
                                } else {
                                    div().child(line.says)
                                }
                                .flex_1()
                                .min_w_0(),
                            )
                    }))
                    .children(
                        self.action
                            .map(|action| h_flex().mt(px(10.0)).child(action)),
                    ),
            )
    }
}
