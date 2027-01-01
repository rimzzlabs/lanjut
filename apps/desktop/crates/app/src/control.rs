//! The button of this app. It is the one of the component library, and its
//! colors go over to the hovered ones and back instead of a jump. A press
//! moves it down by a pixel, as on the web.

use std::cell::Cell;
use std::rc::Rc;

use gpui::{
    AbsoluteLength, AnyElement, App, ClickEvent, Context, DefiniteLength, DispatchPhase, ElementId,
    Entity, FocusHandle, Hsla, InteractiveElement, Interactivity, IntoElement, MouseButton,
    MouseExitEvent, MouseMoveEvent, ParentElement, RenderOnce, ScrollEvent, SharedString,
    StyleRefinement, Styled, Window, canvas, linear_color_stop, linear_gradient,
    prelude::FluentBuilder as _, px,
};
use gpui_component::{
    ActiveTheme as _, Disableable, FocusableExt, Selectable as _,
    button::{Button, ButtonCustomVariant, ButtonVariants as _},
};

use crate::bar::{self, Text};
use crate::ui::Look;
use crate::{motion, theme};

#[derive(IntoElement)]
pub struct Control {
    id: ElementId,
    look: Look,
    button: Button,
    is_off: bool,
    is_open: bool,
    /// It opens something over the page, and stays where it is when pressed.
    is_steady: bool,
    /// The color of its text at rest, when the pointer changes it.
    quiet: Option<Hsla>,
    /// The color of its text under the pointer.
    inked: Option<Hsla>,
    is_quiet: bool,
    says: Option<Text>,
    over: Option<Hsla>,
    edge: Option<Hsla>,
    is_row: bool,
    focus: Option<FocusHandle>,
    takes_focus: bool,
}

impl Control {
    pub fn new(id: impl Into<ElementId>, look: Look) -> Self {
        let id = id.into();
        Self {
            button: Button::new(id.clone()),
            id,
            look,
            is_off: false,
            is_open: false,
            is_steady: false,
            quiet: None,
            inked: None,
            is_quiet: false,
            says: None,
            over: None,
            edge: None,
            is_row: false,
            takes_focus: false,
            focus: None,
        }
    }

    fn with(mut self, change: impl FnOnce(Button) -> Button) -> Self {
        self.button = change(self.button);
        self
    }

    pub fn on_click(self, act: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.with(|button| button.on_click(act))
    }

    /// A press gives it the focus, as on the web. The button of the library
    /// leaves the focus where it was, so without this the next key goes on
    /// from there. Each button that opens a dialog, a sheet, or a drawer needs
    /// it, because that gives the focus back to what had it before. A button
    /// for the text in use must not have it.
    pub const fn takes_focus(mut self) -> Self {
        self.takes_focus = true;
        self
    }

    /// Acts as the left button of the mouse goes down.
    pub fn on_press(self, act: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        let is_off = self.is_off;
        self.with(|button| {
            button.capture_any_mouse_down(move |event, window, cx| {
                if event.button == MouseButton::Left && !is_off {
                    act(window, cx);
                }
            })
        })
    }

    pub fn tooltip(self, text: impl Into<SharedString>) -> Self {
        self.with(|button| button.tooltip(text))
    }

    pub fn accessibility_label(self, label: impl Into<SharedString>) -> Self {
        self.with(|button| button.accessibility_label(label))
    }

    pub fn toggled(self, on: bool) -> Self {
        self.with(|button| button.toggled(on))
    }

    pub fn track_focus(mut self, focus: &FocusHandle) -> Self {
        self.focus = Some(focus.clone());
        self
    }

    /// It stands in a bar and says this. When it does not show the whole word,
    /// its tooltip has it.
    pub fn says(mut self, text: Text) -> Self {
        let full = text.says.full.clone();
        self.says = Some(text);
        self.accessibility_label(full)
    }

    /// Its text is muted, and only the pointer gives it its full color.
    pub const fn quiet(mut self) -> Self {
        self.is_quiet = true;
        self
    }

    /// The same with another color at rest than the muted one.
    pub const fn quiet_in(mut self, color: Hsla) -> Self {
        self.quiet = Some(color);
        self
    }

    pub const fn inked(mut self, color: Hsla) -> Self {
        self.inked = Some(color);
        self
    }

