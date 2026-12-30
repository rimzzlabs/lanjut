//! One sample of the gallery at full size, in a dialog.

use std::sync::Arc;

use gpui::{
    AppContext as _, Context, Entity, InteractiveElement as _, IntoElement, ParentElement as _,
    Render, ScrollHandle, StatefulInteractiveElement as _, Styled as _, Task, WeakEntity, Window,
    div, px,
};
use gpui_component::{
    ActiveTheme as _, WindowExt as _, h_flex,
    scroll::{ScrollableElement as _, ScrollbarAxis},
    v_flex,
};
use lanjut_core::guide::{Part, Sample};
use lanjut_core::layout::pages_on_screen;
use lanjut_core::model;
use lanjut_core::scene::Scene;
use lanjut_core::templates::Template;

use super::{GuideEvent, GuideView};
use crate::ui::{self, Look};
use crate::{copy, faces, icons, preview, theme};

pub struct SampleView {
    guide: WeakEntity<GuideView>,
    template: Template,
    description: String,
    label: String,
    pages: Vec<Arc<Scene>>,
    scroll: ScrollHandle,
    paging: Option<Task<()>>,
}

impl SampleView {
    fn new(
        guide: WeakEntity<GuideView>,
        template: Template,
        description: String,
        label: String,
        cx: &mut Context<Self>,
    ) -> Self {
        let resume = model::sample(copy::language(), "");
        let paging = cx.spawn(async move |this, cx| {
            let scenes = cx
                .background_spawn(async move { pages_on_screen(&resume, template) })
                .await;
            this.update(cx, |this: &mut Self, cx| {
                faces::load(&scenes, cx);
                this.pages = scenes.into_iter().map(Arc::new).collect();
                this.paging = None;
                cx.notify();
            })
            .ok();
        });
        Self {
            guide,
            template,
            description,
            label,
            pages: Vec::new(),
            scroll: ScrollHandle::new(),
            paging: Some(paging),
        }
    }

    pub fn is_drawn(&self) -> bool {
        self.paging.is_none()
    }

    pub fn page_count(&self) -> usize {
        self.pages.len()
    }
}

impl Render for SampleView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let height = (window.viewport_size().height - px(320.0)).max(px(200.0));
        let pages = div()
            .relative()
            .w_full()
            .h(height)
            .rounded(px(ui::RADIUS_LG))
            .bg(cx.theme().muted.opacity(0.5))
            .child(
                div()
                    .id("sample-pages")
                    .size_full()
                    .overflow_y_scroll()
                    .track_scroll(&self.scroll)
                    .child(div().p(px(24.0)).child(preview::sheets(&self.pages, cx))),
            )
            .scrollbar(&self.scroll, ScrollbarAxis::Vertical);
        let template = self.template;
        let use_it = ui::button("use-sample", Look::Primary, cx)
            .accessibility_label(self.label.clone())
            .child(
                ui::content()
                    .child(self.label.clone())
                    .child(icons::icon("arrow-right").text_color(gpui::white())),
            )
            .on_click(cx.listener(move |this, _, window, cx| {
                window.close_dialog(cx);
                this.guide
                    .update(cx, |_, cx| cx.emit(GuideEvent::Templates(Some(template))))
                    .ok();
            }));
        v_flex()
            .w_full()
            .gap(px(16.0))
            .child(ui::hint(self.description.clone(), cx))
            .child(pages)
            .child(h_flex().justify_end().child(use_it))
    }
}

impl GuideView {
    pub(super) fn show_sample(
        &mut self,
        sample: &Sample,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(template) = Template::parse(&sample.id) else {
            return;
        };
        let guide = cx.weak_entity();
        let (description, label) = (sample.description.clone(), self.words.sample_use.clone());
        let view = cx.new(|cx| SampleView::new(guide, template, description, label, cx));
        self.sample = Some(view.clone());
        window.open_dialog(cx, move |dialog, _, cx| {
            dialog
                .w(px(720.0))
                .bg(theme::card(cx))
                .title(template.name())
                .child(view.clone())
        });
    }

    /// Opens the first sample of the gallery of the guide that is open.
    pub fn show_first_sample(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let guide = self.open.map(|at| self.guides[at].clone());
        let samples = guide.iter().flat_map(|guide| &guide.parts);
        let mut first = samples.filter_map(|part| match part {
            Part::Samples(samples) => samples.first().cloned(),
            _ => None,
        });
        if let Some(sample) = first.next() {
            self.show_sample(&sample, window, cx);
        }
    }

    pub fn sample(&self) -> Option<Entity<SampleView>> {
        self.sample.clone()
    }
}
