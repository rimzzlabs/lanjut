//! The page of one guide: its head, its parts, and its blocks.

use std::rc::Rc;

use gpui::{
    AnyElement, Context, FontWeight, InteractiveElement as _, IntoElement, ParentElement as _,
    SharedString, StatefulInteractiveElement as _, Styled as _, div, prelude::FluentBuilder as _,
    px, relative,
};
use gpui_component::{ActiveTheme as _, h_flex, v_flex};
use lanjut_core::guide::{AUTHOR, Block, Guide, Link, Part, Sample};

use super::text::{MONO, Writer, prose, round};
use super::{GuideEvent, GuideView, PEEK, RAIL, column, list};
use crate::sheet::sheet;
use crate::ui::{self, Look};
use crate::{theme, tile};

const WIDTH: f32 = 720.0;

/// What stands under each other on the page. The place in this list is the
/// place in the scrolled column, so a link to a heading finds it.
pub(super) enum Item<'a> {
    Head,
    Part(&'a Part),
    Block(&'a Block),
}

pub(super) fn items(guide: &Guide) -> Vec<Item<'_>> {
    let mut out = vec![Item::Head];
    for part in &guide.parts {
        match part {
            Part::Body => out.extend(guide.blocks.iter().map(Item::Block)),
            part => out.push(Item::Part(part)),
        }
    }
    out
}

impl GuideView {
    pub(super) fn article(&self, guide: &Rc<Guide>, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let items = items(guide);
        let last = items.len() - 1;
        let mut first = true;
        let mut out = Vec::with_capacity(items.len());
        for (at, item) in items.into_iter().enumerate() {
            let child = match item {
                Item::Head => self.head(guide, cx),
                Item::Block(block) => {
                    let above = match block {
                        Block::Heading { level: 2, .. } if first => 32.0,
                        Block::Heading { level: 2, .. } => 56.0,
                        Block::Heading { .. } => 40.0,
                        Block::Paragraph(_) | Block::List { .. } => 20.0,
                        _ => 24.0,
                    };
                    let ruled = matches!(block, Block::Heading { level: 2, .. }) && !first;
                    first = false;
                    let drawn = Writer::new(at, cx).block(block);
                    prose(column(WIDTH, above), cx)
                        .when(ruled, |this| {
                            this.child(ui::separator(cx)).child(div().h(px(40.0)))
                        })
                        .child(drawn)
                        .into_any_element()
                }
                Item::Part(Part::Contents) => self.contents(guide, cx),
                Item::Part(Part::Samples(samples)) => self.samples(samples, cx),
                Item::Part(Part::StartYours) => {
                    let start = self.start_yours(cx);
                    column(WIDTH, 64.0).child(start).into_any_element()
                }
                Item::Part(Part::MoreGuides(slugs)) => self.more(slugs, cx),
                Item::Part(Part::Body) => div().into_any_element(),
            };
            out.push(child);
            if at == last {
                out.push(div().flex_none().h(px(64.0)).into_any_element());
            }
        }
        out
    }

    fn head(&self, guide: &Guide, cx: &mut Context<Self>) -> AnyElement {
        let dot = || {
            div()
                .size(px(4.0))
                .flex_none()
                .rounded_full()
                .bg(cx.theme().border)
        };
        let author = div()
            .id("author")
            .role(gpui::Role::Link)
            .font_weight(FontWeight::MEDIUM)
            .text_color(cx.theme().foreground)
            .cursor_pointer()
            .hover(|this| this.underline())
            .tab_index(0)
            .focus_visible(|this| this.shadow(ui::focus_ring(cx)))
            .on_click(cx.listener(|this, _, _, cx| {
                this.follow(&Link::Web(AUTHOR.1.into()), cx);
            }))
            .child(AUTHOR.0);
        let facts = h_flex()
            .flex_wrap()
            .gap_x(px(12.0))
            .gap_y(px(4.0))
            .text_size(px(14.0))
            .line_height(px(20.0))
            .text_color(cx.theme().muted_foreground)
            .child(
                h_flex()
                    .gap(px(4.0))
                    .child(self.words.byline.clone())
                    .child(author),
            )
            .child(dot())
            .child(format!("{} {}", guide.date.0, guide.date.1))
            .child(dot())
            .child(self.words.reading_time(guide.minutes));
        let back = ui::labeled(
            "all-guides",
            Look::Outline,
            "arrow-left",
            self.words.hub_link.clone(),
            cx,
        )
        .on_click(cx.listener(|this, _, _, cx| this.show(None, None, cx)));
        column(WIDTH, 32.0)
            .child(h_flex().child(back))
            .child(
                ui::brand(guide.heading.clone(), 44.0)
                    .line_height(relative(1.08))
                    .mt(px(24.0)),
            )
            .child(
                div()
                    .mt(px(24.0))
                    .text_size(px(19.0))
                    .line_height(relative(1.6))
                    .text_color(cx.theme().foreground.opacity(0.75))
                    .child(guide.lead.clone()),
            )
            .child(facts.mt(px(28.0)).mb(px(40.0)))
            .child(ui::separator(cx))
            .into_any_element()
    }

