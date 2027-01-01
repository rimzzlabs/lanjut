//! The buttons of a rich text field, the bubble at its selection, and the
//! popover that sets a link.

use gpui::{
    Anchor, Context, Entity, InteractiveElement as _, IntoElement, ParentElement as _, Styled as _,
    Window, anchored, deferred, div, point, prelude::FluentBuilder as _, px,
};
use gpui_component::{
    ActiveTheme as _, h_flex,
    input::{InputEvent, InputState},
    v_flex,
};
use lanjut_core::rich_edit::{Kind, Mark};

use super::RichField;
use crate::copy::editor::rich as text;
use crate::popup::Popup;
use crate::theme;
use crate::ui::{self, Look};

impl RichField {
    pub(super) fn on_link_input(
        &mut self,
        _: &Entity<InputState>,
        event: &InputEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if matches!(event, InputEvent::PressEnter { .. }) && self.link_open.is_some() {
            self.apply_link(window, cx);
        }
    }

    pub fn show_link(&mut self, bubble: Option<bool>, window: &mut Window, cx: &mut Context<Self>) {
        self.link_open = bubble;
        if bubble.is_some() {
            let address = self.text.link_at(&self.selection);
            let address = address.map_or_else(String::new, |(_, href)| href.to_string());
            self.link.update(cx, |link, cx| {
                link.set_value(address, window, cx);
                link.focus(window, cx);
            });
        }
        cx.notify();
    }

    fn set_link(&mut self, address: Option<&str>, window: &mut Window, cx: &mut Context<Self>) {
        let link = self.text.link_at(&self.selection);
        let range = link.map_or_else(|| self.selection.clone(), |(range, _)| range);
        self.text.set_link(range, address);
        self.link_open = None;
        self.focus.focus(window, cx);
        self.changed(window, cx);
    }

    pub fn apply_link(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let address = self.link.read(cx).value().trim().to_owned();
        // An address with no scheme is a web address.
        let lower = address.to_lowercase();
        let whole = ["http://", "https://", "mailto:"]
            .iter()
            .any(|scheme| lower.starts_with(scheme));
        let address = if whole || address.is_empty() {
            address
        } else {
            format!("https://{address}")
        };
        let address = (!address.is_empty()).then_some(address.as_str());
        self.set_link(address, window, cx);
    }

