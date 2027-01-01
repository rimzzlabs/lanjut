//! What a button opens beside it: a menu or a small form. It fades and slides
//! in and out, takes the focus, and gives it back when it closes.

use std::cell::Cell;
use std::collections::HashMap;
use std::rc::Rc;

use gpui::{
    Anchor, AnyElement, App, Bounds, ElementId, FocusHandle, Global, InteractiveElement as _,
    IntoElement, KeyDownEvent, MouseDownEvent, ParentElement as _, Pixels, Point, RenderOnce,
    Styled as _, Window, anchored, canvas, deferred, div, px,
};
use gpui_base::Popup as Host;
use gpui_component::FocusTrapElement as _;

use crate::control::Control;
use crate::motion::{self, Side};

type Content = Rc<dyn Fn(&mut Window, &mut App) -> AnyElement>;
type OnChange = Rc<dyn Fn(bool, &mut Window, &mut App)>;
type OnKey = Rc<dyn Fn(&KeyDownEvent, &mut Window, &mut App)>;

/// The focus is in something that a button opened.
pub const CONTEXT: &str = "Popup";

/// The distance that a menu keeps from the edge of the window.
const MARGIN: f32 = 8.0;

/// Where the button of each popup is, and whether it is open. Only the smoke
/// test keeps this, to press the buttons as a person does.
#[derive(Default)]
pub struct Places(pub HashMap<String, (Bounds<Pixels>, bool)>);

impl Global for Places {}

/// Keeps the place of what it lies in, under this name.
pub fn noted(id: String, open: bool, cx: &App) -> Option<impl IntoElement + use<>> {
    cx.has_global::<Places>().then(|| {
        canvas(
            move |bounds, _, cx| {
                cx.global_mut::<Places>().0.insert(id, (bounds, open));
            },
            |_, (), _, _| {},
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full()
    })
}

struct State {
    open: bool,
    focus: FocusHandle,
    /// The focus of its button. A press with the mouse does not give it, so
    /// the popup gives it when it closes.
    button: FocusHandle,
    /// What had the focus before it opened.
    before: Option<FocusHandle>,
}

#[derive(IntoElement)]
pub struct Popup {
    id: ElementId,
    trigger: Option<Control>,
    /// Where it opens without a button.
    at: Option<Point<Pixels>>,
    anchor: Anchor,
    side: Option<Side>,
    gap: f32,
    open: bool,
    wide: bool,
    takes_focus: bool,
    starts_at_first: bool,
    on_press: bool,
    /// The focus of a button that is somewhere else.
    button: Option<FocusHandle>,
    on_change: Option<OnChange>,
    on_key: Option<OnKey>,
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
            starts_at_first: false,
            on_press: false,
            button: None,
            on_change: None,
            on_key: None,
            content: None,
        }
    }

    pub fn trigger(mut self, trigger: Control) -> Self {
        self.trigger = Some(trigger);
        self
    }

    /// The button that gets the focus back, where it is not the trigger.
    pub fn back_to(mut self, button: &FocusHandle) -> Self {
        self.button = Some(button.clone());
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

    /// Its rows are buttons, and its own keys only go from one to the next.
    pub const fn starts_at_first(mut self) -> Self {
        self.starts_at_first = true;
        self
    }

    /// The button opens it as it goes down, as a menu does on the web. A form
    /// opens on the click.
    pub const fn on_press(mut self) -> Self {
        self.on_press = true;
        self
    }

    pub fn on_open_change(
        mut self,
        change: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(change));
        self
    }

    /// The keys while it is open. The focus is on the popup itself, so nothing
    /// inside its content hears them.
    pub fn on_key(mut self, key: impl Fn(&KeyDownEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_key = Some(Rc::new(key));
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
        let has_button = self.trigger.is_some() || self.button.is_some();
        let state = window.use_keyed_state((self.id.clone(), "popup"), cx, |_, cx| State {
            open: false,
            focus: cx.focus_handle(),
            button: cx.focus_handle(),
            before: None,
        });
        let button = self.button.unwrap_or_else(|| state.read(cx).button.clone());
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
            // The focus goes there in the middle of a frame, and what is drawn
            // already still shows the ring of before.
            window.defer(cx, |window, _| window.refresh());
            // A menu marks its own first row. Anything else that a key opened
            // starts at its first control, as on the web.
            let has_stops = self.starts_at_first || self.on_key.is_none();
            if has_stops && window.last_input_was_keyboard() {
                let list = focus.clone();
                crate::after::draw(window, cx, move |window, cx| {
                    if list.is_focused(window) {
                        window.focus_next(cx);
                        // A note has no control: the focus stays on it.
                        if !list.contains_focused(window, cx) {
                            list.focus(window, cx);
                        }
                    }
                });
            }
        }
        if !open && was && (focused.is_none() || focus.contains_focused(window, cx)) {
            let before = state.update(cx, |state, _| state.before.take());
            let before = if has_button {
                Some(button.clone())
            } else {
                before
            };
            if let Some(before) = before {
                before.focus(window, cx);
            }
        }
        let shown = motion::fade((self.id.clone(), "shown"), open, motion::POP, window, cx);

        let change = self.on_change.unwrap_or_else(|| Rc::new(|_, _, _| {}));
        let button_at = Rc::new(Cell::new(Bounds::default()));
        let side = self.side.unwrap_or(match self.anchor {
            Anchor::BottomLeft | Anchor::BottomCenter | Anchor::BottomRight => Side::Below,
            _ => Side::Above,
        });
        let on_key = self.on_key;
        let content = self.content.filter(|_| open || shown > 0.0).map(|content| {
            let content = motion::with_shown(shown * shown, || content(window, cx));
            let body = div().id("popup-body").key_context(CONTEXT).child(content);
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
                    } else if let Some(on_key) = &on_key {
                        on_key(event, window, cx);
                    }
                })
            } else {
                body
            };
            motion::pop(body.focus_trap("popup-focus", &focus), shown, side, cx)
        });

        if let Some(at) = self.at {
            let margin = crate::visible::margin(MARGIN, window);
            let content = content.map(|content| {
                deferred(
                    anchored()
                        .anchor(self.anchor)
                        .position(at)
                        .snap_to_window_with_margin(margin)
                        .child(div().occlude().child(content)),
                )
                .with_priority(gpui_base::POPUP_PRIORITY)
            });
            return div().children(content).into_any_element();
        }
        let trigger = self.trigger.map(|trigger| {
            let (trigger, by_mouse) = (trigger.track_focus(&button).opens(open), change.clone());
            let on_press = self.on_press;
            let trigger = if on_press {
                trigger.on_press(move |window, cx| by_mouse(!open, window, cx))
            } else {
                trigger
            };
            trigger.on_click(move |event, window, cx| {
                if !on_press || event.is_keyboard() {
                    change(!open, window, cx);
                }
            })
        });
        let noted = noted(self.id.to_string(), open, cx);
        let button = div().relative().w_full().children(trigger).children(noted);
        let mut host = Host::new(self.id, button)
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