    fn headings(&self, guide: &Guide, cx: &mut Context<Self>) -> AnyElement {
        let hover = cx.theme().foreground;
        let rows = guide.contents.iter().map(|heading| {
            let id = heading.id.clone();
            div()
                .id(SharedString::from(format!("to-{id}")))
                .role(gpui::Role::Link)
                .aria_label(SharedString::from(heading.text.clone()))
                .w_full()
                .rounded(px(4.0))
                .when(heading.level > 2, |this| this.pl(px(12.0)))
                .text_size(px(14.0))
                .line_height(px(20.0))
                .text_color(cx.theme().muted_foreground)
                .cursor_pointer()
                .hover(move |this| this.text_color(hover))
                .tab_index(0)
                .focus_visible(|this| this.shadow(ui::focus_ring(cx)))
                .on_click(cx.listener(move |this, _, _, cx| this.scroll_to(&id, cx)))
                .child(heading.text.clone())
        });
        let rows: Vec<_> = rows.collect();
        v_flex()
            .w_full()
            .gap(px(10.0))
            .child(ui::label(self.words.on_this_page.clone()))
            .children(rows)
            .into_any_element()
    }

    /// The headings at the right of the text, where there is room for them.
    pub(super) fn rail(&self, guide: &Guide, cx: &mut Context<Self>) -> Option<AnyElement> {
        if guide.contents.is_empty() {
            return None;
        }
        let headings = self.headings(guide, cx);
        Some(
            div()
                .id("rail")
                .flex_none()
                .w(px(264.0))
                .h_full()
                .overflow_y_scroll()
                .pt(px(96.0))
                .pr(px(32.0))
                .pb(px(32.0))
                .child(headings)
                .into_any_element(),
        )
    }

    /// The same headings over the text, in a narrow window.
    fn contents(&self, guide: &Guide, cx: &mut Context<Self>) -> AnyElement {
        if self.room >= RAIL {
            return div().into_any_element();
        }
        let headings = self.headings(guide, cx);
        column(WIDTH, 32.0)
            .child(
                div()
                    .w_full()
                    .p(px(20.0))
                    .rounded(px(ui::RADIUS_XL))
                    .border_1()
                    .border_color(cx.theme().border)
                    .bg(theme::card(cx))
                    .child(headings),
            )
            .into_any_element()
    }

