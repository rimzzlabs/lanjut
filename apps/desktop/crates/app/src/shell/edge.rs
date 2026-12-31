//! The edge of the sidebar by the keyboard, with the steps of the handle on the
//! web (`sidebar-width.ts`, and the keys of `react-resizable-panels`).

use gpui::{
    Context, FocusHandle, InteractiveElement as _, IntoElement, KeyDownEvent, Keystroke, Role,
    StatefulInteractiveElement as _, Styled as _, Window, div, px,
};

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
        let to = share.mul_add(room(window), from);
        // The saved width is a whole number, so it can miss the bound a little.
        let is_least = from - least < 1.0;
        if share < 0.0 && (is_least || to < f32::midpoint(RAIL, least)) {
            return Some((true, picked));
        }
        let to = to.clamp(least, most);
        ((to - from).abs() >= 1.0).then(|| (false, Some(to.round())))
    }
}

/// What the sidebar and the page share. The line between them is 1 px.
fn room(window: f32) -> f32 {
    window - 1.0
}

/// The focus of the edge. Call it while the workspace draws.
pub fn focus(window: &mut Window, cx: &mut Context<Workspace>) -> FocusHandle {
    let own = window.use_keyed_state("sidebar-edge-focus", cx, |_, cx| {
        cx.focus_handle().tab_index(0).tab_stop(true)
    });
    own.read(cx).clone()
}

impl Workspace {
    /// The stop of the Tab key on the edge. It lies at the end of the sidebar,
    /// so that it comes before the page.
    pub(super) fn edge_stop(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let full = f32::from(window.viewport_size().width);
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
                let full = window.viewport_size().width.into();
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
