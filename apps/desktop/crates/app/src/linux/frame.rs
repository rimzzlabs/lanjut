//! The frame that the app draws on Linux: its shadow, its strip, and its three
//! buttons. Windows runs the strip by itself (`WindowControlArea`), and Linux
//! has to be asked.

use std::cell::Cell;
use std::rc::Rc;

use gpui::{
    App, Bounds, Decorations, DispatchPhase, Div, Edges, Global, InteractiveElement, IntoElement,
    MouseButton, MouseMoveEvent, Pixels, Point, Size, Stateful, StatefulInteractiveElement as _,
    Styled as _, Tiling, Window, WindowControlArea, canvas, point, px, size,
};

use crate::visible::inside;

/// The shadow of `gpui_component::window_border`, at each side that is free.
const SHADOW: f32 = 20.0;
/// The line around the page, at the same sides.
const LINE: f32 = 1.0;
/// How far a press goes before it moves the window. A double-click of an
/// unsteady hand is then still one.
const SLACK: f32 = 3.0;

thread_local! {
    /// Where the button of the mouse went down on a part that moves the window.
    static HELD: Cell<Option<Point<Pixels>>> = const { Cell::new(None) };
    /// The last place of the window while it was free.
    static FREE: Cell<Option<Bounds<Pixels>>> = const { Cell::new(None) };
    /// The size that the window was opened with, until it gets another one.
    static OPENED: Cell<Option<Size<Pixels>>> = const { Cell::new(None) };
}

/// Asks about what the person has open, and answers whether the window may go.
type Ask = Rc<dyn Fn(&mut Window, &mut App) -> bool>;

struct Close(Ask);

impl Global for Close {}

pub(super) fn closes_with(close: Ask, cx: &mut App) {
    cx.set_global(Close(close));
}

/// Before the first page is there nothing can be lost, so the window only goes.
fn close(window: &mut Window, cx: &mut App) {
    let ask = cx.try_global::<Close>().map(|close| close.0.clone());
    if ask.is_none_or(|ask| ask(window, cx)) {
        window.remove_window();
    }
}

/// Tells the system about the shadow. The first frame does that too, but an X11
/// window is on the screen before it.
pub(super) fn tell_shadow(window: &mut Window) {
    if is_ours(window) {
        window.set_client_inset(px(SHADOW));
    }
}

/// Whether a window that was opened with one size got its shadow on top of it.
fn has_grown(opened: Size<Pixels>, now: Size<Pixels>) -> bool {
    let twice = px(2.0 * SHADOW);
    now == opened + size(twice, twice)
}

/// A desktop on X11 can place the new window before it hears of the shadow. It
/// then takes the whole window for the page, and adds the shadow to it. The
/// window would be larger after each start, so it gets its size back.
pub(super) fn undo_growth(window: &Window, cx: &mut App) {
    let now = window.viewport_size();
    let Some(opened) = OPENED.get().filter(|opened| *opened != now) else {
        return;
    };
    OPENED.set(None);
    if has_grown(opened, now) {
        window.defer(cx, move |window, _| window.resize(opened));
    }
}

/// What the frame takes at each side. A side at an edge of the screen has
/// neither a shadow nor a line.
pub fn edges(window: &Window) -> Edges<Pixels> {
    gpui_component::window_paddings(window).map(|shadow| {
        if *shadow > px(0.0) {
            *shadow + px(LINE)
        } else {
            *shadow
        }
    })
}

/// Whether the app draws the frame. If not, the system has its own one, with
/// its own buttons.
fn is_ours(window: &Window) -> bool {
    matches!(window.window_decorations(), Decorations::Client { .. })
}

/// Whether the strip has this button: the frame is ours, and the system can do
/// what the button says.
pub fn has_button(area: WindowControlArea, window: &Window) -> bool {
    let can = window.window_controls();
    is_ours(window)
        && match area {
            WindowControlArea::Min => can.minimize,
            WindowControlArea::Max => can.maximize,
            _ => true,
        }
}