    fn samples(&self, samples: &[Sample], cx: &mut Context<Self>) -> AnyElement {
        let mut tiles: Vec<AnyElement> = Vec::new();
        for sample in samples {
            let (name, scene) = (sample.name(), self.tiles.get(&sample.id).cloned());
            let id = SharedString::from(format!("sample-{}", sample.id));
            let label = SharedString::from(format!("{name}. {}", self.words.sample_open));
            let sample = sample.clone();
            tiles.push(
                tile::tile(id, name, scene, None, cx)
                    .aria_label(label)
                    .tab_index(0)
                    .focus_visible(|this| this.shadow(ui::focus_ring(cx)))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.show_sample(&sample, window, cx);
                    }))
                    .into_any_element(),
            );
        }
        let hover = cx.theme().muted;
        let all = v_flex()
            .id("sample-all")
            .role(gpui::Role::Link)
            .aria_label(SharedString::from(self.words.sample_all.clone()))
            .w_full()
            .aspect_ratio(1.0 / std::f32::consts::SQRT_2)
            .p(px(16.0))
            .gap(px(12.0))
            .items_center()
            .justify_center()
            .rounded(px(ui::RADIUS_LG))
            .border_1()
            .border_dashed()
            .border_color(cx.theme().border)
            .text_size(px(14.0))
            .text_center()
            .font_weight(FontWeight::MEDIUM)
            .cursor_pointer()
            .hover(move |this| this.bg(hover))
            .tab_index(0)
            .focus_visible(|this| this.shadow(ui::focus_ring(cx)))
            .on_click(cx.listener(|_, _, _, cx| cx.emit(GuideEvent::Templates(None))))
            .child(round("arrow-right", cx))
            .child(self.words.sample_all.clone());
        tiles.push(all.into_any_element());
        column(WIDTH, 40.0)
            .child(
                div()
                    .grid()
                    .grid_cols(if self.room < 700.0 { 2 } else { 4 })
                    .gap_x(px(20.0))
                    .gap_y(px(24.0))
                    .children(tiles),
            )
            .child(
                v_flex()
                    .mt(px(40.0))
                    .gap(px(12.0))
                    .child(ui::label(self.words.plain_text_label.clone()))
                    .child(
                        div()
                            .id("plain-text")
                            .w_full()
                            .h(px(320.0))
                            .overflow_y_scroll()
                            .p(px(20.0))
                            .rounded(px(ui::RADIUS_LG))
                            .border_1()
                            .border_color(cx.theme().border)
                            .bg(theme::card(cx))
                            .font_family(MONO)
                            .text_size(px(12.0))
                            .line_height(relative(1.7))
                            .child(self.plain.clone()),
                    ),
            )
            .into_any_element()
    }

    /// The card at the end, with a sample page that peeks in from the right.
    pub(super) fn start_yours(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let peek = sheet(self.tiles.get(PEEK).cloned(), px(3.0).into(), cx);
        let peek = div().relative().flex_none().w(px(200.0)).child(
            div()
                .absolute()
                .top(px(40.0))
                .left(px(0.0))
                .w(px(240.0))
                .child(ui::paper(peek)),
        );
        h_flex()
            .w_full()
            .items_stretch()
            .rounded(px(ui::RADIUS_XL))
            .overflow_hidden()
            .border_1()
            .border_color(cx.theme().border)
            .bg(theme::card(cx))
            .child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .p(px(36.0))
                    .child(ui::brand(self.words.cta_heading.clone(), 26.0))
                    .child(
                        ui::muted(self.words.cta_body.clone(), 16.0, cx)
                            .line_height(px(24.0))
                            .mt(px(12.0)),
                    )
                    .child(
                        h_flex()
                            .flex_wrap()
                            .mt(px(28.0))
                            .gap(px(12.0))
                            .child(
                                ui::plain(
                                    "cta-build",
                                    Look::Primary,
                                    self.words.cta_build.clone(),
                                    cx,
                                )
                                .on_click(cx.listener(|_, _, _, cx| cx.emit(GuideEvent::Create))),
                            )
                            .child(
                                ui::plain(
                                    "cta-templates",
                                    Look::Outline,
                                    self.words.cta_templates.clone(),
                                    cx,
                                )
                                .on_click(cx.listener(
                                    |_, _, _, cx| {
                                        cx.emit(GuideEvent::Templates(None));
                                    },
                                )),
                            ),
                    ),
            )
            .child(peek)
    }

    fn more(&self, slugs: &[String], cx: &mut Context<Self>) -> AnyElement {
        let others = slugs
            .iter()
            .filter_map(|slug| self.guides.iter().find(|guide| guide.slug == *slug));
        let rows: Vec<_> = others
            .enumerate()
            .map(|(at, guide)| list::row(self, guide, (at == 0, at + 1 == slugs.len()), cx))
            .collect();
        column(WIDTH, 64.0)
            .child(ui::brand(self.words.more_guides.clone(), 20.0).mb(px(20.0)))
            .child(
                v_flex()
                    .w_full()
                    .rounded(px(ui::RADIUS_XL))
                    .overflow_hidden()
                    .border_1()
                    .border_color(cx.theme().border)
                    .bg(theme::card(cx))
                    .children(rows),
            )
            .into_any_element()
    }
}
