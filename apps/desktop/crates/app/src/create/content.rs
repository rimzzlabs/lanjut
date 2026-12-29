//! The step that asks what fills the new résumé.

use super::*;

impl CreateSheet {
    pub(super) fn start_card(
        &self,
        start: Start,
        icon: &str,
        label: &'static str,
        hint: &'static str,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let on = start == self.start;
        let theme = cx.theme();
        let (line, fill, ink) = if on {
            (
                theme.primary.opacity(0.3),
                theme.primary.opacity(0.1),
                theme.link,
            )
        } else {
            (
                theme.border,
                theme.muted.opacity(0.6),
                theme.muted_foreground,
            )
        };
        ui::button(label, Look::Link, cx)
            .h_auto()
            .w_full()
            .p(px(12.0))
            .gap(px(12.0))
            .justify_start()
            .rounded(px(ui::RADIUS_XL))
            .border_1()
            .border_color(if on {
                cx.theme().primary
            } else {
                cx.theme().border
            })
            .when(on, |this| this.shadow(vec![ui::ring(cx.theme().primary)]))
            .bg(theme::card(cx))
            .text_color(cx.theme().foreground)
            .accessibility_label(label)
            .toggled(on)
            .child(
                ui::content()
                    .w_full()
                    .gap(px(12.0))
                    .child(
                        h_flex()
                            .size(px(40.0))
                            .flex_none()
                            .justify_center()
                            .rounded(px(ui::RADIUS_MD))
                            .border_1()
                            .border_color(line)
                            .bg(fill)
                            .child(icons::icon(icon).size(px(20.0)).text_color(ink)),
                    )
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w_0()
                            .items_start()
                            .gap(px(2.0))
                            .child(label)
                            .child(ui::muted(hint, 12.0, cx).font_weight(FontWeight::NORMAL)),
                    )
                    .when(on, |this| {
                        this.child(icons::icon("check-bold").text_color(cx.theme().link))
                    }),
            )
            .on_click(cx.listener(move |this, _, _, cx| this.pick(start, cx)))
    }

    pub(super) fn drop_zone(&self, cx: &mut Context<Self>) -> AnyElement {
        if let Some(imported) = &self.imported {
            return h_flex()
                .p(px(12.0))
                .gap(px(12.0))
                .rounded(px(ui::RADIUS_XL))
                .border_1()
                .border_color(cx.theme().border)
                .child(icons::icon("file-text").text_color(cx.theme().link))
                .child(
                    v_flex()
                        .flex_1()
                        .min_w_0()
                        .child(
                            div()
                                .truncate()
                                .text_size(px(14.0))
                                .child(imported.name.clone()),
                        )
                        .child(ui::muted(text::READY, 12.0, cx)),
                )
                .child(
                    ui::icon_button("remove-file", "x", text::REMOVE, 32.0, cx).on_click(
                        cx.listener(|this, _, _, cx| {
                            this.imported = None;
                            this.draw_tiles(cx);
                            this.draw(cx);
                        }),
                    ),
                )
                .into_any_element();
        }
        ui::button("browse", Look::Ghost, cx)
            .w_full()
            .h(px(140.0))
            .rounded(px(ui::RADIUS_XL))
            .border_1()
            .border_dashed()
            .border_color(cx.theme().input)
            .accessibility_label(text::DROP)
            .child(
                v_flex()
                    .items_center()
                    .gap(px(8.0))
                    .child(
                        icons::icon("upload-simple")
                            .size(px(24.0))
                            .text_color(cx.theme().muted_foreground),
                    )
                    .child(ui::content().child(text::DROP))
                    .child(ui::muted(text::DROP_HINT, 12.0, cx).font_weight(FontWeight::NORMAL)),
            )
            .on_click(cx.listener(|this, _, window, cx| this.browse(window, cx)))
            .into_any_element()
    }

    pub(super) fn profile_note(&self, cx: &App) -> Div {
        let name = self
            .profile
            .as_ref()
            .map(Profile::display_name)
            .filter(|name| !name.is_empty())
            .unwrap_or_else(|| copy::shell::GUEST.into());
        let fills = self.start != Start::Import
            && self
                .profile
                .as_ref()
                .is_some_and(|profile| !profile.is_empty());
        let end = if fills { text::PROFILE_FILLS } else { "" };
        let start = text::PROFILE.len();
        let bold = gpui::HighlightStyle {
            color: Some(cx.theme().foreground),
            font_weight: Some(FontWeight::MEDIUM),
            ..gpui::HighlightStyle::default()
        };
        let note =
            gpui::StyledText::new(format!("{}{name}{end}.", text::PROFILE).replace("..", "."))
                .with_highlights([(start..start + name.len(), bold)]);
        h_flex()
            .items_start()
            .gap(px(10.0))
            .px(px(16.0))
            .py(px(12.0))
            .rounded(px(ui::RADIUS_LG))
            .border_1()
            .border_color(cx.theme().border)
            .child(
                icons::icon("user-circle")
                    .mt(px(3.0))
                    .text_color(cx.theme().foreground),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .text_size(px(14.0))
                    .line_height(px(22.0))
                    .text_color(cx.theme().muted_foreground)
                    .child(note),
            )
    }

    pub(super) fn content_step(&self, cx: &mut Context<Self>) -> Div {
        let cards = [
            (Start::Sample, "file-text", text::SAMPLE, text::SAMPLE_HINT),
            (Start::Blank, "file-dashed", text::BLANK, text::BLANK_HINT),
            (
                Start::Import,
                "file-arrow-up",
                text::IMPORT,
                text::IMPORT_HINT,
            ),
        ];
        let cards: Vec<_> = cards
            .into_iter()
            .map(|(start, icon, label, hint)| self.start_card(start, icon, label, hint, cx))
            .collect();
        v_flex()
            .gap(px(16.0))
            .child(Self::heading(text::CONTENT_TITLE, text::CONTENT_HINT, cx))
            .child(v_flex().gap(px(8.0)).children(cards))
            .when(self.start == Start::Import, |this| {
                this.child(self.drop_zone(cx))
                    .when_some(self.error.clone(), |this, error| {
                        this.child(Alert::error("import-error", error).title(copy::import::FAILED))
                    })
            })
            .child(self.profile_note(cx))
    }
}
