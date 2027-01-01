//! What a narrow window shows over the page, as the web app does below its
//! `lg` and `xl` widths: a drawer that rises from below, and the keyboard's way
//! in and out of it.

use std::rc::Rc;

use gpui::{
    AnyElement, App, DispatchPhase, FocusHandle, InteractiveElement as _, IntoElement,
    KeyDownEvent, MouseButton, MouseMoveEvent, MouseUpEvent, ParentElement as _, SharedString,
    StatefulInteractiveElement as _, Styled as _, Window, canvas, div, prelude::FluentBuilder as _,
    px,
};
use gpui_component::{ActiveTheme as _, FocusTrapElement as _, h_flex, v_flex};

use crate::slide::{Slide, ghost};
use crate::titlebar::STRIP;
use crate::word::Word::Key;
use crate::{motion, theme, ui};

/// `lg` of the web app.
pub const LG: f32 = 1024.0;
/// `xl` of the web app.
pub const XL: f32 = 1280.0;
/// What stays free over a drawer.
const ABOVE: f32 = STRIP + crate::shell::BAR + 4.0;

pub fn is_below(edge: f32, window: &Window) -> bool {
    f32::from(crate::visible::room(window).width) < edge
}

pub type Close = Rc<dyn Fn(&mut Window, &mut App)>;

/// The focus of something over the page. It goes in as the person opens it, and
/// back to where it was as they close it. When only the width of the window
/// takes it away or brings it back, the focus stays in the field that has it.
pub struct Layer {
    pub focus: FocusHandle,
    before: Option<FocusHandle>,
    open: bool,
    shown: bool,
    /// It came back on this frame, maybe with the field that has the focus.
    returned: bool,
    pub slide: Slide,
}

impl Layer {
    pub fn new(cx: &App) -> Self {
        Self {
            focus: cx.focus_handle(),
            before: None,
            open: false,
            shown: false,
            returned: false,
            slide: Slide::default(),
        }
    }

    /// How far it is there in this frame. What the width of the window takes
    /// away or brings back is there at once.
    pub fn share(&self, open: bool, shows: bool, window: &Window, cx: &App) -> Option<f32> {
        let at_once = shows != open || self.returned;
        self.slide.frame(shows, at_once, window, cx)
    }

    fn take(&mut self, window: &mut Window, cx: &mut App) {
        self.before = window.focused(cx);
        self.focus.focus(window, cx);
    }

    /// Call it before each frame. `open` is what the person chose, and `shows`
    /// whether it is on the screen too.
    pub fn follow(&mut self, open: bool, shows: bool, window: &mut Window, cx: &mut App) {
        let opened = open && !std::mem::replace(&mut self.open, open);
        let has_focus = self.focus.contains_focused(window, cx);
        if shows == self.shown {
            // The frame that it came back with is drawn now.
            if std::mem::take(&mut self.returned) && shows && !has_focus {
                self.take(window, cx);
            }
            return;
        }
        self.shown = shows;
        self.returned = shows && !opened;
        if self.returned {
            window.defer(cx, |window, _| window.refresh());
        } else if shows {
            self.take(window, cx);
        } else {
            let before = self.before.take();
            if open || !has_focus {
                return;
            }
            // What goes out is still drawn, and must not keep the keyboard.
            match before {
                Some(before) => before.focus(window, cx),
                None => window.blur(cx),
            }
        }
    }

    /// Its page went away, and it may still be open there.
    pub fn leave(&mut self) {
        self.shown = false;
        self.returned = false;
        self.before = None;
        self.slide.reset();
    }
}

/// The web dims the page by 10 percent and blurs it. There is no blur here, so
/// it is a little darker.
pub fn backdrop() -> gpui::Hsla {
    gpui::black().opacity(0.12)
}

/// How far the close button of a sheet stands from the right. Under the strip
/// with the buttons of the window it stands beside the column of their x, so
/// that a click for one never meets the other. With no strip it keeps the
/// corner that the web gives it.
pub const fn aside(corner: f32) -> f32 {
    if STRIP > 0.0 { 48.0 } else { corner }
}

/// The button with an x in the corner.
pub fn close_button(close: &Close, cx: &App) -> impl IntoElement + use<> {
    let close = close.clone();
    ui::icon_button("close-layer", "x", Key("ui.close"), 32.0, cx)
        .on_click(move |_, window, cx| close(window, cx))
}

/// What a drawer shows, and how it closes.
pub struct Drawer {
    pub id: &'static str,
    pub label: SharedString,
    pub content: AnyElement,
    pub close: Close,
    /// Whether it is open. If not, it is on its way out.
    pub open: bool,
    /// How far it is there.
    pub share: f32,
}

/// The upper part of a drawer, where a drag pulls it down.
const GRIP: f32 = 64.0;

