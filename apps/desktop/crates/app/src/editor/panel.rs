//! The side panel: its four tabs, and the edge that resizes it.

use gpui::{
    AnyElement, App, Context, CursorStyle, InteractiveElement as _, IntoElement, KeyDownEvent,
    MouseButton, MouseDownEvent, ParentElement as _, StatefulInteractiveElement as _,
    StyleRefinement, Styled as _, Window, div, prelude::FluentBuilder as _, px,
};
use gpui_component::{
    ActiveTheme as _, h_flex,
    scroll::{ScrollableElement as _, ScrollbarAxis},
    v_flex,
};

use super::Editor;
use crate::bar;
use crate::copy::editor as text;
use crate::grab::{self, End, Start};
use crate::kept::{Kept, kept};
use crate::mark::{At, Mark, Shape};
use crate::shell::edge;
use crate::tours::{self, steps::Spot};
use crate::word::Word;
use crate::{moving, ui};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tab {
    Content,
    Layout,
    Styling,
    Document,
}

impl Tab {
    pub const ALL: [Self; 4] = [Self::Content, Self::Layout, Self::Styling, Self::Document];

    const fn label(self) -> Word {
        match self {
            Self::Content => text::CONTENT,
            Self::Layout => text::LAYOUT,
            Self::Styling => text::STYLING,
            Self::Document => text::DOCUMENT,
        }
    }
}

const NARROWEST: f32 = 352.0;
const WIDEST: f32 = 640.0;

fn panel_width(dragged: Option<f32>, window: f32) -> f32 {
    dragged.map_or((window * 0.29).clamp(NARROWEST, 448.0), |width| {
        width.clamp(NARROWEST, WIDEST)
    })
}

impl Editor {
    pub fn panel_width(&self, window: &Window) -> f32 {
        if Self::is_narrow(window) && !self.of_profile {
            return super::narrow::SHEET;
        }
        panel_width(self.width, crate::visible::room(window).width.into())
    }

    /// Whether a form has room for two fields beside each other.
    pub(super) fn is_wide(&self, window: &Window) -> bool {
        self.panel_width(window) - 33.0 >= 448.0
    }

    /// As the edge of the sidebar does (`Workspace::take_sidebar_edge`).
    fn take_edge(&mut self, event: &MouseDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        if event.click_count == 2 {
            self.width = None;
            return cx.notify();
        }
        let before = self.width;
        let room = f32::from(crate::visible::room(window).width);
        let off = f32::from(event.position.x) - (room - self.panel_width(window));
        let (moves, ends) = (cx.entity(), cx.entity());
        grab::start(
            CursorStyle::ResizeLeftRight,
            Start::AtOnce,
            move |at, window, cx| {
                moves.update(cx, |this, cx| {
                    this.resize(f32::from(at.x) - off, window, cx);
                });
            },
            move |how, _, cx| {
                ends.update(cx, |this, cx| {
                    if how == End::Cancelled {
                        this.width = before;
                    }
                    cx.notify();
                });
            },
            window,
            cx,
        );
    }

    fn resize(&mut self, x: f32, window: &Window, cx: &mut Context<Self>) {
        let room = f32::from(crate::visible::room(window).width);
        self.set_panel_width(room - x, cx);
    }

    pub fn set_panel_width(&mut self, width: f32, cx: &mut Context<Self>) {
        self.width = Some(width.clamp(NARROWEST, WIDEST));
        cx.notify();
    }

    /// A key moves the edge as on the web: the page keeps 40 percent of the
    /// room that both share.
    fn push_edge(&mut self, event: &KeyDownEvent, window: &Window, cx: &mut Context<Self>) {
        let page = f32::from(self.preview.read(cx).scroll().bounds().size.width);
        let room = page + self.panel_width(window);
        let bounds = ((room * 0.4).max(room - WIDEST), room - NARROWEST);
        if let Some(page) = edge::key(event, page, bounds, room) {
            cx.stop_propagation();
            self.width = Some((room - page).round());
            cx.notify();
        }
    }

    pub fn scroll_panel_to_end(&self, cx: &mut Context<Self>) {
        self.panel_scroll.scroll_to_bottom();
        cx.notify();
    }

    pub fn show_tab(&mut self, tab: Tab, cx: &mut Context<Self>) {
        self.tab = tab;
        self.panel_scroll.set_offset(gpui::Point::default());
        cx.notify();
    }

    fn tab_list(&self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let ink = cx.theme().foreground;
        let at = At::default();
        let line = Shape {
            color: ink,
            is_line: true,
            ..Shape::default()
        };
        h_flex()
            .relative()
            .w_full()
            .h(px(40.0))
            .flex_none()
            .pb(px(1.0))
            .child(ui::hairline(cx))
            .child(Mark::new("tab-line", &at, line))
            .children(Tab::ALL.into_iter().map(|tab| {
                let on = tab == self.tab;
                let (share, hovered) = crate::glow::over(tab.label(), window, cx);
                let share = if on { 1.0 } else { share };
                div()
                    .id(tab.label())
                    .role(gpui::Role::Tab)
                    .aria_label(tab.label())
                    .aria_selected(on)
                    .tab_index(0)
                    .relative()
                    .flex_1()
                    .h_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .children(bar::note(&tab.label().into(), (0.0, 0.0), cx))
                    .text_size(px(14.0))
                    .font_weight(gpui::FontWeight::MEDIUM)
                    .text_color(crate::theme::mixed(cx.theme().muted_foreground, ink, share))
                    .on_hover(crate::glow::note(hovered))
                    .child(crate::glow::glow("glow", ink.opacity(0.04)))
                    .focus_visible(|this| this.shadow(ui::inner_ring(cx)))
                    .child(bar::Says::from(tab.label()).shown)
                    .children(on.then(|| at.here(tab as usize)))
                    .on_click(cx.listener(move |this, _, _, cx| this.show_tab(tab, cx)))
            }))
    }

