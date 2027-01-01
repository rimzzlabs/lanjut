//! The address behind a company, a project, or a certificate, beside its name
//! while the person edits that name.

use gpui::{
    Anchor, AnyElement, Context, Div, Focusable as _, InteractiveElement as _, IntoElement,
    ParentElement as _, Styled as _, Window, anchored, deferred, div, point, px,
};
use gpui_component::input::Enter;
use lanjut_core::page_text::{Address, kind_of, link_behind, read_line};

use super::{Editor, words};
use crate::copy::editor as copy;
use crate::editor::Input;
use crate::editor::entries::Place as Entry;
use crate::popup::Popup;
use crate::ui::{self, Look};

impl Editor {
    /// Ctrl+K, or Cmd+K on macOS, in a company, a project, or a certificate.
    pub(super) fn show_line_link(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some((entry, key)) = self.entry_behind() else {
            return;
        };
        self.page.link_open = true;
        self.link_input(&entry, key, window, cx);
        if let Some((Input::Line(state), _)) = self.page.inputs.values().next() {
            state.read(cx).focus_handle(cx).focus(window, cx);
        }
        self.repaint(cx);
    }

    pub(super) fn hide_line_link(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.page.link_open = false;
        self.page.inputs.clear();
        self.session.end_step();
        if let Some(field) = self.page_field() {
            field.read(cx).focus().clone().focus(window, cx);
        }
        self.repaint(cx);
    }

    /// The entry whose address the open text prints as a link.
    pub(super) fn entry_behind(&self) -> Option<(Address, &'static str)> {
        let open = self.page.open.as_ref()?;
        let link = link_behind(self.resume(), &open.address)?;
        let Address::Entry { key, .. } = &link else {
            return None;
        };
        let key = *key;
        Some((link, key))
    }

    pub(super) fn link_input(
        &mut self,
        link: &Address,
        key: &'static str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<Div> {
        let Address::Entry { section, entry, .. } = link else {
            return None;
        };
        let kind = kind_of(self.resume(), link)?;
        let place = Entry {
            kind,
            section,
            entry,
        };
        std::mem::swap(&mut self.inputs, &mut self.page.inputs);
        let field = self.text_field(place, key, window, cx);
        std::mem::swap(&mut self.inputs, &mut self.page.inputs);
        Some(field)
    }

    /// The address behind the open text, under its first letter.
    pub(super) fn line_link(&self, window: &Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let (link, key) = self.entry_behind()?;
        let kind = kind_of(self.resume(), &link)?;
        let label = copy::field(kind, key).0;
        let url = read_line(self.resume(), &link).unwrap_or_default();
        let shown = if url.trim().is_empty() {
            words::ADD_LINK.into()
        } else {
            url
        };
        let area = self.page.open.as_ref()?.field.read(cx).page_bounds()?;
        let (editor, content) = (cx.entity(), cx.entity());
        let trigger = ui::small(ui::button("page-link", Look::Ghost, cx))
            .accessibility_label(words::value(&label, &shown))
            .child(
                ui::content()
                    .max_w(px(240.0))
                    .child(ui::plain_icon("link-simple-horizontal", cx))
                    .child(div().min_w_0().truncate().child(shown)),
            );
        let popup = Popup::new("page-link-form")
            .focuses_itself()
            .open(self.page.link_open)
            .on_open_change(move |open, window, cx| {
                editor.update(cx, |this, cx| {
                    if open {
                        this.show_line_link(window, cx);
                    } else {
                        this.hide_line_link(window, cx);
                    }
                });
            })
            .trigger(trigger)
            .content(move |window, cx| {
                content.update(cx, |this, cx| {
                    let input = this.link_input(&link, key, window, cx);
                    ui::popover(cx)
                        .w(px(320.0))
                        .p(px(16.0))
                        .children(input)
                        .capture_action(cx.listener(|this, _: &Enter, window, cx| {
                            cx.stop_propagation();
                            this.hide_line_link(window, cx);
                        }))
                })
            });
        let bar = div()
            .p(px(2.0))
            .rounded(px(ui::RADIUS_MD))
            .border_1()
            .border_color(crate::theme::extra(cx).outline_border)
            .bg(crate::theme::card(cx))
            .shadow(vec![ui::shadow(4.0, 6.0, -1.0, 0.1)])
            .occlude()
            // A press on the button leaves the focus in the text.
            .capture_any_mouse_down(|_, window, _| window.prevent_default())
            .child(popup);
        Some(
            deferred(
                anchored()
                    .anchor(Anchor::TopLeft)
                    .position(area.bottom_left() + point(px(0.0), px(6.0)))
                    .snap_to_window_with_margin(crate::visible::margin(8.0, window))
                    .child(bar),
            )
            .with_priority(1)
            .into_any_element(),
        )
    }
}
