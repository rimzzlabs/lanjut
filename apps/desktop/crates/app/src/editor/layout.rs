//! The Layout tab: the résumé in each template.

use std::sync::Arc;

use gpui::{
    Context, InteractiveElement as _, IntoElement, ParentElement as _,
    StatefulInteractiveElement as _, Styled as _, div, prelude::FluentBuilder as _, px,
};
use gpui_component::{ActiveTheme as _, h_flex, v_flex};
use lanjut_core::export_text::to_text;
use lanjut_core::layout::{Template, pages};
use lanjut_core::model::{Resume, sample};

use super::Editor;
use crate::{copy, faces, icons, page, ui};

/// A résumé without content makes every tile look the same, so the sample
/// stands in for it.
fn shown(resume: &Resume) -> Resume {
    let mut body = resume.clone();
    body.header = lanjut_core::model::Header::default();
    let has_content = !to_text(&body).trim().is_empty();
    if has_content {
        resume.clone()
    } else {
        sample(&resume.language, "")
    }
}

impl Editor {
    fn draw_looks(&mut self, cx: &mut Context<Self>) {
        if !self.looks.is_empty() {
            return;
        }
        let resume = shown(self.session.resume());
        self.looks = Template::ALL
            .into_iter()
            .map(|template| {
                let first = pages(&resume, template).into_iter().next();
                let first = first.unwrap_or_default();
                faces::load([&first], cx);
                Arc::new(first)
            })
            .collect();
    }

    pub(super) fn layout_tab(&mut self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        self.draw_looks(cx);
        let current = Template::parse(&self.resume().template_id);
        let looks = self.looks.clone();
        let blue = cx.theme().primary;
        let cards = Template::ALL
            .into_iter()
            .zip(looks)
            .map(|(template, look)| {
                let on = current == Some(template);
                v_flex()
                    .id(template.id())
                    .role(gpui::Role::RadioButton)
                    .aria_label(template.name())
                    .aria_selected(on)
                    .tab_index(0)
                    .rounded(px(ui::RADIUS_XL))
                    .overflow_hidden()
                    .bg(cx.theme().background)
                    .border_1()
                    .border_color(if on { blue } else { cx.theme().border })
                    .when(on, |this| this.shadow(vec![ui::ring(blue)]))
                    .focus_visible(|this| this.shadow(ui::focus_ring(cx)))
                    .cursor_pointer()
                    .child(
                        div()
                            .w_full()
                            .aspect_square()
                            .rounded_t(px(ui::RADIUS_XL - 1.0))
                            .px(px(8.0))
                            .pt(px(8.0))
                            .overflow_hidden()
                            .border_b_1()
                            .border_color(cx.theme().border)
                            .bg(cx.theme().muted.opacity(0.5))
                            .child(
                                ui::paper(page::page(look, cx).rounded_t(px(ui::RADIUS_LG)))
                                    .rounded_t(px(ui::RADIUS_LG))
                                    .rounded_b(px(0.0)),
                            ),
                    )
                    .child(
                        div().px(px(12.0)).py(px(8.0)).child(
                            ui::muted(copy::templates::description(template.id()), 12.0, cx)
                                .line_clamp(2)
                                .text_ellipsis(),
                        ),
                    )
                    .child(
                        h_flex()
                            .px(px(12.0))
                            .pt(px(4.0))
                            .pb(px(8.0))
                            .justify_between()
                            .child(ui::label(template.name()))
                            .when(on, |this| {
                                this.child(
                                    icons::icon("check")
                                        .size(px(14.0))
                                        .text_color(cx.theme().link),
                                )
                            }),
                    )
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.change(window, cx, |resume| {
                            resume.template_id = template.id().into();
                        });
                    }))
            });
        div()
            .grid()
            .grid_cols(2)
            .gap(px(12.0))
            .w_full()
            .p(px(16.0))
            .children(cards)
    }
}
