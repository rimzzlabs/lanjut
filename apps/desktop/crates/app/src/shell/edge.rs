//! The edges between two parts of the window by the keyboard, with the steps of
//! the handles on the web (`sidebar-width.ts`, and the keys of
//! `react-resizable-panels`).

use gpui::{
    App, Context, Div, FocusHandle, InteractiveElement as _, IntoElement, KeyDownEvent, Keystroke,
    ParentElement as _, Role, Stateful, StatefulInteractiveElement as _, Styled as _, Window, div,
    px,
};
use gpui_component::ActiveTheme as _;

use super::{RAIL, bounds, sidebar_width};
use crate::workspace::Workspace;

/// How much of the window an arrow key moves the edge.
const STEP: f32 = 0.05;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Move {
    /// By this share of the window.
    By(f32),
    Toggle,
}

impl Move {
    /// A key with a modifier belongs to the system or to a shortcut.
    fn of(key: &Keystroke) -> Option<Self> {
        let held = key.modifiers;
        if held.control || held.alt || held.platform {
            return None;
        }
        match key.key.as_str() {
            "left" => Some(Self::By(-STEP)),
            "right" => Some(Self::By(STEP)),
            "home" => Some(Self::By(-1.0)),
            "end" => Some(Self::By(1.0)),
            "enter" => Some(Self::Toggle),
            _ => None,
        }
    }

    /// Whether the sidebar is folded after it, and the width that the person
    /// picked. Nothing, when the edge stays. A sidebar that folds or unfolds
    /// keeps the width from before.
    fn apply(self, folded: bool, picked: Option<f32>, window: f32) -> Option<(bool, Option<f32>)> {
        let Self::By(share) = self else {
            return Some((!folded, picked));
        };
        if folded {
            return (share > 0.0).then_some((false, picked));
        }
        let (least, most) = bounds(window);
        let from = sidebar_width(picked, window);
        // The saved width is a whole number, so it can miss the bound a little.
        let is_least = from - least < 1.0;
        let to = share.mul_add(room(window), from);
        if share < 0.0 && (is_least || to < f32::midpoint(RAIL, least)) {
            return Some((true, picked));
        }
        let to = slid(share, from, (least, most), room(window))?;
        Some((false, Some(to.round())))
    }
}

/// The new width of the part before an edge, or nothing when the edge stays.
fn slid(share: f32, from: f32, (least, most): (f32, f32), room: f32) -> Option<f32> {
    let to = share.mul_add(room, from).clamp(least, most.max(least));
    ((to - from).abs() >= 1.0).then_some(to)
}

/// Where a key takes an edge that never folds: the width of the part before it,
/// between two bounds, when both parts share `room`.
pub fn key(event: &KeyDownEvent, from: f32, bounds: (f32, f32), room: f32) -> Option<f32> {
    match Move::of(&event.keystroke)? {
        Move::By(share) => slid(share, from, bounds, room),
        Move::Toggle => None,
    }
}

/// The stop of the Tab key on an edge that never folds. The caller gives it a
/// place and the keys.
pub fn stop(id: &'static str, window: &mut Window, cx: &mut App) -> Stateful<Div> {
    div()
        .id(id)
        .role(Role::Splitter)
        .track_focus(&focus_of(id, window, cx))
        .absolute()
        .top_0()
        .bottom_0()
        .w(px(1.0))
}

/// The ring of that edge while the keyboard is on it: 1 px on each side of the
/// line. It comes after both parts, which would lie over it.
pub fn ring(id: &'static str, window: &mut Window, cx: &mut App) -> Option<Div> {
    let on = focus_of(id, window, cx).is_focused(window) && window.last_input_was_keyboard();
    on.then(|| {
        let side = || div().w(px(1.0)).h_full().bg(cx.theme().ring);
        div()
            .absolute()
            .top_0()
            .bottom_0()
            .left(px(-1.0))
            .w(px(3.0))
            .flex()
            .justify_between()
            .child(side())
            .child(side())
    })
}

/// The same handle in each frame, for everything that draws in one view.
fn focus_of(id: &'static str, window: &mut Window, cx: &mut App) -> FocusHandle {
    let own = window.use_keyed_state(id, cx, |_, cx| {
        cx.focus_handle().tab_index(0).tab_stop(true)
    });
    own.read(cx).clone()
}

/// What the sidebar and the page share. The line between them is 1 px.
fn room(window: f32) -> f32 {
    window - 1.0
}

