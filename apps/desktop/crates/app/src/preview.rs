//! The live A4 pages beside the form.

use std::sync::Arc;

use gpui::{
    Context, IntoElement, ParentElement as _, Render, Styled as _, Window, div,
    prelude::FluentBuilder as _, px,
};
use gpui_component::{ActiveTheme as _, alert::Alert, scroll::ScrollableElement as _, v_flex};
use lanjut_core::layout::{PAGE_WIDTH, Template, pages};
use lanjut_core::model::Resume;
use lanjut_core::scene::Scene;

use crate::{copy, faces, page};

const GAP: f32 = 24.0;

pub struct Preview {
    pages: Vec<Arc<Scene>>,
    /// The template of the résumé when this app cannot draw it.
    other_template: Option<String>,
}

impl Preview {
    pub fn new(resume: &Resume, cx: &mut Context<Self>) -> Self {
        let mut preview = Self {
            pages: Vec::new(),
            other_template: None,
        };
        preview.show(resume, cx);
        preview
    }

    pub fn show(&mut self, resume: &Resume, cx: &mut Context<Self>) {
        let scenes = pages(resume, Template::of(resume));
        faces::load(&scenes, cx);
        self.pages = scenes.into_iter().map(Arc::new).collect();
        self.other_template = Template::parse(&resume.template_id)
            .is_none()
            .then(|| resume.template_id.clone());
        cx.notify();
    }

    pub fn page_count(&self) -> usize {
        self.pages.len()
    }
}

impl Render for Preview {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let count = self.pages.len();
        let sheets = self.pages.iter().enumerate().map(|(index, scene)| {
            v_flex()
                .w_full()
                .gap_2()
                .child(
                    div()
                        .w_full()
                        .border_1()
                        .border_color(cx.theme().border)
                        .child(page::page(scene.clone())),
                )
                .child(
                    div()
                        .w_full()
                        .text_center()
                        .text_xs()
                        .text_color(cx.theme().muted_foreground)
                        .child(copy::editor::page(index + 1, count)),
                )
        });
        let column = v_flex()
            .w_full()
            .max_w(px(PAGE_WIDTH + 2.0 * GAP))
            .mx_auto()
            .p(px(GAP))
            .gap(px(GAP))
            .when_some(self.other_template.as_ref(), |this, id| {
                this.child(Alert::warning(
                    "other-template",
                    copy::editor::other_template(id),
                ))
            })
            .children(sheets);
        div()
            .size_full()
            .bg(cx.theme().muted)
            .child(div().size_full().child(column).overflow_y_scrollbar())
    }
}
