//! The size of the interface on Linux. The window of GPUI keeps the scale of the
//! desktop, and `linux::layer` gives the app other points. This part says which
//! ones: it knows the choice, and the screen that the window is on.

use std::cell::{Cell, OnceCell};
use std::time::Duration;

use gpui::{App, Pixels, Point, Size, Window, px, size};

use super::{Choice, Screen};
use crate::linux::{Server, keep_page};

pub const CAN_RESIZE: bool = true;

/// After the last step of a pull at the edge of the window.
const QUIET: Duration = Duration::from_millis(400);

#[derive(Clone, Copy)]
struct State {
    choice: Choice,
    /// What the window draws with now.
    factor: f32,
    /// The screen of the window. Before there is one, the first screen.
    screen: Screen,
    /// Counts the changes of the window.
    change: u32,
}

thread_local! {
    static STATE: Cell<State> = const {
        Cell::new(State {
            choice: Choice::Automatic,
            factor: 1.0,
            screen: Screen {
                width: 1920.0,
                height: 1080.0,
                scale: 1.0,
            },
            change: 0,
        })
    };
    /// Only in X11.
    static SERVER: OnceCell<Option<Server>> = const { OnceCell::new() };
}

fn state() -> State {
    STATE.get()
}

fn change(act: impl FnOnce(&mut State)) {
    let mut state = STATE.get();
    act(&mut state);
    STATE.set(state);
}

fn is_x11(cx: &App) -> bool {
    cx.compositor_name() == "X11"
}

fn with_server<T>(act: impl FnOnce(&Server) -> Option<T>) -> Option<T> {
    SERVER.with(|server| server.get_or_init(Server::new).as_ref().and_then(act))
}

pub fn choice() -> Choice {
    state().choice
}

pub fn choose(choice: Choice) {
    change(|state| state.choice = choice);
}

/// The size that the choice gives on the screen of the window.
pub fn percent() -> u32 {
    percent_of(choice())
}

pub fn percent_of(choice: Choice) -> u32 {
    choice.on(state().screen)
}

fn wanted() -> f32 {
    percent() as f32 / 100.0
}

pub fn of_first_screen() -> f32 {
    wanted()
}

/// How much larger the window draws than the desktop asks for.
pub fn factor() -> f32 {
    state().factor
}

/// The pixels that the window draws for each point.
pub fn pixels() -> f32 {
    crate::linux::pixels()
}

pub fn is_settled() -> bool {
    factor() == wanted()
}

/// The screen of the window, in points of the desktop.
pub fn room() -> Size<Pixels> {
    let Screen {
        width,
        height,
        scale,
    } = state().screen;
    size(px(width / scale), px(height / scale))
}

/// Takes the pixels of a screen and the scale of the desktop on it.
fn take_screen(pixels: Size<Pixels>, scale: f32) {
    let screen = Screen {
        width: f32::from(pixels.width),
        height: f32::from(pixels.height),
        scale,
    };
    if screen.width > 0.0 && screen.height > 0.0 && scale > 0.0 {
        change(|state| state.screen = screen);
    }
}

/// Hears from the layer which screen a window of Wayland is on.
pub fn see_screen(points: Size<Pixels>, scale: f32) {
    take_screen(points.map(|side| side * scale), scale);
}

/// Before there is a window. In Wayland nobody knows yet where it will be, so
/// the widest screen counts, with the points that it has at least. The window
/// corrects it as it comes up.
pub fn see_first_screen(cx: &App) {
    let displays = cx.displays();
    let sizes = displays.iter().map(|display| display.bounds().size);
    let Some(widest) =
        sizes.max_by(|one, other| f32::from(one.width).total_cmp(&f32::from(other.width)))
    else {
        return;
    };
    if is_x11(cx) {
        // GPUI takes all the monitors for one screen.
        with_server(|server| {
            let scale = f32::from(server.whole.width) / f32::from(widest.width);
            take_screen(server.monitor(None)?, scale);
            Some(())
        });
    } else {
        take_screen(widest, 1.0);
    }
}

/// The size for a window that opens at this place of the desktop. Only X11 says
/// where that is.
pub fn opens_at(middle: Point<Pixels>, cx: &App) -> f32 {
    if is_x11(cx) {
        let scale = state().screen.scale;
        let monitor = with_server(|server| server.monitor(Some(middle * scale)));
        monitor
            .into_iter()
            .for_each(|pixels| take_screen(pixels, scale));
    }
    wanted()
}

/// Gives a new window its size before its first frame. Its place already has
/// room for it.
pub fn start(window: &mut Window, cx: &mut App) {
    change(|state| state.factor = wanted());
    window.bounds_changed(cx);
}

/// The window is often busy with a key or a click, so it waits for a frame.
pub fn ask(window: &Window) {
    window.on_next_frame(look);
}

