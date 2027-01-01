//! The Layout tab: the résumé in each template.

use std::sync::Arc;

use gpui::{
    AppContext as _, Context, Corners, InteractiveElement as _, IntoElement, ParentElement as _,
    StatefulInteractiveElement as _, Styled as _, div, prelude::FluentBuilder as _, px,
};
use gpui_component::{ActiveTheme as _, h_flex, v_flex};
use lanjut_core::layout::thumbnail;
use lanjut_core::model::{Resume, sample};
use lanjut_core::templates::Template;

use super::Editor;
use crate::sheet::sheet;
use crate::{copy, icons, page, ui};

/// A résumé without content makes every tile look the same, so the sample
/// stands in for it.
fn shown(resume: &Resume) -> Resume {
    if page::has_content(resume) {
        resume.clone()
    } else {
        sample(&resume.language, "")
    }
}

impl Editor {
    /// Lays the tiles out one after the other, away from the window's thread.
    fn draw_looks(&mut self, cx: &mut Context<Self>) {
        if !std::mem::take(&mut self.looks_old) {
            return;
        }
        let resume = Arc::new(shown(self.session.resume()));
        self.looks.resize(Template::ALL.len(), None);
        self.looks_task = Some(cx.spawn(async move |this, cx| {
            for (index, template) in Template::ALL.into_iter().enumerate() {
                let resume = resume.clone();
                let first = cx
                    .background_spawn(async move { thumbnail(&resume, template) })
                    .await;
                let shown = this.update(cx, |this, cx| {
                    if let Some(look) = this.looks.get_mut(index) {
                        *look = Some(Arc::new(first));
                    }
                    cx.notify();
                });
                if shown.is_err() {
                    return;
                }
            }
            this.update(cx, |this, _| this.looks_task = None).ok();
        }));
    }

    pub(super) fn layout_tab(&mut self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        self.draw_looks(cx);
        let current = Template::parse(&self.resume().template_id);
        let looks = self.looks.clone();
        let blue = cx.theme().primary;
        let top = Corners {
            top_left: px(ui::RADIUS_LG),
            top_right: px(ui::RADIUS_LG),
            ..Corners::default()
        };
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
                    .focus_visible(|this| {
                        this.border_color(if on { blue } else { cx.theme().ring })
                            .shadow(ui::outline::focus_ring(cx))
                    })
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
                                ui::paper(sheet(look, top, cx))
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
