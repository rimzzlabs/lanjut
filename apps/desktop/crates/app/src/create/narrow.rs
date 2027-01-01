//! The create sheet below `lg`: it fills the window, a carousel of large pages
//! takes the place of the tiles and the preview, and a click on a page shows
//! every page of it in a drawer.

use std::rc::Rc;

use gpui::{
    AnyElement, Context, CursorStyle, Div, FontWeight, InteractiveElement as _, IntoElement as _,
    KeyDownEvent, MouseButton, ParentElement as _, StatefulInteractiveElement as _, Styled as _,
    Window, div, prelude::FluentBuilder as _, px,
};
use gpui_component::{ActiveTheme as _, h_flex, scroll::ScrollableElement as _, v_flex};
use lanjut_core::layout::{PAGE_HEIGHT, PAGE_WIDTH};
use lanjut_core::templates::Template;
use lanjut_core::words::fill;

use super::CreateSheet;
use super::Start;
use super::slides::{GAP, Room};
use crate::copy::{self, create as text};
use crate::drawer::{self, Drawer};
use crate::grab::{self, End};
use crate::preview;
use crate::sheet::sheet;
use crate::ui::outline::{Line, outlined};
use crate::ui::{self, Look};
use crate::word::Word::Key;

const PADDING: f32 = 16.0;

/// The page that a key of the carousel goes to.
fn stepped(key: &str, at: usize, count: usize) -> Option<usize> {
    match key {
        "left" => at.checked_sub(1),
        "right" => Some(at + 1).filter(|next| *next < count),
        _ => None,
    }
}

/// Where the title of the sheet starts. A small window shows nothing beside
/// the sheet, so the buttons of macOS, which take `corner`, stand on it.
pub(super) fn title_left(room: f32, corner: f32) -> f32 {
    if room < drawer::LG {
        corner.max(PADDING)
    } else {
        PADDING
    }
}

impl CreateSheet {
    fn at(&self) -> usize {
        let mut all = Template::ALL.into_iter();
        all.position(|template| template == self.template)
            .unwrap_or(0)
    }

    pub(super) fn show_template(&mut self, index: usize, cx: &mut Context<Self>) {
        if let Some(template) = Template::ALL.get(index) {
            self.template = *template;
            self.draw(cx);
        }
    }

    /// What fills the résumé, and whether the first step shows.
    pub const fn begins(&self) -> (Start, bool) {
        (self.start, !self.on_content)
    }

    /// The chosen template, and whether every page of it shows.
    pub const fn shown(&self) -> (Template, bool) {
        (self.template, self.zoomed)
    }

    pub fn focus_carousel(&self, window: &mut Window, cx: &mut Context<Self>) {
        self.carousel.focus(window, cx);
    }

    /// Shows every page of a template in a drawer.
    pub fn zoom(&mut self, open: bool, cx: &mut Context<Self>) {
        self.zoomed = open;
        cx.notify();
    }

    /// The pointer moves the pages. A press with no move is still a click.
    fn take_pages(&self, window: &mut Window, cx: &mut Context<Self>) {
        let from = window.mouse_position().x;
        let (moves, ends) = (cx.entity(), cx.entity());
        grab::start(
            CursorStyle::ClosedHand,
            grab::Start::Sideways(5.0),
            move |at, _, cx| {
                let now = cx.background_executor().now();
                moves.update(cx, |this, cx| {
                    this.slides.pull(from, at.x, now);
                    cx.notify();
                });
            },
            move |how, _, cx| {
                let now = cx.background_executor().now();
                ends.update(cx, |this, cx| {
                    let next = this.slides.let_go(this.at(), how == End::Released, now);
                    if next != this.at() {
                        this.show_template(next, cx);
                    }
                    cx.notify();
                });
            },
            window,
            cx,
        );
    }

    /// How far the pages are, for the smoke test.
    pub const fn slid(&self) -> f32 {
        self.slides.value()
    }

