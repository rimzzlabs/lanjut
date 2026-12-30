//! The blocks of a guide's text.

use std::rc::Rc;

use gpui::{
    AnyElement, App, Context, Div, FontStyle, FontWeight, HighlightStyle, InteractiveElement as _,
    InteractiveText, IntoElement, KeyDownEvent, ParentElement as _, SharedString,
    StatefulInteractiveElement as _, StrikethroughStyle, Styled as _, StyledText, UnderlineStyle,
    div, prelude::FluentBuilder as _, px, relative,
};
use gpui_component::{ActiveTheme as _, h_flex, v_flex};
use lanjut_core::guide::{Align, Block, Inline, Link, Span, Table};

use super::GuideView;
use crate::{icons, theme, ui};

pub(super) const MONO: &str = "Cascadia Mono";
const SIZE: f32 = 16.0;
const LEADING: f32 = 1.75;

type Follow = Rc<dyn Fn(&Link, &mut App)>;

/// Draws the blocks and gives each part that needs one an id of its own.
pub(super) struct Writer<'a> {
    follow: Follow,
    /// The place of the block in the page, and of the text in it.
    block: usize,
    texts: usize,
    cx: &'a App,
}

/// The runs between two pictures.
#[derive(Default)]
struct Line {
    text: String,
    looks: Vec<(std::ops::Range<usize>, HighlightStyle)>,
    families: Vec<(std::ops::Range<usize>, SharedString)>,
    links: Vec<(std::ops::Range<usize>, Link)>,
}

impl Line {
    fn push(&mut self, span: &Span, cx: &App) {
        let start = self.text.len();
        self.text.push_str(&span.text);
        let range = start..self.text.len();
        if range.is_empty() {
            return;
        }
        let theme = cx.theme();
        let ink = if span.link.is_some() {
            Some(theme.link)
        } else {
            (span.is_bold || span.is_code).then_some(theme.foreground)
        };
        let weight = if span.is_bold {
            Some(FontWeight::SEMIBOLD)
        } else {
            span.link.is_some().then_some(FontWeight::MEDIUM)
        };
        let look = HighlightStyle {
            color: ink,
            font_weight: weight,
            font_style: span.is_italic.then_some(FontStyle::Italic),
            background_color: span.is_code.then_some(theme.muted),
            underline: span.link.is_some().then(|| UnderlineStyle {
                thickness: px(1.0),
                color: Some(theme.link.opacity(0.3)),
                wavy: false,
            }),
            strikethrough: span.is_struck.then(|| StrikethroughStyle {
                thickness: px(1.0),
                color: None,
            }),
            fade_out: None,
        };
        self.looks.push((range.clone(), look));
        if span.is_code {
            self.families.push((range.clone(), MONO.into()));
        }
        if let Some(link) = &span.link {
            self.links.push((range, link.clone()));
        }
    }
}

impl<'a> Writer<'a> {
    pub(super) fn new(block: usize, cx: &'a Context<GuideView>) -> Self {
        let view = cx.weak_entity();
        Self {
            follow: Rc::new(move |link, cx| {
                view.update(cx, |view, cx| view.follow(link, cx)).ok();
            }),
            block,
            texts: 0,
            cx,
        }
    }

    fn line(&mut self, line: Line) -> AnyElement {
        self.texts += 1;
        let id = SharedString::from(format!("text-{}-{}", self.block, self.texts));
        let text = StyledText::new(line.text.clone())
            .with_highlights(line.looks)
            .with_font_family_overrides(line.families);
        if line.links.is_empty() {
            return div().w_full().child(text).into_any_element();
        }
        // The mouse finds a link by its place in the text. For the keyboard,
        // each link is a Tab stop with a ring around the whole text.
        let stops = line.links.iter().enumerate().map(|(at, (range, link))| {
            let (follow, link) = (self.follow.clone(), link.clone());
            div()
                .id((id.clone(), at))
                .role(gpui::Role::Link)
                .aria_label(SharedString::from(line.text[range.clone()].to_owned()))
                .absolute()
                .inset_0()
                .rounded(px(4.0))
                .tab_index(0)
                .focus_visible(|this| this.shadow(ui::focus_ring(self.cx)))
                .on_key_down(move |event: &KeyDownEvent, _, cx| {
                    if event.keystroke.key == "enter" {
                        cx.stop_propagation();
                        follow(&link, cx);
                    }
                })
        });
        let stops: Vec<_> = stops.collect();
        let (ranges, links): (Vec<_>, Vec<_>) = line.links.into_iter().unzip();
        let follow = self.follow.clone();
        let text = InteractiveText::new(id, text)
            .on_click(ranges, move |at, _, cx| follow(&links[at], cx));
        div()
            .relative()
            .w_full()
            .children(stops)
            .child(text)
            .into_any_element()
    }

    /// A text. A picture in it stands on a line of its own.
    pub(super) fn text(&mut self, parts: &[Inline]) -> Div {
        let mut out = v_flex().w_full().min_w_0().gap(px(8.0));
        let mut line = Line::default();
        for part in parts {
            let block = match part {
                Inline::Text(span) => {
                    line.push(span, self.cx);
                    continue;
                }
                Inline::Break => {
                    line.text.push('\n');
                    continue;
                }
                Inline::Image { address, alt } => self.picture(address, alt),
                Inline::Other { source, .. } => self.code(source),
            };
            let before = std::mem::take(&mut line);
            if !before.text.trim().is_empty() {
                out = out.child(self.line(before));
            }
            out = out.child(block);
        }
        if !line.text.is_empty() {
            out = out.child(self.line(line));
        }
        out
    }

