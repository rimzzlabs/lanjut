//! What Linux does in place of the calls to Windows. A function here has the
//! name of the one that it stands in for.

use std::cell::Cell;
use std::ffi::OsString;
use std::path::PathBuf;
use std::rc::Rc;

use gpui::{App, Hsla, Window};
use gpui_component::Root;

use crate::scale;

mod clipboard;
mod dialogs;
mod frame;
mod layer;
mod monitors;

pub use clipboard::{clipboard_html, clipboard_item, copy, own_copy};
pub use dialogs::tell_if_refused;
pub use frame::{around, edges, has_button, keep_page, least, moves, place_of, pulls, runs};
pub use layer::{Placed, application, last_word};
pub use monitors::Server;

/// The `StartupWMClass` of our desktop entry. The desktop finds the name
/// and the icon of a window by it. The entry itself is `Lanjut.desktop`, as in the
/// versions before this app, so an icon in the dock stays.
pub const APP_ID: &str = "lanjut";

/// The fonts of the code and of Chinese signs, in the files of the templates.
/// No Linux has the ones of Windows, and not each has a Chinese one.
const FAMILIES: [&str; 2] = ["GeistMono", "NotoSansSC"];

thread_local! {
    static PIXELS: Cell<f32> = const { Cell::new(1.0) };
}

/// Runs before the first window, because gpui remembers a font that it did not
/// find.
pub fn install(cx: &mut App) {
    for family in FAMILIES {
        crate::faces::load_family(family, cx);
    }
    scale::see_first_screen(cx);
    cx.observe_new::<Root>(|_, window, cx| {
        if let Some(window) = window {
            see_pixels(window);
            clipboard::open(window, cx);
            cx.observe_window_bounds(window, |_, window, cx| {
                see_pixels(window);
                frame::undo_growth(window, cx);
                window.defer(cx, scale::look);
            })
            .detach();
            window
                .observe_window_display(|window, cx| window.defer(cx, scale::look))
                .detach();
        }
    })
    .detach();
}

/// How many pixels the window draws for each point.
pub fn pixels() -> f32 {
    PIXELS.get()
}

fn see_pixels(window: &Window) {
    PIXELS.set(window.scale_factor());
}

pub fn usual_data_dir() -> Option<PathBuf> {
    data_dir("Lanjut")
}

/// The folder of an app beside the data of the other apps. The older Lanjut goes
/// by the same rule.
pub fn data_dir(name: &str) -> Option<PathBuf> {
    let (data, home) = (std::env::var_os("XDG_DATA_HOME"), std::env::var_os("HOME"));
    Some(data_home(data, home)?.join(name))
}

/// The XDG rule: a path that is not absolute does not count.
fn data_home(data: Option<OsString>, home: Option<OsString>) -> Option<PathBuf> {
    let given = data.map(PathBuf::from).filter(|path| path.is_absolute());
    given.or_else(|| Some(PathBuf::from(home?).join(".local/share")))
}

/// Hears of a closed window. On Wayland, GPUI panics if a frame sets this, and
/// the first page is made in a frame (gpui issue 1075). So it waits for the end
/// of the frame. The button of the strip asks the same.
pub fn on_close(
    close: impl Fn(&mut Window, &mut App) -> bool + 'static,
    window: &Window,
    cx: &mut App,
) {
    let close = Rc::new(close);
    frame::closes_with(close.clone(), cx);
    window
        .spawn(cx, async move |cx| {
            cx.update(|window, cx| {
                window.on_window_should_close(cx, move |window, cx| close(window, cx));
            })
            .ok();
        })
        .detach();
}

/// Not read from the desktop yet, so "System" shows every motion.
pub fn windows_moves() -> bool {
    true
}

/// Linux has no cloak, and `placement::number` gives no number here.
pub fn cloak(_: isize, _: bool) {}

/// Only Windows fills new room of a window with a color of its class.
pub fn tint(_: &Window, _: Hsla) {}

/// Runs as the window opens, before its first frame.
pub fn open(window: &mut Window, cx: &mut App) {
    scale::start(window, cx);
}

/// Runs before the first frame.
pub fn come_to_front(maximized: bool, window: &mut Window) {
    see_pixels(window);
    frame::tell_shadow(window);
    if maximized {
        window.zoom_window();
    }
}

#[cfg(test)]
mod tests {
    use gpui::TestAppContext;
    use lanjut_core::fonts::{FILES, FaceId};

    use super::*;

    fn folder(data: Option<&str>, home: Option<&str>) -> Option<PathBuf> {
        Some(data_home(data.map(OsString::from), home.map(OsString::from))?.join("Lanjut"))
    }

    #[test]
    fn the_data_is_where_xdg_says() {
        let home = Some("/home/a");
        let usual = Some(PathBuf::from("/home/a/.local/share/Lanjut"));
        assert_eq!(folder(None, home), usual);
        assert_eq!(folder(Some(""), home), usual);
        assert_eq!(folder(Some("data"), home), usual);
        assert_eq!(folder(Some("/data"), home), Some("/data/Lanjut".into()));
        assert_eq!(folder(None, None), None);
    }

    #[test]
    fn the_window_belongs_to_its_desktop_entry() {
        let entry = include_str!("../../../linux/Lanjut.desktop");
        let has = |line: String| entry.lines().any(|other| other == line);
        assert!(has(format!("StartupWMClass={APP_ID}")));
        assert!(has(format!("Icon={APP_ID}")));
        assert!(has(format!("Exec={APP_ID}")));
    }

    #[test]
    fn the_fonts_of_the_window_are_in_the_app() {
        for (family, name) in FAMILIES
            .into_iter()
            .zip([crate::editor::code::MONO, crate::theme::CHINESE])
        {
            let mut faces = (0..FILES.len())
                .map(FaceId)
                .filter(|face| face.file().family == family);
            assert!(faces.clone().count() > 0);
            assert!(faces.all(|face| face.system_family() == name));
        }
    }

    #[gpui::test]
    fn the_shortcuts_of_the_app_use_ctrl(cx: &mut TestAppContext) {
        cx.update(crate::init);
        cx.update(|cx| {
            let keymap = cx.key_bindings();
            let keymap = keymap.borrow();
            let keys: Vec<_> = keymap
                .bindings_for_action(&crate::editor::Save)
                .flat_map(gpui::KeyBinding::keystrokes)
                .map(|key| key.inner().unparse(gpui::OperatingSystem::Linux))
                .collect();
            assert_eq!(keys, ["ctrl-s"]);
        });
    }
}