/// Makes a button of the strip work.
pub fn runs(button: Stateful<Div>, area: WindowControlArea) -> Stateful<Div> {
    button
        .on_mouse_down(MouseButton::Left, |_, window, cx| {
            // The text that the person writes in keeps the keyboard.
            window.prevent_default();
            cx.stop_propagation();
        })
        .on_click(move |_, window, cx| match area {
            WindowControlArea::Min => window.minimize_window(),
            WindowControlArea::Max => window.zoom_window(),
            WindowControlArea::Close => close(window, cx),
            WindowControlArea::Drag => {}
        })
}

fn goes(from: Point<Pixels>, to: Point<Pixels>) -> bool {
    let way = to - from;
    f32::from(way.x).hypot(f32::from(way.y)) > SLACK
}

/// Makes the empty ground of an element move the window, fill the screen with a
/// double-click, and show the menu of the window with the right button.
pub fn moves<E: InteractiveElement>(ground: E) -> E {
    ground
        .on_mouse_down(MouseButton::Left, |event, window, _| {
            HELD.set(None);
            if window.default_prevented() || window.is_fullscreen() {
                return;
            }
            // On the second press, as in GTK. As the button goes up, each other
            // ground in the window has already let go of the press.
            if event.click_count == 2 {
                if window.window_controls().maximize {
                    window.zoom_window();
                }
            } else {
                HELD.set(Some(event.position));
            }
        })
        .on_mouse_up(MouseButton::Left, |_, _, _| HELD.set(None))
        .on_mouse_up_out(MouseButton::Left, |_, _, _| HELD.set(None))
        .on_mouse_down(MouseButton::Right, |event, window, cx| {
            if window.default_prevented() || !window.window_controls().window_menu {
                return;
            }
            cx.stop_propagation();
            window.show_window_menu(event.position);
        })
}

/// Waits for the pull that moves the window. It listens to the whole window,
/// because a fast pull leaves the low strip in one step.
pub fn pulls() -> impl IntoElement {
    let listen = |_: Bounds<Pixels>, (): (), window: &mut Window, _: &mut App| {
        window.on_mouse_event(|event: &MouseMoveEvent, phase, window, _| {
            let Some(from) = HELD.get().filter(|_| phase == DispatchPhase::Capture) else {
                return;
            };
            if event.pressed_button != Some(MouseButton::Left) {
                HELD.set(None);
            } else if goes(from, event.position) {
                // The system takes over from here, also the end of the press.
                HELD.set(None);
                window.start_window_move();
            }
        });
    };
    canvas(|_, _, _| (), listen).absolute().size_0()
}

fn shadow() -> Edges<Pixels> {
    Edges::all(px(SHADOW))
}

/// The window of GPUI for a page at this place.
pub fn around(page: Bounds<Pixels>, has_shadow: bool) -> Bounds<Pixels> {
    FREE.set(Some(page));
    let whole = if has_shadow {
        page.extend(shadow())
    } else {
        page
    };
    OPENED.set(has_shadow.then_some(whole.size));
    whole
}

/// The least size of a page, as the system wants to hear it. X11 counts the
/// shadow too, and Wayland does not.
pub fn least(page: (f32, f32), cx: &App) -> (f32, f32) {
    if cx.compositor_name() == "X11" {
        (
            2.0f32.mul_add(SHADOW, page.0),
            2.0f32.mul_add(SHADOW, page.1),
        )
    } else {
        page
    }
}

/// The place to save: the page without its shadow. A window that fills the
/// screen, or stands at an edge of it, keeps the place that it had before.
fn page_of(
    whole: Bounds<Pixels>,
    decorations: Decorations,
    fills: bool,
    before: Option<Bounds<Pixels>>,
) -> Bounds<Pixels> {
    let (tiling, shadow) = match decorations {
        Decorations::Client { tiling } => (tiling, shadow()),
        Decorations::Server => (Tiling::default(), Edges::default()),
    };
    let is_free = !fills && !tiling.is_tiled();
    before
        .filter(|_| !is_free)
        .unwrap_or_else(|| inside(whole, shadow))
}

/// The place to save, and whether the app drew a shadow around it.
pub fn place_of(whole: Bounds<Pixels>, window: &Window) -> (Bounds<Pixels>, bool) {
    let fills = window.is_maximized() || window.is_fullscreen();
    let page = page_of(whole, window.window_decorations(), fills, FREE.get());
    FREE.set(Some(page));
    (page, is_ours(window))
}

