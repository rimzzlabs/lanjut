//! The button of this app. It is the one of the component library, and its
//! colors go over to the hovered ones and back instead of a jump. A press
//! moves it down by a pixel, as on the web.

use std::cell::Cell;
use std::rc::Rc;

use gpui::{
    AbsoluteLength, AnyElement, App, ClickEvent, Context, DefiniteLength, DispatchPhase, ElementId,
    Entity, FocusHandle, Hsla, InteractiveElement, Interactivity, IntoElement, MouseExitEvent,
    MouseMoveEvent, ParentElement, RenderOnce, ScrollEvent, SharedString, StyleRefinement, Styled,
    Window, canvas, linear_color_stop, linear_gradient, prelude::FluentBuilder as _, px,
};
use gpui_component::{
    ActiveTheme as _, Disableable, Selectable as _,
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
    is_quiet: bool,
    says: Option<Text>,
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
            is_quiet: false,
            says: None,
        }
    }

    fn with(mut self, change: impl FnOnce(Button) -> Button) -> Self {
        self.button = change(self.button);
        self
    }

    pub fn on_click(self, act: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.with(|button| button.on_click(act))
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

    pub fn track_focus(self, focus: &FocusHandle) -> Self {
        self.with(|button| button.track_focus(focus))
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

fn note(on: bool) -> impl FnOnce(&mut bool, &mut Context<bool>) {
    move |hovered, cx| {
        *hovered = on;
        cx.notify();
    }
}

/// Hears that the pointer is no longer over the button. The tooltip has the
/// one listener that a button can have for this, so each move is first taken
/// as one beside the button, until the button says that it is on it.
fn leaves(here: Rc<Cell<bool>>, hovered: Entity<bool>) -> impl IntoElement {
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

impl RenderOnce for Control {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let hidden = self.says.as_ref().and_then(|text| text.hidden(window));
        let hovered = window.use_keyed_state((self.id.clone(), "hovered"), cx, |_, _| false);
        let on = !self.is_off && (self.is_open || *hovered.read(cx));
        let id = self.id.clone();
        let key = (self.id, "hover");
        let share = motion::fade(key, on, motion::TOUCH, window, cx);
        let (mut ink, ground, under) = colors(self.look, cx);
        if self.is_quiet {
            ink = theme::mixed(cx.theme().muted_foreground, ink, share);
        }
        let mut button = self.button;
        let padding = &button.style().padding;
        let side = |side: &Option<DefiniteLength>| match side {
            Some(DefiniteLength::Absolute(AbsoluteLength::Pixels(side))) => f32::from(*side),
            _ => 0.0,
        };
        let sides = (side(&padding.left), side(&padding.right));
        let noted = self.says.as_ref().and_then(|_| bar::note(&id, sides, cx));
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
            .child(away)
            .children(noted)
            .when_some(hidden, Button::tooltip)
    }
}