/// Looks at the screen of the window, and gives the window the size that it
/// should have.
pub fn look(window: &mut Window, cx: &mut App) {
    if is_x11(cx) {
        let pixels = window.scale_factor();
        let middle = window.bounds().center() * pixels;
        let monitor = with_server(|server| server.monitor(Some(middle)));
        let scale = pixels / factor();
        monitor
            .into_iter()
            .for_each(|pixels| take_screen(pixels, scale));
    }
    let (before, now) = (factor(), wanted());
    if before == now {
        return grow_later(window, cx);
    }
    change(|state| state.factor = now);
    window.bounds_changed(cx);
    let least = keep_page(before, window);
    if is_x11(cx) {
        let least = least.map(|side| side * window.scale_factor() / now);
        with_server(|server| server.set_least(window, least));
    }
}

/// A window of Wayland keeps the least size that it opened with. After a change
/// to a larger size a person can make it too small. It grows back then, as soon
/// as its edge rests.
fn grow_later(window: &Window, cx: &App) {
    change(|state| state.change = state.change.wrapping_add(1));
    let seen = state().change;
    let wait = cx.background_executor().timer(QUIET);
    window
        .spawn(cx, async move |cx| {
            wait.await;
            cx.update(|window, _| {
                if state().change == seen {
                    keep_page(factor(), window);
                }
            })
            .ok();
        })
        .detach();
}

#[cfg(test)]
mod tests {
    use std::rc::Rc;

    use gpui::{
        AppContext as _, Context, InteractiveElement as _, IntoElement, Modifiers,
        ParentElement as _, Render, ScrollDelta, ScrollEvent, Styled as _, TestAppContext, Window,
        div, point, px,
    };
    use gpui_component::Root;
    use lanjut_core::store::Store;
    use serde_json::json;

    use super::*;
    use crate::scale::SETTING;
    use crate::workspace::{Sheet, Workspace};

    #[gpui::test]
    fn the_setting_and_its_keys_change_the_size(cx: &mut TestAppContext) {
        let name = format!("lanjut-size-{}", lanjut_core::model::new_id());
        let folder = std::env::temp_dir().join(name);
        let store = Store::open(&folder).unwrap();
        store.save_setting(SETTING, 150.into()).unwrap();
        crate::scale::load(&store.settings());
        cx.update(crate::init);
        let mut made = None;
        let (_, cx) = cx.add_window_view(|window, cx| {
            let workspace = cx.new(|cx| Workspace::new(store, window, cx));
            made = Some(workspace.clone());
            Root::new(workspace, window, cx)
        });
        let workspace = made.unwrap();
        workspace.update_in(cx, |this, window, cx| this.show_settings(true, window, cx));
        cx.run_until_parked();
        assert!(cx.debug_bounds("settings-tile").is_some());
        assert!(cx.debug_bounds("settings-size-row").is_some());

        workspace.update_in(cx, |this, window, cx| {
            this.show_settings(false, window, cx);
            this.show_sheet(Sheet::Preferences, window, cx);
        });
        cx.run_until_parked();
        assert!(cx.debug_bounds("preferences-size-row").is_some());

        workspace.update_in(cx, |_, window, cx| Workspace::listen_for_size(window, cx));
        // Automatic on a screen of 2560 by 1440, as the layer tells it.
        see_screen(size(px(2560.0), px(1440.0)), 1.0);
        let saved = || Store::open(&folder).unwrap().settings()[SETTING].clone();
        for (keys, percent, setting) in [
            ("ctrl-=", 175, json!(175)),
            ("ctrl--", 150, json!(150)),
            ("ctrl-0", 128, json!("auto")),
        ] {
            cx.simulate_keystrokes(keys);
            cx.run_until_parked();
            // The window of a test asks for no frames by itself.
            cx.update(look);
            assert_eq!(percent_of(choice()), percent);
            assert!(is_settled(), "{keys}");
            assert_eq!(factor(), percent as f32 / 100.0);
            assert_eq!(saved(), setting);
        }
        std::fs::remove_dir_all(folder).ok();
    }

    /// Adds up how far a page would scroll.
    struct Page(Rc<Cell<f32>>);

    impl Render for Page {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let gone = self.0.clone();
            let page = div().size_full().on_scroll(move |event, _, _| {
                if let ScrollDelta::Pixels(by) = event.delta {
                    gone.set(gone.get() + f32::from(by.y));
                }
            });
            div().size_full().child(crate::wheel::catcher()).child(page)
        }
    }

    #[gpui::test]
    fn ctrl_and_the_wheel_change_the_size_and_do_not_scroll(cx: &mut TestAppContext) {
        cx.update(crate::init);
        let gone = Rc::new(Cell::new(0.0));
        let page = gone.clone();
        let (_, cx) = cx.add_window_view(|_, _| Page(page));
        for held in [Modifiers::none(), Modifiers::control()] {
            cx.simulate_event(ScrollEvent {
                position: point(px(50.0), px(50.0)),
                delta: ScrollDelta::Pixels(point(px(0.0), px(-20.0))),
                modifiers: held,
                ..ScrollEvent::default()
            });
        }
        assert_eq!(gone.get(), -20.0);
    }
}
