//! Below `xl` there is no side panel. An Edit button beside the floating bar
//! opens the same forms in a sheet at the right.

use std::rc::Rc;

use gpui::{
    AnyElement, Context, InteractiveElement as _, IntoElement as _, KeyDownEvent,
    ParentElement as _, StatefulInteractiveElement as _, Styled as _, Window, div, px,
};
use gpui_component::{ActiveTheme as _, h_flex, v_flex};

use super::{CONTEXT, Editor, Redo, Save, Undo};
use crate::drawer::{self, Close, XL};
use crate::ui::{self, Look};
use crate::word::Word::Key;
use crate::{icons, theme};

/// `sm:max-w-lg` of the sheet. Three quarters of the narrowest window are more.
pub(super) const SHEET: f32 = 512.0;

impl Editor {
    pub(super) fn is_narrow(window: &Window) -> bool {
        drawer::is_below(XL, window)
    }

    /// Whether the sheet with the forms shows.
    pub fn shows_forms(&self, window: &Window, cx: &gpui::App) -> bool {
        self.forms_open && Self::is_narrow(window) && !self.is_coding(cx) && !self.is_frozen()
    }

    pub const fn forms_focus(&self) -> &gpui::FocusHandle {
        &self.forms_layer.focus
    }

    pub fn open_forms(&mut self, open: bool, cx: &mut Context<Self>) {
        self.forms_open = open;
        if !open {
            self.session.end_step();
            self.date_open = None;
        }
        cx.notify();
    }

    pub(super) fn edit_button(
        &self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let shows = Self::is_narrow(window) && !self.is_coding(cx);
        shows.then(|| {
            let label = Key("editor.chrome.edit");
            ui::button("edit-forms", Look::Primary, cx)
                .h(px(40.0))
                .accessibility_label(label)
                .child(
                    ui::content()
                        .child(icons::icon("pencil-simple").text_color(gpui::white()))
                        .child(label),
                )
                .on_click(cx.listener(|this, _, _, cx| this.open_forms(true, cx)))
                .into_any_element()
        })
    }

    /// Its page went away, and the forms may still be open there.
    pub fn leave_forms(&mut self) {
        self.forms_layer.leave();
    }

    /// The keys of the editor work only while the focus is in it. A field that
    /// left the screen takes the focus with it, so the editor gets it.
    fn catch_focus(&self, window: &mut Window, cx: &mut Context<Self>) {
        let lost = |window: &Window, cx: &gpui::App| {
            let focused = window.focused(cx);
            focused.is_none_or(|focused| !focused.is_rendered(window))
        };
        if !lost(window, cx) || self.focus.is_focused(window) {
            return;
        }
        let editor = self.focus.clone();
        let had = window.focused(cx);
        // What gets the focus on this frame is not lost.
        window.defer(cx, move |window, cx| {
            if lost(window, cx) && window.focused(cx) == had && editor.is_rendered(window) {
                editor.focus(window, cx);
            }
        });
    }

    /// `covered`: something else over the page has the keyboard.
    pub fn forms_sheet(
        &mut self,
        covered: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        if self.is_frozen() {
            self.forms_open = false;
        }
        let shows = self.shows_forms(window, cx);
        if !covered {
            self.forms_layer.follow(self.forms_open, shows, window, cx);
            if !self.is_frozen() {
                self.catch_focus(window, cx);
            }
        }
        if !shows {
            return None;
        }
        let editor = cx.weak_entity();
        let close: Close = Rc::new(move |_, cx| {
            editor
                .update(cx, |this, cx| this.open_forms(false, cx))
                .ok();
        });
        let (beside, escape) = (close.clone(), close.clone());
        let panel = v_flex()
            .size_full()
            .border_l_1()
            .border_color(cx.theme().border)
            .bg(theme::card(cx))
            .shadow(vec![ui::shadow(10.0, 24.0, -4.0, 0.2)])
            .key_context(CONTEXT)
            .on_action(cx.listener(|this, _: &Undo, window, cx| this.undo(window, cx)))
            .on_action(cx.listener(|this, _: &Redo, window, cx| this.redo(window, cx)))
            .on_action(|_: &gpui_component::input::Undo, _, _| {})
            .on_action(|_: &gpui_component::input::Redo, _, _| {})
            .on_action(cx.listener(|this, _: &Save, _, cx| {
                this.save(cx);
            }))
            .on_action(cx.listener(Self::paste_photo))
            .on_key_down(move |event: &KeyDownEvent, window, cx| {
                if event.keystroke.key == "escape" {
                    cx.stop_propagation();
                    escape(window, cx);
                }
            })
            // The tabs start below the close button, as on the web.
            .child(
                h_flex()
                    .flex_none()
                    .h(px(56.0))
                    .px(px(12.0))
                    .justify_end()
                    .child(drawer::close_button(&close, cx)),
            )
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .child(self.panel_body(window, cx)),
            );
        let panel =
            gpui_component::FocusTrapElement::focus_trap(panel, "forms", &self.forms_layer.focus);
        Some(
            h_flex()
                .id("forms-sheet")
                .role(gpui::Role::Dialog)
                .aria_label(Key("editor.chrome.editorTitle"))
                .aria_description(Key("editor.chrome.editorDescription"))
                .absolute()
                .inset_0()
                .occlude()
                .bg(drawer::backdrop(cx))
                .child(
                    div()
                        .id("forms-backdrop")
                        .flex_1()
                        .h_full()
                        .on_click(move |_, window, cx| beside(window, cx)),
                )
                .child(div().w(px(SHEET)).h_full().flex_none().child(panel))
                .into_any_element(),
        )
    }
}
