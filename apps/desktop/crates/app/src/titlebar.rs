//! The strip at the top of the window. Over the page it is one surface with the
//! bar under it, and the sidebar goes up to the edge of the window. It holds the
//! three buttons, and the rest of it moves the window. Windows itself moves
//! and snaps the window and runs the buttons: it asks which part of the window
//! the pointer is on (`WindowControlArea`).
//!
//! macOS has buttons of its own, at the top left. There the window has no strip:
//! the bar of the page goes up to the edge, and the sidebar keeps a corner free
//! for the buttons. GPUI does not ask macOS to move the window, so the empty
//! parts do that themselves (`moves`).
//!
//! On Linux the app asks the system for each of these (`linux/frame.rs`). Where
//! the system draws a frame of its own, the strip has no buttons.

use std::cell::Cell;

use gpui::{
    AnyElement, App, Bounds, Hsla, InteractiveElement, IntoElement, MouseButton,
    ParentElement as _, PathBuilder, Pixels, Point, Role, StatefulInteractiveElement as _,
    Styled as _, Window, WindowControlArea, canvas, deferred, div, fill, outline, point,
    prelude::FluentBuilder as _, px, rgb, size,
};
use gpui_component::{ActiveTheme as _, h_flex};

use crate::copy::window as text;
use crate::motion;
use crate::shell::BAR;
use crate::word::Word;

/// The height of the strip. The bar of the page starts under it.
pub const STRIP: f32 = if IS_MAC { 0.0 } else { 28.0 };
const IS_MAC: bool = cfg!(target_os = "macos");
/// The place of the first button of macOS. The three are 16 high and take 54,
/// so this is the middle of the bar.
const LIGHTS: (f32, f32) = (16.0, (BAR - 16.0) / 2.0);
/// What the buttons of macOS take of the bar, with the room beside them.
const LIGHTS_ROOM: f32 = LIGHTS.0 + 54.0 + 10.0;
/// The box of a button that shows.
const BOX: (f32, f32) = (28.0, 24.0);
/// Between two boxes, and beside the last one.
const GAP: f32 = 2.0;
const EDGE: f32 = 8.0;
/// The size of a sign.
const SIGN: f32 = 9.0;
/// What the three buttons take of the strip.
pub const BUTTONS: f32 = (BOX.0 + GAP) * 3.0 - GAP / 2.0 + EDGE;
/// Over every menu, dialog, and tour.
pub const ON_TOP: usize = gpui_base::POPUP_PRIORITY + 1000;

/// A control in the bar of the page that takes its own clicks. All the rest
/// of that bar moves the window too.
pub fn solid(control: impl IntoElement) -> gpui::Div {
    div().flex_none().occlude().child(control)
}

/// Where macOS puts its buttons. Other systems have none.
pub fn lights() -> Option<Point<Pixels>> {
    IS_MAC.then(|| point(px(LIGHTS.0), px(LIGHTS.1)))
}

pub const fn corner_of(is_mac: bool, is_full: bool) -> (f32, f32) {
    // In full screen macOS hides its buttons.
    if is_mac && !is_full {
        (LIGHTS_ROOM, BAR)
    } else {
        (0.0, 0.0)
    }
}

/// The width and the height at the top left that belong to the buttons of the
/// system.
pub fn corner(window: &Window) -> (f32, f32) {
    corner_of(IS_MAC, window.is_fullscreen())
}

const fn over_brand_of(is_mac: bool, is_full: bool) -> f32 {
    match (is_mac, is_full) {
        (false, _) => 0.0,
        (true, true) => 4.0,
        (true, false) => 8.0,
    }
}

/// The room that the mark of the sidebar gets over its own row on macOS. It is
/// then as far from the buttons as from the labels under it, and in full screen
/// as far from the top as from the left.
pub fn over_brand(window: &Window) -> f32 {
    over_brand_of(IS_MAC, window.is_fullscreen())
}

/// How much of the bar stands over a sidebar that is narrower than the corner,
/// from 0 to 1. It goes softly while the sidebar folds.
pub fn over_sidebar(corner: f32, sidebar: f32) -> f32 {
    if corner > 0.0 {
        (1.0 - (sidebar - corner) / 40.0).clamp(0.0, 1.0)
    } else {
        0.0
    }
}

thread_local! {
    /// The button of the mouse went down on a part that moves the window.
    static HELD: Cell<bool> = const { Cell::new(false) };
}

/// Makes the empty ground of an element move the window. A control on it must
/// be `solid`.
pub fn moves<E: InteractiveElement>(ground: E) -> E {
    let ground = ground.window_control_area(WindowControlArea::Drag);
    #[cfg(target_os = "linux")]
    let ground = crate::linux::moves(ground);
    if !IS_MAC {
        return ground;
    }
    ground
        .on_mouse_down(MouseButton::Left, |_, window, _| {
            HELD.set(!window.default_prevented() && !window.is_fullscreen());
        })
        .on_mouse_move(|event, window, _| {
            // The system takes over from here, also the end of the press.
            if HELD.take() && event.pressed_button == Some(MouseButton::Left) {
                window.start_window_move();
            }
        })
        .on_mouse_up(MouseButton::Left, |event, window, _| {
            if HELD.take() && event.click_count == 2 {
                window.titlebar_double_click();
            }
        })
        .on_mouse_up_out(MouseButton::Left, |_, _, _| HELD.set(false))
}