    /// Its ground under the pointer, when it is not the one of its look.
    pub const fn over(mut self, ground: Hsla) -> Self {
        self.over = Some(ground);
        self
    }

    /// The color of its border under the pointer.
    pub const fn edge(mut self, color: Hsla) -> Self {
        self.edge = Some(color);
        self
    }

    /// A row of a list: it does not move when pressed, and the keyboard gives
    /// it the ground of the pointer and a ring inside its edge.
    pub const fn row(mut self) -> Self {
        self.is_row = true;
        self.is_steady = true;
        self
    }

    /// It stays where it is when pressed.
    pub const fn steady(mut self) -> Self {
        self.is_steady = true;
        self
    }

    /// It opens what is over the page, which is there now or not.
    pub fn opens(mut self, open: bool) -> Self {
        self.is_open = open;
        self.is_steady = true;
        self
    }
}

impl Disableable for Control {
    fn disabled(mut self, disabled: bool) -> Self {
        self.is_off = disabled;
        self.with(|button| button.disabled(disabled))
    }
}

impl Styled for Control {
    fn style(&mut self) -> &mut StyleRefinement {
        self.button.style()
    }
}

impl ParentElement for Control {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.button.extend(elements);
    }
}

impl InteractiveElement for Control {
    fn interactivity(&mut self) -> &mut Interactivity {
        self.button.interactivity()
    }
}

/// The color of the text, of the ground, and of the ground under the pointer.
fn colors(look: Look, cx: &App) -> (Hsla, Hsla, Hsla) {
    let colors = theme::extra(cx);
    let theme = cx.theme();
    let clear = gpui::transparent_black();
    match look {
        Look::Primary => (gpui::white(), theme.primary, theme.primary),
        Look::Outline => (theme.foreground, colors.outline, colors.outline_hover),
        Look::Ghost => (theme.foreground, clear, colors.ghost_hover),
        Look::Bare => (theme.foreground, clear, clear),
        Look::Link => (theme.link, clear, clear),
        Look::Danger => {
            let red = theme.danger;
            let ground = if colors.dark { 0.2 } else { 0.1 };
            (red, red.opacity(ground), red.opacity(ground + 0.1))
        }
    }
}

pub(crate) fn note(on: bool) -> impl FnOnce(&mut bool, &mut Context<bool>) {
    move |hovered, cx| {
        *hovered = on;
        cx.notify();
    }
}

/// Hears that the pointer is no longer over the button. The tooltip has the
/// one listener that a button can have for this, so each move is first taken
/// as one beside the button, until the button says that it is on it.
pub(crate) fn leaves(here: Rc<Cell<bool>>, hovered: Entity<bool>) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |_, (), window, cx| {
            if !*hovered.read(cx) {
                return;
            }
            let gone = hovered.clone();
            window.on_mouse_event(move |_: &MouseMoveEvent, phase, window, cx| {
                if phase != DispatchPhase::Capture {
                    return;
                }
                here.set(false);
                let (here, hovered) = (here.clone(), hovered.clone());
                window.defer(cx, move |_, cx| {
                    if !here.get() {
                        hovered.update(cx, note(false));
                    }
                });
            });
            // What scrolls away under the pointer, or a pointer that leaves
            // the window, makes no move.
            let left = gone.clone();
            window.on_mouse_event(move |_: &ScrollEvent, _, _, cx| {
                gone.update(cx, note(false));
            });
            window.on_mouse_event(move |_: &MouseExitEvent, _, _, cx| {
                left.update(cx, note(false));
            });
        },
    )
    .absolute()
    .size_0()
}

/// Gives a button that has no border one inside its edge. Its padding shrinks
/// by as much, so nothing in it moves.
fn lined(mut button: Button, width: f32, color: Hsla) -> Button {
    let style = button.style();
    if style.border_widths.top.is_some() {
        return button;
    }
    let less = |side: &mut Option<DefiniteLength>| {
        if let Some(DefiniteLength::Absolute(AbsoluteLength::Pixels(room))) = side {
            *room = (*room - px(width)).max(px(0.0));
        }
    };
    let padding = &mut style.padding;
    less(&mut padding.left);
    less(&mut padding.right);
    less(&mut padding.top);
    less(&mut padding.bottom);
    button.border(px(width)).border_color(color)
}

