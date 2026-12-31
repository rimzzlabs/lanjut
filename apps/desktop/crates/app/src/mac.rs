//! What macOS does in place of the calls to Windows. A function here has the
//! name of the one that it stands in for.

use std::path::PathBuf;

use gpui::{App, Hsla, Window};

pub fn usual_data_dir() -> Option<PathBuf> {
    let home = PathBuf::from(std::env::var_os("HOME")?);
    Some(home.join("Library/Application Support/Lanjut"))
}

/// Not read from macOS yet, so "System" shows every motion.
pub fn windows_moves() -> bool {
    true
}

/// Not read from macOS yet, so text of another program comes in without its
/// format.
pub fn clipboard_html() -> Option<String> {
    None
}

/// macOS has no cloak, and `placement::number` gives no number here.
pub fn cloak(_: isize, _: bool) {}

/// Only Windows fills new room of a window with a color of its class.
pub fn tint(_: &Window, _: Hsla) {}

/// An app that a terminal starts stays behind the others until it asks.
pub fn come_to_front(maximized: bool, window: &Window, cx: &App) {
    if maximized {
        window.zoom_window();
    }
    cx.activate(true);
}