    /// The library holds no picture files, so a picture is its description.
    fn picture(&self, address: &str, alt: &str) -> AnyElement {
        let words = if alt.is_empty() { address } else { alt };
        h_flex()
            .w_full()
            .p(px(16.0))
            .gap(px(12.0))
            .rounded(px(ui::RADIUS_LG))
            .border_1()
            .border_color(self.cx.theme().border)
            .child(ui::quiet_icon("image", self.cx).flex_none())
            .child(ui::muted(words.to_owned(), 14.0, self.cx).min_w_0())
            .into_any_element()
    }

    pub(super) fn code(&self, text: &str) -> AnyElement {
        div()
            .w_full()
            .p(px(16.0))
            .rounded(px(ui::RADIUS_LG))
            .bg(theme::card(self.cx))
            .border_1()
            .border_color(self.cx.theme().border)
            .font_family(MONO)
            .text_size(px(13.0))
            .line_height(relative(1.6))
            .text_color(self.cx.theme().foreground)
            .child(text.to_owned())
            .into_any_element()
    }

    fn list(&mut self, start: Option<u64>, is_tight: bool, items: &[Vec<Block>]) -> AnyElement {
        let rows: Vec<_> = items
            .iter()
            .enumerate()
            .map(|(at, item)| {
                let marker = match start {
                    Some(first) => format!("{}.", first + at as u64),
                    None => "•".into(),
                };
                let body: Vec<_> = item.iter().map(|block| self.block(block)).collect();
                h_flex()
                    .w_full()
                    .items_start()
                    .child(
                        div()
                            .flex_none()
                            .w(px(28.0))
                            .pr(px(8.0))
                            .text_right()
                            .text_color(self.cx.theme().muted_foreground)
                            .when(start.is_some(), |this| {
                                this.font_weight(FontWeight::SEMIBOLD)
                            })
                            .child(marker),
                    )
                    .child(v_flex().flex_1().min_w_0().gap(px(10.0)).children(body))
            })
            .collect();
        v_flex()
            .w_full()
            .gap(px(if is_tight { 10.0 } else { 16.0 }))
            .children(rows)
            .into_any_element()
    }

    fn table(&mut self, table: &Table) -> AnyElement {
        let border = self.cx.theme().border;
        let mut rows = Vec::new();
        let all = std::iter::once(&table.head).chain(&table.rows);
        for (at, row) in all.enumerate() {
            let cells: Vec<_> = row
                .iter()
                .enumerate()
                .map(|(column, cell)| {
                    let align = table.columns.get(column).unwrap_or(&Align::None);
                    self.text(cell)
                        .flex_1()
                        .px(px(12.0))
                        .py(px(10.0))
                        .map(|this| match align {
                            Align::Center => this.text_center(),
                            Align::Right => this.text_right(),
                            Align::None | Align::Left => this,
                        })
                })
                .collect();
            rows.push(
                h_flex()
                    .w_full()
                    .items_start()
                    .when(at > 0, |this| this.border_t_1().border_color(border))
                    .when(at == 0, |this| {
                        this.bg(self.cx.theme().muted.opacity(0.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(self.cx.theme().foreground)
                    })
                    .children(cells),
            );
        }
        v_flex()
            .w_full()
            .rounded(px(ui::RADIUS_LG))
            .overflow_hidden()
            .border_1()
            .border_color(border)
            .text_size(px(14.0))
            .line_height(relative(1.5))
            .children(rows)
            .into_any_element()
    }

    pub(super) fn block(&mut self, block: &Block) -> AnyElement {
        let theme = self.cx.theme();
        match block {
            Block::Heading { level, text, .. } => {
                let size = [30.0, 28.0, 20.0][usize::from(*level).clamp(1, 3) - 1];
                self.text(text)
                    .font_family(theme::BRAND)
                    .font_weight(FontWeight::BOLD)
                    .text_size(px(size))
                    .line_height(relative(1.25))
                    .text_color(self.cx.theme().foreground)
                    .into_any_element()
            }
            Block::Paragraph(text) => self.text(text).into_any_element(),
            Block::List {
                start,
                is_tight,
                items,
            } => self.list(*start, *is_tight, items),
            Block::Quote(blocks) => {
                let (card, line, ink) = (theme::card(self.cx), theme.border, theme.foreground);
                let blocks: Vec<_> = blocks.iter().map(|block| self.block(block)).collect();
                v_flex()
                    .w_full()
                    .px(px(20.0))
                    .py(px(16.0))
                    .gap(px(12.0))
                    .rounded(px(ui::RADIUS_LG))
                    .border_1()
                    .border_color(line)
                    .bg(card)
                    .text_color(ink)
                    .children(blocks)
                    .into_any_element()
            }
            Block::Table(table) => self.table(table),
            Block::Code { text, .. } => self.code(text),
            Block::Rule => ui::separator(self.cx).into_any_element(),
            Block::Other { source, .. } => self.code(source),
        }
    }
}

/// The look that every block of a guide starts from.
pub(super) fn prose(this: Div, cx: &App) -> Div {
    this.text_size(px(SIZE))
        .line_height(relative(LEADING))
        .text_color(cx.theme().foreground.opacity(0.8))
}

/// An icon in a round tinted box.
pub(super) fn round(icon: &str, cx: &App) -> Div {
    h_flex()
        .size(px(40.0))
        .flex_none()
        .justify_center()
        .rounded_full()
        .bg(cx.theme().primary.opacity(0.1))
        .child(icons::icon(icon).size(px(20.0)).text_color(cx.theme().link))
}
