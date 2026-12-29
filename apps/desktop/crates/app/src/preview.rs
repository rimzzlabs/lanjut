//! The live A4 pages on their desk.

use std::sync::Arc;

use gpui::{
    Context, InteractiveElement as _, IntoElement, ParentElement as _, Render, ScrollHandle,
    StatefulInteractiveElement as _, Styled as _, Window, div, prelude::FluentBuilder as _, px,
};
use gpui_component::{
    ActiveTheme as _,
    alert::Alert,
    scroll::{ScrollableElement as _, ScrollbarAxis},
    v_flex,
};
use lanjut_core::layout::{PAGE_WIDTH, Template, pages};
use lanjut_core::model::Resume;
use lanjut_core::scene::Scene;

use crate::{copy, faces, page, ui};

pub struct Preview {
    pages: Vec<Arc<Scene>>,
    /// The template of the résumé when this app cannot draw it.
    other_template: Option<String>,
    scroll: ScrollHandle,
}

impl Preview {
    pub fn new(resume: &Resume, cx: &mut Context<Self>) -> Self {
        let mut preview = Self {
            pages: Vec::new(),
            other_template: None,
            scroll: ScrollHandle::new(),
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

    pub fn scroll_to_top(&self) {
        self.scroll.set_offset(gpui::Point::default());
    }

    pub fn page_count(&self) -> usize {
        self.pages.len()
    }
}

impl Render for Preview {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let count = self.pages.len();
        // The paper is always light, so the counter keeps its light ink.
        let ink = gpui::rgb(0x52_52_52);
        let sheets = self.pages.iter().enumerate().map(|(index, scene)| {
            div()
                .relative()
                .w_full()
                .rounded(px(4.0))
                .overflow_hidden()
                .border_1()
                .border_color(cx.theme().border)
                .shadow(vec![
                    ui::shadow(1.0, 3.0, 0.0, 0.1),
                    ui::shadow(1.0, 2.0, -1.0, 0.1),
                ])
                .child(page::page(scene.clone(), cx).rounded(px(3.0)))
                .child(
                    div()
                        .absolute()
                        .bottom(px(15.0))
                        .right(px(15.0))
                        .text_size(px(10.4))
                        .text_color(ink)
                        .child(format!("{}/{count}", index + 1)),
                )
        });
        let column = v_flex()
            .w_full()
            .max_w(px(PAGE_WIDTH))
            .mx_auto()
            .gap(px(23.0))
            .when_some(self.other_template.as_ref(), |this, id| {
                this.child(Alert::warning(
                    "other-template",
                    copy::editor::other_template(id),
                ))
            })
            .children(sheets);
        div()
            .relative()
            .size_full()
            .child(
                div()
                    .id("desk")
                    .size_full()
                    .overflow_y_scroll()
                    .track_scroll(&self.scroll)
                    .child(
                        div()
                            .w_full()
                            .px(px(24.0))
                            .pt(px(32.0))
                            .pb(px(96.0))
                            .child(column),
                    ),
            )
            .scrollbar(&self.scroll, ScrollbarAxis::Vertical)
    }
}