impl RenderOnce for Control {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let hidden = self.says.as_ref().and_then(|text| text.hidden(window));
        let id = self.id.clone();
        let focus = self.focus.unwrap_or_else(|| {
            let key = (self.id.clone(), "focus");
            let own = window.use_keyed_state(key, cx, |_, cx| cx.focus_handle());
            own.read(cx).clone()
        });
        let pressed = (self.takes_focus && !self.is_off).then(|| focus.clone());
        let is_marked = focus.is_focused(window) && window.last_input_was_keyboard();
        let hovered = window.use_keyed_state((self.id.clone(), "hovered"), cx, |_, _| false);
        let is_on_row = self.is_row && is_marked;
        let on = !self.is_off && (self.is_open || is_on_row || *hovered.read(cx));
        let key = (self.id, "hover");
        let share = motion::fade(key, on, motion::TOUCH, window, cx);
        let (mut ink, ground, under) = colors(self.look, cx);
        let under = self.over.unwrap_or(under);
        let quiet = self.is_quiet.then_some(cx.theme().muted_foreground);
        if let Some(quiet) = self.quiet.or(quiet) {
            ink = theme::mixed(quiet, self.inked.unwrap_or(ink), share);
        }
        let mut button = self.button.track_focus(&focus);
        let padding = &button.style().padding;
        let side = |side: &Option<DefiniteLength>| match side {
            Some(DefiniteLength::Absolute(AbsoluteLength::Pixels(side))) => f32::from(*side),
            _ => 0.0,
        };
        let sides = (side(&padding.left), side(&padding.right));
        let placed = bar::place(&id, cx);
        let noted = self.says.as_ref().and_then(|_| bar::note(&id, sides, cx));
        // The library draws the ring, and colors a border only if there is
        // one. On the web each button has a clear one, which turns blue.
        if is_marked && self.is_row {
            button = FocusableExt::focus_ring(button, false);
            button = lined(button, 2.0, cx.theme().ring);
        } else if is_marked && self.look != Look::Primary {
            button = lined(button, 1.0, cx.theme().ring).border_color(cx.theme().ring);
        }
        // The ground that the caller chose, if there is one.
        let own = button.style().background.as_ref();
        let own = own.and_then(gpui::Fill::color).and_then(|it| it.as_solid());
        let now = theme::mixed(own.unwrap_or(ground), under, share);
        let variant = ButtonCustomVariant::new(cx)
            .color(now)
            .foreground(ink)
            .hover_foreground(ink)
            .hover(now)
            .active(under);
        // The library has a look of its own for a button that is off. On the web
        // it is the same button, half clear.
        if self.is_off {
            button = button.text_color(ink).opacity(0.5);
        }
        if let Some(edge) = self.edge.filter(|_| !is_marked) {
            let rest = button.style().border_color.unwrap_or(edge);
            button = button.border_color(theme::mixed(rest, edge, share));
        }
        let is_steady = self.is_steady;
        let here = Rc::new(Cell::new(false));
        let enters = hovered.clone();
        let away = leaves(here.clone(), hovered);
        let is_blue = self.look == Look::Primary && own.is_none();
        let ground = if is_blue {
            // `--primary-shine` has a little more white than the top.
            let top = theme::extra(cx).primary_top;
            let top = theme::mixed(top, gpui::white(), 0.02 * share);
            linear_gradient(
                180.0,
                linear_color_stop(top, 0.0),
                linear_color_stop(now, 1.0),
            )
        } else {
            now.into()
        };
        button
            .custom(variant)
            .bg(ground)
            // A selected one takes no colors of the library when it is hovered
            // or pressed, which would cover the ground and the border.
            .selected(!self.is_off)
            .active(move |style| {
                let style = if is_steady { style } else { style.top(px(1.0)) };
                if is_blue { style } else { style.bg(under) }
            })
            .on_mouse_move(move |_, _, cx| {
                here.set(true);
                if !*enters.read(cx) {
                    enters.update(cx, note(true));
                }
            })
            .when_some(pressed, |this, focus| {
                this.on_mouse_down(MouseButton::Left, move |_, window, cx| {
                    focus.focus(window, cx);
                })
            })
            .child(away)
            .children(noted)
            .children(placed)
            .when_some(hidden, Button::tooltip)
    }
}