#[derive(Clone, Copy)]
enum Shape {
    Line,
    Square,
    TwoSquares,
    Cross,
}

struct Sign {
    id: &'static str,
    shape: Shape,
    label: Word,
    area: WindowControlArea,
}

/// Draws a sign with lines on whole pixels of the screen, so that it is sharp
/// at each scale.
fn draw(shape: Shape, bounds: Bounds<Pixels>, ink: Hsla, window: &mut Window) {
    let scale = window.scale_factor();
    let whole = |value: f32| (value * scale).round() / scale;
    let line = scale.round().max(1.0) / scale;
    let side = whole(SIGN);
    let left = whole(f32::from(bounds.center().x) - side / 2.0);
    let top = whole(f32::from(bounds.center().y) - side / 2.0);
    let part = |x: f32, y: f32, wide: f32, high: f32| {
        Bounds::new(point(px(left + x), px(top + y)), size(px(wide), px(high)))
    };
    let mut square = |at: Bounds<Pixels>| {
        let edge = outline(at, ink, gpui::BorderStyle::Solid);
        window.paint_quad(edge.border_widths(px(line)).corner_radii(px(1.5)));
    };
    match shape {
        Shape::Line => {
            let middle = whole((side - line) / 2.0);
            window.paint_quad(fill(part(0.0, middle, side, line), ink));
        }
        Shape::Square => square(part(0.0, 0.0, side, side)),
        Shape::TwoSquares => {
            let off = whole(2.0);
            square(part(0.0, off, side - off, side - off));
            // Of the one behind it, only the two sides that show.
            window.paint_quad(fill(part(off, 0.0, side - off, line), ink));
            let high = side - off - line;
            window.paint_quad(fill(part(side - line, line, line, high), ink));
        }
        Shape::Cross => {
            let mut path = PathBuilder::stroke(px(line * 1.1));
            let at = |x: f32, y: f32| point(px(left + x), px(top + y));
            path.move_to(at(0.0, 0.0));
            path.line_to(at(side, side));
            path.move_to(at(side, 0.0));
            path.line_to(at(0.0, side));
            if let Ok(path) = path.build() {
                window.paint_path(path, ink);
            }
        }
    }
}

/// A small box that shows, in an area that has no gap to the next one and goes
/// up to the corner of the screen.
fn button(sign: &Sign, window: &mut Window, cx: &mut App) -> impl IntoElement + use<> {
    let hovered = window.use_keyed_state((sign.id, 0_usize), cx, |_, _| false);
    let on = *hovered.read(cx);
    let share = motion::fade((sign.id, 1_usize), on, motion::TOUCH, window, cx);
    let ink = cx.theme().foreground;
    let closes = matches!(sign.area, WindowControlArea::Close);
    let (hover, press, on_hover): (Hsla, Hsla, Hsla) = if closes {
        let red: Hsla = rgb(0x00c4_2b1c).into();
        (red, red.blend(gpui::black().opacity(0.18)), gpui::white())
    } else {
        (ink.opacity(0.07), ink.opacity(0.14), ink)
    };
    let quiet = if window.is_window_active() { 0.8 } else { 0.4 };
    let color = ink
        .blend(on_hover.opacity(share))
        .opacity(quiet + (1.0 - quiet) * share);
    let shape = sign.shape;
    let button = h_flex()
        .id(sign.id)
        .group(sign.id)
        .role(Role::Button)
        .aria_label(sign.label)
        .window_control_area(sign.area)
        .occlude()
        .h_full()
        .flex_none()
        .px(px(GAP / 2.0))
        .when(closes, |this| this.pr(px(EDGE)))
        .on_hover(move |on, _, cx| {
            hovered.update(cx, |hovered, cx| {
                *hovered = *on;
                cx.notify();
            });
        })
        .child(
            div()
                .w(px(BOX.0))
                .h(px(BOX.1))
                .rounded(px(8.0))
                .bg(hover.opacity(share))
                .id("box")
                .group_active(sign.id, move |style| style.bg(press))
                .child(
                    canvas(
                        |_, _, _| (),
                        move |bounds, (), window, _| draw(shape, bounds, color, window),
                    )
                    .size_full(),
                ),
        );
    #[cfg(target_os = "linux")]
    let button = crate::linux::runs(button, sign.area);
    button
}

