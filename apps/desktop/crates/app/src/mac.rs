//! What macOS does in place of the calls to Windows. A function here has the
//! name of the one that it stands in for.

use std::cell::Cell;
use std::path::PathBuf;

use gpui::{App, Hsla, Window};
use gpui_component::Root;

mod clipboard;
mod code_font;
mod objc;
mod turns;
mod window_menu;

pub use clipboard::clipboard_html;
pub use code_font::load as load_code_font;
pub use turns::keep as keep_turns;
pub use window_menu::{know as know_window_menu, own_full_screen, repeats_key};

thread_local! {
    static PIXELS: Cell<f32> = const { Cell::new(1.0) };
}

/// How many pixels the window draws for each point: 2 on a Retina screen.
pub fn pixels() -> f32 {
    PIXELS.get()
}

fn see_pixels(window: &Window) {
    PIXELS.set(window.scale_factor());
}

/// Hears of each other screen before the window draws there. gpui makes the
/// first frame before this runs, so `come_to_front` looks first.
pub fn follow_pixels(cx: &App) {
    cx.observe_new::<Root>(|_, window, cx| {
        if let Some(window) = window {
            see_pixels(window);
            cx.observe_window_bounds(window, |_, window, _| see_pixels(window))
                .detach();
        }
    })
    .detach();
}

pub fn usual_data_dir() -> Option<PathBuf> {
    let home = PathBuf::from(std::env::var_os("HOME")?);
    Some(home.join("Library/Application Support/Lanjut"))
}

/// Not read from macOS yet, so "System" shows every motion.
pub fn windows_moves() -> bool {
    true
}

/// Adds HTML to the text that GPUI just wrote, for other programs.
#[allow(dead_code, reason = "`rich/clipboard.rs` calls it after the next join")]
pub fn add_clipboard_html(html: &str) {
    clipboard::add_html(html);
}

/// macOS has no cloak, and `placement::number` gives no number here.
pub fn cloak(_: isize, _: bool) {}

/// Only Windows fills new room of a window with a color of its class.
pub fn tint(_: &Window, _: Hsla) {}

/// An app that a terminal starts stays behind the others until it asks. This
/// runs before the first frame.
pub fn come_to_front(maximized: bool, window: &Window, cx: &App) {
    see_pixels(window);
    if maximized {
        window.zoom_window();
    }
    cx.activate(true);
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::rc::Rc;

    use gpui::{AppContext as _, Context, IntoElement, Render, TestAppContext, canvas};

    use super::*;

    /// Writes down the pixels that it finds while it draws.
    struct Drawn(Rc<RefCell<Vec<f32>>>);

    impl Render for Drawn {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let seen = self.0.clone();
            canvas(
                |_, _, _| (),
                move |_, (), _, _| seen.borrow_mut().push(pixels()),
            )
        }
    }

    #[gpui::test]
    fn each_frame_knows_the_pixels_of_its_screen(cx: &mut TestAppContext) {
        cx.update(crate::init);
        cx.update(|cx| follow_pixels(cx));
        PIXELS.set(9.0);
        let seen = Rc::new(RefCell::new(Vec::new()));
        let drawn = seen.clone();
        let (_, cx) = cx.add_window_view(move |window, cx| {
            crate::placement::reveal(false, window, cx);
            Root::new(cx.new(|_| Drawn(drawn)), window, cx)
        });
        cx.run_until_parked();
        assert!(!seen.borrow().is_empty());
        assert!(seen.take().iter().all(|now| *now == 2.0));

        for screen in [1.0, 2.0] {
            cx.simulate_scale_factor_change(screen);
            cx.run_until_parked();
            let frames = seen.take();
            assert!(!frames.is_empty());
            assert!(frames.iter().all(|now| *now == screen), "{frames:?}");
        }
    }
}
