//! What a narrow window shows over the page, as the web app does below its
//! `lg` and `xl` widths: a drawer that rises from below, and the keyboard's way
//! in and out of it.

use std::rc::Rc;

use gpui::{
    AnyElement, App, FocusHandle, InteractiveElement as _, IntoElement, KeyDownEvent,
    ParentElement as _, SharedString, StatefulInteractiveElement as _, Styled as _, Window, div,
    px,
};
use gpui_component::{ActiveTheme as _, FocusTrapElement as _, h_flex, v_flex};

use crate::word::Word::Key;
use crate::{theme, ui};

/// `lg` of the web app.
pub const LG: f32 = 1024.0;
/// `xl` of the web app.
pub const XL: f32 = 1280.0;
/// What stays free over a drawer.
const ABOVE: f32 = 48.0;

pub fn is_below(edge: f32, window: &Window) -> bool {
    f32::from(window.viewport_size().width) < edge
}

pub type Close = Rc<dyn Fn(&mut Window, &mut App)>;

/// The focus of something over the page: it goes in as it opens, and back to
/// where it was as it closes.
pub struct Layer {
    pub focus: FocusHandle,
    before: Option<FocusHandle>,
    shown: bool,
}

impl Layer {
    pub fn new(cx: &App) -> Self {
        Self {
            focus: cx.focus_handle(),
            before: None,
            shown: false,
        }
    }

    /// Call it before each frame.
    pub fn follow(&mut self, shows: bool, window: &mut Window, cx: &mut App) {
        if shows == self.shown {
            return;
        }
        self.shown = shows;
        if shows {
            self.before = window.focused(cx);
            self.focus.focus(window, cx);
        } else if let Some(before) = self.before.take()
            && self.focus.contains_focused(window, cx)
        {
            before.focus(window, cx);
        }
    }
}

pub fn backdrop(cx: &App) -> gpui::Hsla {
    gpui::black().opacity(if theme::extra(cx).dark { 0.4 } else { 0.12 })
}

/// The button with an x in the corner.
pub fn close_button(close: &Close, cx: &App) -> impl IntoElement + use<> {
    let close = close.clone();
    ui::icon_button("close-layer", "x", Key("ui.close"), 32.0, cx)
        .on_click(move |_, window, cx| close(window, cx))
}

/// A drawer over the whole window. A click beside it and Escape close it.
pub fn from_below(
    id: &'static str,
    label: impl Into<SharedString>,
    content: impl IntoElement,
    layer: &FocusHandle,
    close: Close,
    window: &Window,
    cx: &App,
) -> AnyElement {
    let height = window.viewport_size().height - px(ABOVE);
    let (beside, escape) = (close.clone(), close);
    let handle = h_flex().flex_none().h(px(16.0)).justify_center().child(
        div()
            .w(px(100.0))
            .h(px(6.0))
            .rounded_full()
            .bg(cx.theme().muted),
    );
    let panel = v_flex()
        .size_full()
        .overflow_hidden()
        .rounded_t(px(ui::RADIUS_LG))
        .border_t_1()
        .border_color(cx.theme().border)
        .bg(theme::card(cx))
        .shadow(vec![ui::shadow(-10.0, 24.0, -4.0, 0.2)])
        .on_key_down(move |event: &KeyDownEvent, window, cx| {
            if event.keystroke.key == "escape" {
                cx.stop_propagation();
                escape(window, cx);
            }
        })
        .child(handle)
        .child(div().flex_1().min_h_0().w_full().child(content))
        .focus_trap(id, layer);
    v_flex()
        .id(id)
        .role(gpui::Role::Dialog)
        .aria_label(label.into())
        .absolute()
        .inset_0()
        .occlude()
        .bg(backdrop(cx))
        .child(
            div()
                .id("drawer-backdrop")
                .flex_1()
                .w_full()
                .on_click(move |_, window, cx| beside(window, cx)),
        )
        .child(div().w_full().h(height).flex_none().child(panel))
        .into_any_element()
}