    fn carousel(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let view = 2.0f32.mul_add(-PADDING, f32::from(crate::visible::room(window).width));
        let slide = (view + GAP).mul_add(5.0 / 6.0, -GAP);
        let (at, count) = (self.at(), Template::ALL.len());
        let room = Room { view, slide, count };
        let offset = self.slides.frame(at, room, window, cx);
        let slides = Template::ALL.into_iter().zip(&self.tiles).enumerate();
        let near = slides.filter(|(index, _)| index.abs_diff(at) < 3);
        let slides: Vec<_> = near
            .map(|(index, (template, scene))| {
                let left = (slide + GAP).mul_add(index as f32, -offset);
                div()
                    .id(("slide", index))
                    .role(gpui::Role::Button)
                    .aria_label(copy::templates::preview_of(template.name()))
                    .tab_index(0)
                    .absolute()
                    .top_0()
                    .left(px(left))
                    .w(px(slide))
                    .rounded(px(6.0))
                    .overflow_hidden()
                    .cursor_pointer()
                    .border_1()
                    .border_color(cx.theme().border)
                    .focus_visible(|this| this.shadow(ui::outline::focus_ring(cx)))
                    .child(sheet(scene.clone(), px(5.0).into(), cx))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.show_template(index, cx);
                        this.zoom(true, cx);
                    }))
            })
            .collect();
        div()
            .id("carousel")
            .track_focus(&self.carousel)
            .aria_label(text::TEMPLATE)
            .relative()
            .w_full()
            .h(px(slide * PAGE_HEIGHT / PAGE_WIDTH))
            .overflow_hidden()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, window, cx| this.take_pages(window, cx)),
            )
            .on_key_down(cx.listener(move |this, event: &KeyDownEvent, _, cx| {
                if let Some(next) = stepped(&event.keystroke.key, this.at(), count) {
                    cx.stop_propagation();
                    this.show_template(next, cx);
                }
            }))
            .children(slides)
            .map(|carousel| div().w_full().child(carousel))
    }

    fn dots(&self, cx: &mut Context<Self>) -> Div {
        let at = self.at();
        let dots: Vec<_> = Template::ALL
            .into_iter()
            .enumerate()
            .map(|(index, template)| {
                let on = index == at;
                let ink = if on {
                    cx.theme().primary
                } else {
                    cx.theme().muted_foreground.opacity(0.4)
                };
                let dot = div()
                    .id(("dot", index))
                    .role(gpui::Role::Button)
                    .aria_label(fill(
                        "forms.create.showTemplate",
                        &[("name", &template.name())],
                    ))
                    .aria_selected(on)
                    .tab_index(0)
                    .size(px(24.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded_full()
                    .cursor_pointer()
                    .child(
                        div()
                            .h(px(6.0))
                            .w(px(if on { 16.0 } else { 6.0 }))
                            .rounded_full()
                            .bg(ink),
                    )
                    .on_click(cx.listener(move |this, _, _, cx| this.show_template(index, cx)));
                outlined(dot, Line::Soft(12.0))
            })
            .collect();
        h_flex().justify_center().gap(px(4.0)).children(dots)
    }

    fn template_page(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let about = copy::templates::description(self.template.id());
        v_flex()
            .gap(px(16.0))
            .child(Self::heading(text::TEMPLATE, text::TEMPLATE_HINT, cx))
            .child(
                v_flex()
                    .gap(px(12.0))
                    .child(self.carousel(window, cx))
                    .child(
                        v_flex()
                            .items_center()
                            .gap(px(2.0))
                            .child(
                                div()
                                    .text_size(px(14.0))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(cx.theme().link)
                                    .child(self.template.name()),
                            )
                            .child(ui::muted(about, 12.0, cx).text_center()),
                    )
                    .child(self.dots(cx)),
            )
    }

    /// The one column of a narrow window.
    pub(super) fn narrow_body(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let step = if self.on_content {
            let first = self.pages.first().cloned();
            let page = first.filter(|_| self.resume().is_some()).map(|scene| {
                let edge = cx.theme().border;
                h_flex().w_full().justify_center().child(
                    div()
                        .w(px(320.0))
                        .rounded(px(6.0))
                        .border_1()
                        .border_color(edge)
                        .child(sheet(Some(scene), px(5.0).into(), cx)),
                )
            });
            self.content_step(cx).children(page)
        } else {
            self.template_page(window, cx)
        };
        div()
            .size_full()
            .child(div().p(px(PADDING)).child(step))
            .overflow_y_scrollbar()
            .into_any_element()
    }

    pub(super) fn zoom_layer(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let shows = self.zoomed && !self.on_content && drawer::is_below(drawer::LG, window);
        self.layer.follow(self.zoomed, shows, window, cx);
        let share = self.layer.share(self.zoomed, shows, window, cx)?;
        let view = cx.weak_entity();
        let close: drawer::Close = Rc::new(move |_, cx| {
            view.update(cx, |this, cx| this.zoom(false, cx)).ok();
        });
        let done = close.clone();
        let name = self.template.name();
        let about = copy::templates::description(self.template.id());
        let line = cx.theme().border;
        let content = v_flex()
            .size_full()
            .child(
                v_flex()
                    .flex_none()
                    .items_center()
                    .p(px(16.0))
                    .gap(px(2.0))
                    .child(ui::label(name))
                    .child(ui::muted(about, 14.0, cx).text_center()),
            )
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .border_t_1()
                    .border_b_1()
                    .border_color(line)
                    .bg(cx.theme().muted.opacity(0.5))
                    .child(
                        div()
                            .size_full()
                            .child(div().p(px(16.0)).child(preview::sheets(&self.pages, cx)))
                            .overflow_y_scrollbar(),
                    ),
            )
            .child(
                v_flex().flex_none().p(px(16.0)).child(
                    ui::plain("zoom-done", Look::Primary, Key("ui.done"), cx)
                        .w_full()
                        .on_click(move |_, window, cx| done(window, cx)),
                ),
            );
        let label = copy::templates::preview_of(name);
        let focus = &self.layer.focus;
        let drawer = Drawer {
            id: "template-zoom",
            label: label.into(),
            content: content.into_any_element(),
            close,
            open: shows,
            share,
        };
        let slide = &self.layer.slide;
        Some(drawer::from_below(drawer, focus, slide, window, cx))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_title_starts_beside_the_buttons_of_macos_in_a_small_window_only() {
        let left =
            |room, is_mac, is_full| title_left(room, crate::titlebar::corner_of(is_mac, is_full).0);
        assert_eq!(left(900.0, true, false), 80.0);
        assert_eq!(left(1024.0, true, false), 16.0);
        // There macOS hides its buttons, and Windows has them at the right.
        for (is_mac, is_full) in [(true, true), (false, false), (false, true)] {
            assert_eq!(left(900.0, is_mac, is_full), 16.0);
        }
    }

    #[test]
    fn the_chosen_page_is_in_the_middle_and_the_ends_stay_at_the_edge() {
        let room = |count| Room {
            view: 868.0,
            slide: 700.0,
            count,
        };
        assert_eq!(room(5).moved(0), 0.0);
        assert_eq!(room(5).moved(2), 1348.0);
        assert_eq!(room(5).moved(4), 2696.0);
        assert_eq!(room(1).moved(0), 0.0);
    }

    #[test]
    fn the_arrows_stop_at_the_ends() {
        assert_eq!(stepped("left", 0, 3), None);
        assert_eq!(stepped("left", 2, 3), Some(1));
        assert_eq!(stepped("right", 2, 3), None);
        assert_eq!(stepped("down", 1, 3), None);
    }
}