/// The focus of the edge. Call it while the workspace draws.
pub fn focus(window: &mut Window, cx: &mut Context<Workspace>) -> FocusHandle {
    focus_of("sidebar-edge", window, cx)
}

impl Workspace {
    /// The stop of the Tab key on the edge. It lies at the end of the sidebar,
    /// so that it comes before the page.
    pub(super) fn edge_stop(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let full = f32::from(crate::visible::room(window).width);
        let share = |width: f32| f64::from(width / room(full) * 100.0).round();
        let now = if self.folded {
            RAIL
        } else {
            sidebar_width(self.sidebar, full)
        };
        let (_, most) = bounds(full);
        div()
            .id("sidebar-edge")
            .role(Role::Splitter)
            .aria_numeric_value(share(now))
            .aria_min_numeric_value(share(RAIL))
            .aria_max_numeric_value(share(most))
            .track_focus(&focus(window, cx))
            .absolute()
            .top_0()
            .bottom_0()
            .right(px(-1.0))
            .w(px(1.0))
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                let Some(step) = Move::of(&event.keystroke) else {
                    return;
                };
                cx.stop_propagation();
                let full = crate::visible::room(window).width.into();
                if let Some(after) = step.apply(this.folded, this.sidebar, full) {
                    (this.folded, this.sidebar) = after;
                    this.remember_sidebar(window, cx);
                    cx.notify();
                }
            }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LEFT: Move = Move::By(-STEP);
    const RIGHT: Move = Move::By(STEP);
    const HOME: Move = Move::By(-1.0);
    const END: Move = Move::By(1.0);

    #[test]
    fn an_arrow_moves_the_edge_by_a_twentieth_and_stops_at_the_bounds() {
        assert_eq!(RIGHT.apply(false, None, 1440.0), Some((false, Some(297.0))));
        let wide = RIGHT.apply(false, Some(297.0), 1440.0);
        assert_eq!(wide, Some((false, Some(360.0))));
        assert_eq!(RIGHT.apply(false, Some(360.0), 1440.0), None);
        assert_eq!(END.apply(false, None, 1440.0), Some((false, Some(360.0))));
        let narrow = LEFT.apply(false, Some(288.0), 1440.0);
        assert_eq!(narrow, Some((false, Some(225.0))));
    }

    #[test]
    fn the_sidebar_folds_below_its_smallest_width_and_keeps_the_pick() {
        for picked in [None, Some(225.0)] {
            assert_eq!(LEFT.apply(false, picked, 1440.0), Some((true, picked)));
        }
        let folded = Some((true, Some(300.0)));
        assert_eq!(HOME.apply(false, Some(300.0), 1440.0), folded);
        assert_eq!(Move::Toggle.apply(false, Some(300.0), 1440.0), folded);
    }

    #[test]
    fn a_folded_sidebar_opens_at_the_picked_width() {
        for step in [RIGHT, END, Move::Toggle] {
            let open = step.apply(true, Some(300.0), 1440.0);
            assert_eq!(open, Some((false, Some(300.0))));
        }
        for step in [LEFT, HOME] {
            assert_eq!(step.apply(true, Some(300.0), 1440.0), None);
        }
    }

    #[test]
    fn an_edge_that_never_folds_stops_at_its_bounds() {
        let press = |key: &'static str, from| {
            let event = KeyDownEvent {
                keystroke: Keystroke::parse(key).unwrap(),
                is_held: false,
                prefer_character_input: false,
            };
            super::key(&event, from, (400.0, 800.0), 1200.0)
        };
        assert_eq!(press("right", 600.0), Some(660.0));
        assert_eq!(press("left", 420.0), Some(400.0));
        assert_eq!(press("left", 400.0), None);
        assert_eq!(press("home", 600.0), Some(400.0));
        assert_eq!(press("end", 600.0), Some(800.0));
        assert_eq!(press("enter", 600.0), None);
    }

    #[test]
    fn a_key_with_a_modifier_is_not_for_the_edge() {
        for key in [
            "ctrl-left",
            "alt-right",
            "cmd-left",
            "cmd-enter",
            "a",
            "tab",
        ] {
            assert_eq!(Move::of(&Keystroke::parse(key).unwrap()), None);
        }
        assert_eq!(Move::of(&Keystroke::parse("left").unwrap()), Some(LEFT));
    }
}
