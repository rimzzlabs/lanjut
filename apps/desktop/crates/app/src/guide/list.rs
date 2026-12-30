//! The list of guides: a card for each, with a picture beside its text.

use gpui::{
    AnyElement, Context, Div, FontWeight, InteractiveElement as _, IntoElement, ParentElement as _,
    SharedString, StatefulInteractiveElement as _, Styled as _, div, prelude::FluentBuilder as _,
    px, relative,
};
use gpui_component::{ActiveTheme as _, h_flex, v_flex};
use lanjut_core::guide::{AUTHOR, Cover, Guide};

use super::text::MONO;
use super::{GuideView, column};
use crate::sheet::sheet;
use crate::{icons, theme, ui};

const WIDTH: f32 = 1120.0;
/// Below this width the picture stands over the text.
const BESIDE: f32 = 768.0;

impl GuideView {
    fn cover(&self, guide: &Guide, cx: &Context<Self>) -> Div {
        let paper = match guide.cover {
            Cover::Page(id) => ui::paper(sheet(self.tiles.get(id).cloned(), px(3.0).into(), cx)),
            Cover::Text => div()
                .w_full()
                .h(px(480.0))
                .p(px(20.0))
                .rounded(px(ui::RADIUS_LG))
                .overflow_hidden()
                .bg(theme::card(cx))
                .border_1()
                .border_color(cx.theme().border)
                .font_family(MONO)
                .text_size(px(12.0))
                .line_height(relative(1.7))
                .child(self.cover.clone()),
        };
        div()
            .size_full()
            .overflow_hidden()
            .rounded_tl(px(ui::RADIUS_XL - 1.0))
            .map(|this| {
                if self.room >= BESIDE {
                    this.rounded_bl(px(ui::RADIUS_XL - 1.0))
                } else {
                    this.rounded_tr(px(ui::RADIUS_XL - 1.0))
                }
            })
            .bg(cx.theme().muted.opacity(0.5))
            .px(px(40.0))
            .pt(px(40.0))
            .child(paper)
    }

    fn card(&self, guide: &Guide, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let beside = self.room >= BESIDE;
        let slug = guide.slug.clone();
        let time = h_flex()
            .absolute()
            .top(px(16.0))
            .right(px(16.0))
            .px(px(10.0))
            .py(px(4.0))
            .gap(px(6.0))
            .rounded_full()
            .bg(cx.theme().background)
            .shadow(vec![ui::ring(cx.theme().border)])
            .text_size(px(12.0))
            .line_height(px(16.0))
            .font_weight(FontWeight::MEDIUM)
            .child(ui::plain_icon("clock", cx).size(px(14.0)))
            .child(self.words.reading_time(guide.minutes));
        let picture = div()
            .relative()
            .flex_none()
            .overflow_hidden()
            .border_color(cx.theme().border)
            .map(|this| {
                if beside {
                    this.w(relative(0.52)).h(px(384.0)).border_r_1()
                } else {
                    this.w_full().h(px(256.0)).border_b_1()
                }
            })
            .child(self.cover(guide, cx))
            .child(time);
        // The whole card is the button, so this only shows the way.
        let button = h_flex()
            .h(px(36.0))
            .px(px(12.0))
            .gap(px(8.0))
            .rounded(px(ui::RADIUS_MD))
            .border_1()
            .border_color(cx.theme().border)
            .text_size(px(14.0))
            .font_weight(FontWeight::MEDIUM)
            .child(self.words.read_guide.clone())
            .child(ui::plain_icon("arrow-right", cx));
        let words = v_flex()
            .flex_1()
            .min_w_0()
            .justify_center()
            .items_start()
            .p(px(if beside { 40.0 } else { 24.0 }))
            .child(ui::brand(guide.heading.clone(), 26.0).line_height(relative(1.25)))
            .child(
                ui::muted(guide.description.clone(), 16.0, cx)
                    .line_height(px(24.0))
                    .mt(px(16.0)),
            )
            .child(ui::muted(format!("{} · {}", AUTHOR.0, guide.date.1), 14.0, cx).mt(px(24.0)))
            .child(button.mt(px(24.0)));
        div()
            .id(SharedString::from(slug.clone()))
            .role(gpui::Role::Link)
            .aria_label(SharedString::from(guide.heading.clone()))
            .w_full()
            .flex()
            .when(!beside, |this| this.flex_col())
            .rounded(px(ui::RADIUS_XL))
            .overflow_hidden()
            .border_1()
            .border_color(cx.theme().border)
            .bg(theme::card(cx))
            .shadow(ui::shadow_xs())
            .cursor_pointer()
            .hover(|this| this.shadow(vec![ui::shadow(4.0, 6.0, -1.0, 0.1)]))
            .tab_index(0)
            .focus_visible(|this| this.shadow(ui::focus_ring(cx)))
            .on_click(cx.listener(move |this, _, _, cx| this.show(Some(&slug), None, cx)))
            .child(picture)
            .child(words)
    }

    pub(super) fn list(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let title = column(WIDTH, 40.0)
            .child(ui::brand(self.words.hub_title.clone(), 40.0).line_height(relative(1.1)))
            .child(
                ui::muted(self.words.hub_description.clone(), 18.0, cx)
                    .line_height(px(28.0))
                    .max_w(px(620.0))
                    .mt(px(16.0)),
            );
        let mut out = vec![title.into_any_element()];
        for guide in self.guides.clone() {
            let card = self.card(&guide, cx);
            out.push(column(WIDTH, 32.0).child(card).into_any_element());
        }
        let start = self.start_yours(cx);
        out.push(
            column(WIDTH, 64.0)
                .pb(px(48.0))
                .child(start)
                .into_any_element(),
        );
        out
    }
}

/// A row of the list "More guides".
pub(super) fn row(
    view: &GuideView,
    guide: &Guide,
    (first, last): (bool, bool),
    cx: &mut Context<GuideView>,
) -> impl IntoElement + use<> {
    let slug = guide.slug.clone();
    let hover = cx.theme().muted;
    v_flex()
        .id(SharedString::from(format!("more-{slug}")))
        .role(gpui::Role::Link)
        .aria_label(SharedString::from(guide.heading.clone()))
        .w_full()
        .px(px(24.0))
        .py(px(18.0))
        .gap(px(4.0))
        .when(!first, |this| {
            this.border_t_1().border_color(cx.theme().border)
        })
        // The corners of the list do not cut the color of a row.
        .when(first, |this| this.rounded_t(px(ui::RADIUS_XL - 1.0)))
        .when(last, |this| this.rounded_b(px(ui::RADIUS_XL - 1.0)))
        .cursor_pointer()
        .hover(move |this| this.bg(hover))
        .tab_index(0)
        .focus_visible(|this| this.bg(hover))
        .on_click(cx.listener(move |this, _, _, cx| this.show(Some(&slug), None, cx)))
        .child(ui::brand(guide.heading.clone(), 17.0))
        .child(
            h_flex()
                .gap(px(6.0))
                .child(icons::icon("clock").text_color(cx.theme().muted_foreground))
                .child(ui::muted(view.words.reading_time(guide.minutes), 12.0, cx)),
        )
}