    fn edge(&self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        div()
            .relative()
            .w(px(1.0))
            .h_full()
            .flex_none()
            .bg(cx.theme().border)
            .child(
                div()
                    .absolute()
                    .top_0()
                    .bottom_0()
                    .left(px(-2.0))
                    .flex()
                    .items_center()
                    .child(
                        div()
                            .w(px(4.0))
                            .h(px(24.0))
                            .rounded_full()
                            .bg(cx.theme().border),
                    ),
            )
            .child(
                div()
                    .id("panel-edge")
                    .absolute()
                    .top_0()
                    .bottom_0()
                    .left(px(-4.0))
                    .w(px(9.0))
                    .cursor_ew_resize()
                    .occlude()
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, event: &MouseDownEvent, window, cx| {
                            this.take_edge(event, window, cx);
                        }),
                    ),
            )
            .child(
                edge::stop("panel-stop", window, cx)
                    .left_0()
                    .on_key_down(cx.listener(|this, event, window, cx| {
                        this.push_edge(event, window, cx);
                    })),
            )
    }

    pub(super) fn panel(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let width = px(self.panel_width(window) - 1.0);
        let editor = cx.entity();
        let forms = self.forms.get_or_insert_with(|| {
            let draw = |editor: &mut Self, window: &mut Window, cx: &mut Context<Self>| {
                editor.panel_body(window, cx).into_any_element()
            };
            Kept::new(&editor, draw, cx)
        });
        let size = StyleRefinement::default().w(width).h_full().flex_none();
        // Nobody sees the forms in the first frame of an editor that comes in,
        // and the page has enough to do then.
        let is_away = self.arrival <= 0.0;
        let forms = (!is_away).then(|| kept(forms, size));
        h_flex()
            .h_full()
            .flex_none()
            .relative()
            .child(self.edge(window, cx))
            .w(width + px(1.0))
            .children(forms)
            .children(edge::ring("panel-stop", window, cx))
    }

    /// The tabs and the open one, without the edge.
    pub(super) fn panel_body(&mut self, window: &mut Window, cx: &mut Context<Self>) -> gpui::Div {
        let body: AnyElement = match self.tab {
            Tab::Content if self.shows_letter() => self.letter_form(window, cx).into_any_element(),
            Tab::Content => self.content_tab(window, cx).into_any_element(),
            Tab::Layout => self.layout_tab(cx).into_any_element(),
            Tab::Styling => self.styling_tab(window, cx).into_any_element(),
            Tab::Document if self.shows_letter() => {
                self.letter_document_tab(window, cx).into_any_element()
            }
            Tab::Document => self.document_tab(window, cx).into_any_element(),
        };
        let tab = moving::entrance(
            "panel-tab",
            &(self.tab as usize, self.shows_letter()),
            false,
            window,
            cx,
        );
        v_flex()
            .w(px(self.panel_width(window) - 1.0))
            .h_full()
            .bg(cx.theme().background)
            .child(tours::marked(Spot::PanelTabs, self.tab_list(window, cx)))
            .when(!self.shows_letter(), |this| {
                this.children(self.leftovers_bar(cx))
            })
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .child(
                        div()
                            .id(self.tab.label())
                            .size_full()
                            .overflow_y_scroll()
                            .track_scroll(&self.panel_scroll)
                            .child(
                                div()
                                    .relative()
                                    .left(tab.off(12.0, cx))
                                    .opacity(tab.opacity())
                                    .child(body),
                            ),
                    )
                    .scrollbar(&self.panel_scroll, ScrollbarAxis::Vertical)
                    .child(tours::mark(Spot::Panel)),
            )
    }
}

/// The head of a block of the Styling and the Document tab.
pub fn block_head(
    icon: &str,
    title: Word,
    hint: Word,
    reset: Option<AnyElement>,
    cx: &App,
) -> impl IntoElement {
    h_flex()
        .w_full()
        .items_start()
        .gap(px(12.0))
        .child(
            div()
                .size(px(32.0))
                .flex_none()
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(ui::RADIUS_MD))
                .bg(cx.theme().muted)
                .child(ui::quiet_icon(icon, cx)),
        )
        .child(
            v_flex()
                .flex_1()
                .min_w_0()
                .child(ui::label(title).line_height(px(20.0)))
                .child(ui::balanced(hint, 12.0, cx)),
        )
        .children(reset)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_panel_has_the_width_that_the_web_app_gives_it() {
        assert_eq!(panel_width(None, 1440.0).round(), 418.0);
        assert_eq!(panel_width(None, 1000.0), 352.0);
        assert_eq!(panel_width(Some(900.0), 1440.0), 640.0);
    }
}