/// The part that moves the window and the three buttons, over everything. On
/// macOS it is the whole bar while nothing else is there. Beside a `sidebar` it
/// is only the corner, because the page has controls in its bar.
pub fn layer(sidebar: Option<f32>, window: &mut Window, cx: &mut App) -> AnyElement {
    if IS_MAC {
        let (least, height) = corner(window);
        let bar = moves(div().absolute().top_0().left_0().occlude());
        let bar = match sidebar {
            Some(width) => bar.w(px(width.max(least))).h(px(height)),
            None => bar.right_0().h(px(BAR)),
        };
        return deferred(bar).with_priority(ON_TOP).into_any_element();
    }
    let max = if window.is_maximized() {
        (Shape::TwoSquares, text::RESTORE)
    } else {
        (Shape::Square, text::MAXIMIZE)
    };
    let signs = [
        Sign {
            id: "window-minimize",
            shape: Shape::Line,
            label: text::MINIMIZE,
            area: WindowControlArea::Min,
        },
        Sign {
            id: "window-maximize",
            shape: max.0,
            label: max.1,
            area: WindowControlArea::Max,
        },
        Sign {
            id: "window-close",
            shape: Shape::Cross,
            label: text::CLOSE,
            area: WindowControlArea::Close,
        },
    ];
    #[cfg(target_os = "linux")]
    let signs: Vec<_> = signs
        .into_iter()
        .filter(|sign| crate::linux::has_button(sign.area, window))
        .collect();
    let buttons = signs.iter().map(|sign| button(sign, window, cx));
    let buttons: Vec<_> = buttons.collect();
    let bar = h_flex()
        .absolute()
        .top_0()
        .left_0()
        .right_0()
        .h(px(STRIP))
        .child(moves(div().id("window-drag")).occlude().flex_1().h_full())
        .children(buttons);
    #[cfg(target_os = "linux")]
    let bar = bar
        .child(crate::linux::pulls())
        .child(crate::linux::last_word());
    deferred(bar).with_priority(ON_TOP).into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_window_with_the_buttons_of_macos_keeps_a_corner_free() {
        assert_eq!(corner_of(true, false), (80.0, BAR));
        assert_eq!(corner_of(true, true), (0.0, 0.0));
        assert_eq!(corner_of(false, false), (0.0, 0.0));
    }

    #[test]
    fn only_macos_gives_the_mark_more_room_at_the_top() {
        assert_eq!(over_brand_of(false, false), 0.0);
        assert_eq!(over_brand_of(false, true), 0.0);
        assert_eq!(over_brand_of(true, true), 4.0);
        assert_eq!(over_brand_of(true, false), 8.0);
    }

    #[test]
    fn the_buttons_of_macos_stand_in_the_middle_of_the_bar() {
        assert_eq!(LIGHTS.1 + 16.0 / 2.0, BAR / 2.0);
    }

    #[test]
    fn the_bar_covers_the_top_of_a_folded_sidebar_only() {
        assert_eq!(over_sidebar(80.0, 48.0), 1.0);
        assert_eq!(over_sidebar(80.0, 100.0), 0.5);
        assert_eq!(over_sidebar(80.0, 208.0), 0.0);
        assert_eq!(over_sidebar(0.0, 48.0), 0.0);
    }
    #[cfg(target_os = "macos")]
    mod ground {
        use gpui::{
            Context, Empty, Modifiers, MouseUpEvent, Render, TestAppContext, VisualTestContext,
        };

        use super::*;

        /// A bar of 200 by 40, with a control on its first 50.
        struct Bar;

        impl Render for Bar {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                let control = solid(Empty).w(px(50.0)).h_full();
                moves(h_flex().w(px(200.0)).h(px(40.0))).child(control)
            }
        }

        fn press(cx: &mut VisualTestContext, x: f32) {
            let at = point(px(x), px(20.0));
            cx.simulate_mouse_move(at, None, Modifiers::default());
            cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::default());
        }

        fn drag_to(cx: &mut VisualTestContext, x: f32) {
            let at = point(px(x), px(20.0));
            cx.simulate_mouse_move(at, MouseButton::Left, Modifiers::default());
        }

        /// The window of a test panics when it has to move.
        #[gpui::test]
        #[should_panic(expected = "not implemented")]
        fn a_drag_of_the_empty_ground_moves_the_window(cx: &mut TestAppContext) {
            let (_, cx) = cx.add_window_view(|_, _| Bar);
            press(cx, 100.0);
            drag_to(cx, 104.0);
        }

        #[gpui::test]
        fn a_press_on_a_control_never_moves_the_window(cx: &mut TestAppContext) {
            let (_, cx) = cx.add_window_view(|_, _| Bar);
            press(cx, 20.0);
            drag_to(cx, 24.0);
            drag_to(cx, 100.0);
        }

        #[gpui::test]
        fn a_press_that_ended_moves_nothing_later(cx: &mut TestAppContext) {
            let (_, cx) = cx.add_window_view(|_, _| Bar);
            for end in [100.0, 20.0, 300.0] {
                press(cx, 100.0);
                assert!(HELD.get());
                cx.simulate_event(MouseUpEvent {
                    button: MouseButton::Left,
                    position: point(px(end), px(20.0)),
                    click_count: 1,
                    ..MouseUpEvent::default()
                });
                assert!(!HELD.get());
                drag_to(cx, 104.0);
            }
        }
    }
}