/// Follows the pointer while it pulls a drawer.
fn pulled(slide: &Slide, height: f32, close: &Close) -> impl IntoElement + use<> {
    let (slide, close) = (slide.clone(), close.clone());
    canvas(
        |_, _, _| {},
        move |_, (), window, _| {
            let moving = slide.clone();
            window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
                let now = cx.background_executor().now();
                if phase == DispatchPhase::Capture
                    && event.pressed_button == Some(MouseButton::Left)
                    && moving.pull(event.position.y.into(), height, now)
                {
                    cx.stop_propagation();
                    window.refresh();
                }
            });
            window.on_mouse_event(move |_: &MouseUpEvent, phase, window, cx| {
                if phase != DispatchPhase::Capture {
                    return;
                }
                if let Some(closes) = slide.let_go(height) {
                    cx.stop_propagation();
                    if closes {
                        close(window, cx);
                    }
                    window.refresh();
                }
            });
        },
    )
    .absolute()
    .size_0()
}

/// A drawer over the whole window. A click beside it, Escape, and a drag down
/// close it.
pub fn from_below(
    drawer: Drawer,
    focus: &FocusHandle,
    slide: &Slide,
    window: &Window,
    cx: &App,
) -> AnyElement {
    let Drawer {
        close, open, share, ..
    } = drawer;
    let page = crate::visible::area(window);
    let height = page.size.height - px(ABOVE);
    let grip_ends = page.top() + px(ABOVE + GRIP);
    let (beside, escape) = (close.clone(), close.clone());
    let handle = h_flex()
        .flex_none()
        .h(px(16.0))
        .justify_center()
        .cursor_grab()
        .child(
            div()
                .w(px(100.0))
                .h(px(6.0))
                .rounded_full()
                .bg(cx.theme().muted),
        );
    let grip = slide.clone();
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
        .on_mouse_down(MouseButton::Left, move |event, _, cx| {
            let y = event.position.y;
            if y < grip_ends {
                grip.take(y.into(), cx.background_executor().now());
            }
        })
        .child(handle)
        .child(div().flex_1().min_h_0().w_full().child(drawer.content));
    let panel = if open {
        panel.focus_trap(drawer.id, focus).into_any_element()
    } else {
        panel.into_any_element()
    };
    let down = motion::distance(height.into(), share, cx).round();
    let still = cx.reduce_motion();
    let layer = v_flex()
        .id(drawer.id)
        .role(gpui::Role::Dialog)
        .aria_label(drawer.label)
        .absolute()
        .inset_0()
        .when(open, gpui::InteractiveElement::occlude)
        .overflow_hidden()
        .bg(backdrop().alpha(backdrop().a * share))
        .when(open, |this| {
            this.child(pulled(slide, height.into(), &close))
        })
        .child(
            div()
                .id("drawer-backdrop")
                .flex_1()
                .w_full()
                .on_click(move |_, window, cx| beside(window, cx)),
        )
        .child(
            div()
                .relative()
                .top(px(down))
                .when(still, |this| this.opacity(share))
                .w_full()
                .h(height)
                .flex_none()
                .child(panel),
        );
    ghost(layer, !open).into_any_element()
}

/// How far a sheet from the right still has to go.
const WAY: f32 = 120.0;

/// A sheet at the right side of the window, on a backdrop. A click beside it
/// closes it. It begins under what `top` keeps free.
pub fn from_right(
    drawer: Drawer,
    (width, top): (f32, f32),
    focus: &FocusHandle,
    cx: &App,
) -> AnyElement {
    let Drawer {
        close, open, share, ..
    } = drawer;
    let (beside, escape) = (close.clone(), close);
    let panel = v_flex()
        .size_full()
        .border_l_1()
        .border_color(cx.theme().border)
        .bg(theme::card(cx))
        .shadow(vec![ui::shadow(10.0, 24.0, -4.0, 0.2)])
        .on_key_down(move |event: &KeyDownEvent, window, cx| {
            if event.keystroke.key == "escape" {
                cx.stop_propagation();
                escape(window, cx);
            }
        })
        .child(drawer.content);
    let panel = if open {
        panel.focus_trap("sheet", focus).into_any_element()
    } else {
        panel.into_any_element()
    };
    let off = motion::distance(WAY.min(width), share, cx).round();
    let layer = h_flex()
        .id(drawer.id)
        .role(gpui::Role::Dialog)
        .aria_label(drawer.label)
        .absolute()
        .inset_0()
        .when(open, gpui::InteractiveElement::occlude)
        .overflow_hidden()
        .pt(px(top))
        .bg(backdrop().alpha(backdrop().a * share))
        .child(
            div()
                .id("sheet-backdrop")
                .flex_1()
                .h_full()
                .on_click(move |_, window, cx| beside(window, cx)),
        )
        .child(
            div()
                .relative()
                .left(px(off))
                .opacity((share * 1.4).clamp(0.0, 1.0))
                .w(px(width))
                .h_full()
                .flex_none()
                .child(panel),
        );
    ghost(layer, !open).into_any_element()
}