    fn link_form(&mut self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let linked = self.text.link_at(&self.selection).is_some();
        ui::popover(cx)
            .w(px(256.0))
            .p(px(8.0))
            .gap(px(8.0))
            .child(
                h_flex()
                    .gap(px(8.0))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .child(ui::field(&self.link, text::LINK, cx)),
                    )
                    .child(
                        ui::small(ui::plain("apply-link", Look::Primary, text::APPLY, cx))
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.apply_link(window, cx);
                            })),
                    ),
            )
            .when(linked, |this| {
                this.child(
                    ui::small(ui::menu_row(
                        "remove-link",
                        ui::plain_icon("link-simple-horizontal-break", cx),
                        text::REMOVE_LINK,
                        cx,
                    ))
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.set_link(None, window, cx);
                    })),
                )
            })
    }

    fn link_button(&self, bubble: bool, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let linked = self.text.link_at(&self.selection).is_some();
        let (field, form) = (cx.entity(), cx.entity());
        let id = if bubble { "bubble-link" } else { "link" };
        Popup::new(("link-popover", usize::from(bubble)))
            .focuses_itself()
            .open(self.link_open == Some(bubble))
            .on_open_change(move |open, window, cx| {
                let next = open.then_some(bubble);
                field.update(cx, |this, cx| this.show_link(next, window, cx));
            })
            .trigger(ui::toggle(
                id,
                "link-simple-horizontal",
                text::LINK,
                linked,
                cx,
            ))
            .content(move |_, cx| form.update(cx, |this, cx| this.link_form(cx)))
    }

    fn mark_button(
        &self,
        bubble: bool,
        mark: Mark,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let (id, icon, label) = match mark {
            Mark::Bold => ("bold", "text-b", text::BOLD),
            Mark::Italic => ("italic", "text-italic", text::ITALIC),
            Mark::Underline => ("underline", "text-underline", text::UNDERLINE),
        };
        ui::toggle((id, usize::from(bubble)), icon, label, self.is_on(mark), cx)
            .on_click(cx.listener(move |this, _, window, cx| this.toggle(mark, window, cx)))
    }

    fn underline_button(
        &self,
        bubble: bool,
        cx: &mut Context<Self>,
    ) -> Option<impl IntoElement + use<>> {
        self.underlines
            .then(|| self.mark_button(bubble, Mark::Underline, cx))
    }

    fn list_button(&self, kind: Kind, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let (id, icon, label) = if kind == Kind::Bullet {
            ("bullets", "list-bullets", text::BULLETS)
        } else {
            ("numbers", "list-numbers", text::NUMBERS)
        };
        let on = self.text.is_kind(&self.selection, kind);
        ui::toggle(id, icon, label, on, cx)
            .on_click(cx.listener(move |this, _, window, cx| this.toggle_list(kind, window, cx)))
    }

    pub(super) fn toolbar(&self, _: &Window, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let history = |id, icon, label, on: bool, cx: &mut Context<Self>| {
            ui::enabled(ui::toggle(id, icon, label, false, cx), on)
        };
        h_flex()
            .h(px(30.0))
            .w_full()
            .p(px(2.0))
            .gap(px(2.0))
            .rounded(px(ui::RADIUS_MD))
            .border_1()
            .border_color(theme::extra(cx).outline_border)
            .child(
                history(
                    "undo",
                    "arrow-u-up-left",
                    text::UNDO,
                    self.history.can_undo(),
                    cx,
                )
                .on_click(cx.listener(|this, _, window, cx| this.undo(window, cx))),
            )
            .child(
                history(
                    "redo",
                    "arrow-u-up-right",
                    text::REDO,
                    self.history.can_redo(),
                    cx,
                )
                .on_click(cx.listener(|this, _, window, cx| this.redo(window, cx))),
            )
            .child(
                div()
                    .w(px(1.0))
                    .h(px(16.0))
                    .mx(px(2.0))
                    .bg(cx.theme().border),
            )
            .child(self.mark_button(false, Mark::Bold, cx))
            .child(self.mark_button(false, Mark::Italic, cx))
            .children(self.underline_button(false, cx))
            .child(self.list_button(Kind::Bullet, cx))
            .child(self.list_button(Kind::Number, cx))
            .child(self.link_button(false, cx))
    }

    /// The marks at the selection, as long as something is selected.
    pub(super) fn bubble(
        &self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<impl IntoElement + use<>> {
        let shown = self.focus.is_focused(window) || self.link_open == Some(true);
        if self.selection.is_empty() || self.dragging || !shown {
            return None;
        }
        let (_, bounds) = self.layout.as_ref()?;
        let (from, to) = (
            self.point_of(self.selection.start)?,
            self.point_of(self.selection.end)?,
        );
        let middle = if from.y == to.y {
            (from.x + to.x) / 2.0
        } else {
            bounds.size.width / 2.0
        };
        let top = bounds.origin.y + from.y;
        // It stays out of the way when the selection scrolled out of the box.
        let view = self.scroll.bounds();
        if self.page.is_none() && (top < view.top() || top > view.bottom()) {
            return None;
        }
        let bar = h_flex()
            .p(px(2.0))
            .gap(px(2.0))
            .rounded(px(ui::RADIUS_MD))
            .border_1()
            .border_color(theme::extra(cx).outline_border)
            .bg(theme::card(cx))
            .shadow(vec![ui::shadow(4.0, 6.0, -1.0, 0.1)])
            .occlude()
            .child(self.mark_button(true, Mark::Bold, cx))
            .child(self.mark_button(true, Mark::Italic, cx))
            .children(self.underline_button(true, cx))
            .child(self.link_button(true, cx));
        Some(
            deferred(
                anchored()
                    .anchor(Anchor::BottomCenter)
                    .position(point(bounds.origin.x + middle, top - px(6.0)))
                    .snap_to_window_with_margin(crate::visible::margin(8.0, window))
                    .child(v_flex().child(bar)),
            )
            .with_priority(1),
        )
    }
}
