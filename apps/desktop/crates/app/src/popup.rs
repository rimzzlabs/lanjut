//! What a button opens beside it: a menu or a small form. It fades and slides
//! in and out, takes the focus, and gives it back when it closes.

use std::cell::Cell;
use std::rc::Rc;

use gpui::{
    Anchor, AnyElement, App, Bounds, ElementId, FocusHandle, InteractiveElement as _, IntoElement,
    KeyDownEvent, MouseDownEvent, ParentElement as _, Pixels, Point, RenderOnce, Styled as _,
    Window, anchored, deferred, div, px,
};
use gpui_base::Popup as Host;
use gpui_component::{FocusTrapElement as _, Selectable as _, button::Button};

use crate::motion::{self, Side};

type Content = Rc<dyn Fn(&mut Window, &mut App) -> AnyElement>;
type OnChange = Rc<dyn Fn(bool, &mut Window, &mut App)>;

/// The distance that a menu keeps from the edge of the window.
const MARGIN: f32 = 8.0;

struct State {
    open: bool,
    focus: FocusHandle,
    /// What had the focus before it opened.
    before: Option<FocusHandle>,
}

#[derive(IntoElement)]
pub struct Popup {
    id: ElementId,
    trigger: Option<Button>,
    /// Where it opens without a button.
    at: Option<Point<Pixels>>,
    anchor: Anchor,
    side: Option<Side>,
    gap: f32,
    open: bool,
    wide: bool,
    takes_focus: bool,
    on_change: Option<OnChange>,
    content: Option<Content>,
}

impl Popup {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            trigger: None,
            at: None,
            anchor: Anchor::TopLeft,
            side: None,
            gap: 4.0,
            open: false,
            wide: false,
            takes_focus: true,
            on_change: None,
            content: None,
        }
    }

    pub fn trigger(mut self, trigger: Button) -> Self {
        self.trigger = Some(trigger);
        self
    }

    pub const fn at(mut self, at: Point<Pixels>) -> Self {
        self.at = Some(at);
        self
    }

    pub const fn anchor(mut self, anchor: Anchor) -> Self {
        self.anchor = anchor;
        self
    }

    /// The side that its button is at, where the anchor does not say it.
    pub const fn button_on(mut self, side: Side) -> Self {
        self.side = Some(side);
        self
    }

    pub const fn gap(mut self, gap: f32) -> Self {
        self.gap = gap;
        self
    }

    pub const fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// The button takes the whole width of its place.
    pub const fn wide(mut self) -> Self {
        self.wide = true;
        self
    }

    /// The content focuses a field of its own.
    pub const fn focuses_itself(mut self) -> Self {
        self.takes_focus = false;
        self
    }

    pub fn on_open_change(
        mut self,
        change: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(change));
        self
    }

    pub fn content<E: IntoElement>(
        mut self,
        content: impl Fn(&mut Window, &mut App) -> E + 'static,
    ) -> Self {
        self.content = Some(Rc::new(move |window, cx| {
            content(window, cx).into_any_element()
        }));
        self
    }
}

impl RenderOnce for Popup {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let open = self.open;
        let state = window.use_keyed_state((self.id.clone(), "popup"), cx, |_, cx| State {
            open: false,
            focus: cx.focus_handle(),
            before: None,
        });
        let focused = window.focused(cx);
        let focus = state.read(cx).focus.clone();
        let was = state.update(cx, |state, _| {
            if !open && !state.open {
                state.before.clone_from(&focused);
            }
            std::mem::replace(&mut state.open, open)
        });
        if open && !was && self.takes_focus {
            focus.focus(window, cx);
        }
        if !open
            && was
            && (focused.is_none() || focus.contains_focused(window, cx))
            && let Some(before) = state.update(cx, |state, _| state.before.take())
        {
            before.focus(window, cx);
        }
        let shown = motion::fade((self.id.clone(), "shown"), open, motion::POP, window, cx);

        let change = self.on_change.unwrap_or_else(|| Rc::new(|_, _, _| {}));
        let button_at = Rc::new(Cell::new(Bounds::default()));
        let side = self.side.unwrap_or(match self.anchor {
            Anchor::BottomLeft | Anchor::BottomCenter | Anchor::BottomRight => Side::Below,
            _ => Side::Above,
        });
        let content = self.content.filter(|_| open || shown > 0.0).map(|content| {
            let content = content(window, cx);
            let body = div().id("popup-body").child(content);
            // What fades out takes no more clicks and no keys.
            let body = if open {
                let (outside, escape) = (change.clone(), change.clone());
                let button_at = button_at.clone();
                body.on_mouse_down_out(move |event: &MouseDownEvent, window, cx| {
                    // The button closes it with its own click.
                    if !button_at.get().contains(&event.position) {
                        outside(false, window, cx);
                    }
                })
                .on_key_down(move |event: &KeyDownEvent, window, cx| {
                    if event.keystroke.key == "escape" {
                        cx.stop_propagation();
                        escape(false, window, cx);
                    }
                })
            } else {
                body
            };
            motion::pop(body.focus_trap("popup-focus", &focus), shown, side, cx)
        });

        if let Some(at) = self.at {
            let content = content.map(|content| {
                deferred(
                    anchored()
                        .anchor(self.anchor)
                        .position(at)
                        .snap_to_window_with_margin(px(MARGIN))
                        .child(div().occlude().child(content)),
                )
                .with_priority(gpui_base::POPUP_PRIORITY)
            });
            return div().children(content).into_any_element();
        }
        let trigger = self.trigger.map(|trigger| {
            trigger
                .open(open)
                .on_click(move |_, window, cx| change(!open, window, cx))
        });
        let mut host = Host::new(self.id, div().w_full().children(trigger))
            .anchor(self.anchor)
            .offset(px(self.gap))
            .on_position(move |_, button| button_at.set(button));
        if self.wide {
            host = host.w_full();
        }
        if let Some(content) = content {
            host = host.content(content);
        }
        host.into_any_element()
    }
}