#[cfg(test)]
mod tests {
    use gpui::{
        AppContext as _, Context, Empty, Modifiers, MouseDownEvent, ParentElement as _, Render,
        TestAppContext, VisualTestContext,
    };
    use gpui_component::h_flex;

    use super::*;
    use crate::{titlebar, visible};

    fn at(x: f32, y: f32, width: f32, height: f32) -> Bounds<Pixels> {
        Bounds::new(point(px(x), px(y)), size(px(width), px(height)))
    }

    /// The sides that stand at an edge of the screen: top, right, bottom, left.
    const fn tiled([top, right, bottom, left]: [bool; 4]) -> Decorations {
        let tiling = Tiling {
            top,
            left,
            right,
            bottom,
        };
        Decorations::Client { tiling }
    }

    const FREE_WINDOW: Decorations = tiled([false; 4]);

    /// A bar of 200 by 40, with a control on its first 50.
    struct Bar;

    impl Render for Bar {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let control = titlebar::solid(Empty).w(px(50.0)).h_full();
            titlebar::moves(h_flex().w(px(200.0)).h(px(40.0)))
                .child(control)
                .child(pulls())
        }
    }

    /// The page in a window of 1040 by 740, with this frame.
    fn page(decorations: Decorations, cx: &mut TestAppContext) -> Bounds<Pixels> {
        let window = cx.add_window(|_, _| Bar);
        cx.simulate_window_resize(window.into(), size(px(1040.0), px(740.0)));
        cx.simulate_window_decorations_change(window.into(), decorations);
        let area = cx.update_window(window.into(), |_, window, _| {
            let area = visible::area(window);
            assert_eq!(visible::room(window), area.size);
            area
        });
        area.unwrap()
    }

    #[gpui::test]
    fn the_page_is_the_window_without_the_frame_at_its_free_sides(cx: &mut TestAppContext) {
        let whole = at(0.0, 0.0, 1040.0, 740.0);
        assert_eq!(page(Decorations::Server, cx), whole);
        assert_eq!(page(FREE_WINDOW, cx), at(21.0, 21.0, 998.0, 698.0));
        // Maximized.
        assert_eq!(page(tiled([true; 4]), cx), whole);
        // At the left half of the screen, and at the right one.
        let left = tiled([true, false, true, true]);
        assert_eq!(page(left, cx), at(0.0, 0.0, 1019.0, 740.0));
        let right = tiled([true, true, true, false]);
        assert_eq!(page(right, cx), at(21.0, 0.0, 1019.0, 740.0));
        // In a corner.
        let corner = tiled([true, false, false, true]);
        assert_eq!(page(corner, cx), at(0.0, 0.0, 1019.0, 719.0));
    }

    #[gpui::test]
    fn the_shadow_is_the_one_that_the_library_draws(cx: &mut TestAppContext) {
        let window = cx.add_window(|_, _| Bar);
        cx.simulate_window_decorations_change(window.into(), FREE_WINDOW);
        let drawn = cx.update_window(window.into(), |_, window, _| {
            gpui_component::window_paddings(window)
        });
        assert_eq!(drawn.unwrap(), shadow());
    }

    #[test]
    fn a_saved_place_is_the_same_after_each_start() {
        let first = at(300.0, 80.0, 1200.0, 800.0);
        for (decorations, has_shadow) in [(FREE_WINDOW, true), (Decorations::Server, false)] {
            let mut saved = first;
            for _ in 0..5 {
                let whole = around(saved, has_shadow);
                saved = page_of(whole, decorations, false, FREE.get());
            }
            assert_eq!(saved, first);
        }
    }

    #[test]
    fn only_a_window_with_the_shadow_on_top_of_its_size_has_grown() {
        let opened = size(px(1321.0), px(842.0));
        assert!(has_grown(opened, size(px(1361.0), px(882.0))));
        assert!(!has_grown(opened, opened));
        assert!(!has_grown(opened, size(px(1361.0), px(842.0))));
        assert!(!has_grown(opened, size(px(1600.0), px(968.0))));
    }

    #[test]
    fn a_window_that_fills_the_screen_keeps_the_place_of_before() {
        let before = at(300.0, 80.0, 1200.0, 800.0);
        let screen = at(0.0, 0.0, 1920.0, 1080.0);
        let half = at(0.0, 0.0, 980.0, 1080.0);
        let last = Some(before);
        assert_eq!(page_of(screen, tiled([true; 4]), true, last), before);
        assert_eq!(page_of(screen, Decorations::Server, true, last), before);
        let left = tiled([true, false, true, true]);
        assert_eq!(page_of(half, left, false, last), before);
        // Free again, it has a place of its own.
        let whole = at(80.0, 80.0, 1040.0, 740.0);
        let page = at(100.0, 100.0, 1000.0, 700.0);
        assert_eq!(page_of(whole, FREE_WINDOW, false, last), page);
    }

    #[gpui::test]
    fn the_strip_has_buttons_only_in_a_frame_of_the_app(cx: &mut TestAppContext) {
        let window = cx.add_window(|_, _| Bar);
        for (decorations, has) in [(Decorations::Server, false), (FREE_WINDOW, true)] {
            cx.simulate_window_decorations_change(window.into(), decorations);
            let all = [
                WindowControlArea::Min,
                WindowControlArea::Max,
                WindowControlArea::Close,
            ];
            let found = cx.update_window(window.into(), |_, window, _| {
                all.map(|area| has_button(area, window))
            });
            assert_eq!(found.unwrap(), [has; 3]);
        }
    }

    #[gpui::test]
    fn the_close_button_asks_first(cx: &mut TestAppContext) {
        let window = cx.add_window(|_, _| Bar);
        let asked = Rc::new(Cell::new(0));
        let count = asked.clone();
        let ask = move |_: &mut Window, _: &mut App| {
            count.set(count.get() + 1);
            count.get() > 1
        };
        cx.update(|cx| closes_with(Rc::new(ask), cx));
        for (times, windows) in [(1, 1), (2, 0)] {
            let closed = cx.update_window(window.into(), |_, window, cx| close(window, cx));
            assert!(closed.is_ok());
            assert_eq!(asked.get(), times);
            assert_eq!(cx.windows().len(), windows);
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

    fn press_again(cx: &mut VisualTestContext, x: f32) {
        cx.simulate_event(MouseDownEvent {
            button: MouseButton::Left,
            position: point(px(x), px(20.0)),
            click_count: 2,
            ..MouseDownEvent::default()
        });
    }

    fn let_go(cx: &mut VisualTestContext, x: f32) {
        let at = point(px(x), px(20.0));
        cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::default());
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
    #[should_panic(expected = "not implemented")]
    fn a_fast_pull_out_of_the_strip_moves_the_window(cx: &mut TestAppContext) {
        let (_, cx) = cx.add_window_view(|_, _| Bar);
        press(cx, 100.0);
        drag_to(cx, 500.0);
    }

    /// It panics for this too.
    #[gpui::test]
    #[should_panic(expected = "not implemented")]
    fn a_double_click_on_the_empty_ground_fills_the_screen(cx: &mut TestAppContext) {
        let (_, cx) = cx.add_window_view(|_, _| Bar);
        press(cx, 100.0);
        drag_to(cx, 102.0);
        let_go(cx, 102.0);
        press_again(cx, 102.0);
    }

    #[gpui::test]
    fn a_press_on_a_control_never_moves_the_window(cx: &mut TestAppContext) {
        let (_, cx) = cx.add_window_view(|_, _| Bar);
        press(cx, 20.0);
        drag_to(cx, 30.0);
        drag_to(cx, 100.0);
        let_go(cx, 20.0);
        press_again(cx, 20.0);
    }

    #[gpui::test]
    fn a_press_that_ended_moves_nothing_later(cx: &mut TestAppContext) {
        let (_, cx) = cx.add_window_view(|_, _| Bar);
        for end in [100.0, 20.0, 300.0] {
            press(cx, 100.0);
            assert!(HELD.get().is_some());
            let_go(cx, end);
            assert!(HELD.get().is_none());
            drag_to(cx, 110.0);
        }
    }
}
