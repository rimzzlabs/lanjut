//! Lanjut for Windows.

#![windows_subsystem = "windows"]

mod avatar;
mod conflict;
mod copy;
mod create;
mod download;
mod editor;
mod faces;
mod field;
mod files;
mod icons;
mod library;
mod library_empty;
mod library_view;
mod links;
mod menu;
mod motion;
mod open_tabs;
mod page;
mod popup;
mod preferences;
mod preview;
mod problems;
mod profiles;
mod rich;
mod sheet;
mod shell;
mod slider;
mod smoke;
mod templates;
mod theme;
mod tile;
mod ui;
mod when;
mod workspace;

use std::path::PathBuf;

use gpui::{
    App, AppContext as _, Bounds, KeyBinding, TitlebarOptions, WindowBounds, WindowOptions, px,
    size,
};
use gpui_component::Root;
use lanjut_core::store::Store;

use crate::editor::{CONTEXT, PastePhoto, Redo, Save, Undo};
use crate::workspace::Workspace;

/// Another folder for the data, for tests.
const DATA_DIR: &str = "LANJUT_DATA_DIR";

fn data_dir() -> Option<PathBuf> {
    std::env::var_os(DATA_DIR)
        .map(PathBuf::from)
        .or_else(|| Some(PathBuf::from(std::env::var_os("APPDATA")?).join("Lanjut")))
}

fn init(cx: &mut App) {
    gpui_component::init(cx);
    theme::load_fonts(cx);
    faces::load_family(theme::FONT, cx);
    let in_editor = Some(CONTEXT);
    let in_field = format!("{CONTEXT} > Input");
    let in_field = Some(in_field.as_str());
    // A text field has its own undo. Here the document's undo wins, so one
    // key goes back through every change in order.
    cx.bind_keys([
        KeyBinding::new("ctrl-z", Undo, in_editor),
        KeyBinding::new("ctrl-y", Redo, in_editor),
        KeyBinding::new("ctrl-shift-z", Redo, in_editor),
        KeyBinding::new("ctrl-s", Save, in_editor),
        KeyBinding::new("ctrl-v", PastePhoto, in_editor),
        KeyBinding::new("ctrl-z", Undo, in_field),
        KeyBinding::new("ctrl-y", Redo, in_field),
        KeyBinding::new("ctrl-shift-z", Redo, in_field),
    ]);
}

fn window_options(visible: bool, cx: &App) -> WindowOptions {
    let bounds = Bounds::centered(None, size(px(1440.0), px(900.0)), cx);
    WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        window_min_size: Some(size(px(900.0), px(600.0))),
        titlebar: Some(TitlebarOptions {
            title: Some(copy::APP.into()),
            ..TitlebarOptions::default()
        }),
        focus: visible,
        show: visible,
        app_id: Some("Lanjut".into()),
        ..WindowOptions::default()
    }
}

fn run() -> Result<(), String> {
    let folder = data_dir().ok_or("Windows gave no folder for the data")?;
    let store = Store::open(folder).map_err(|error| error.to_string())?;
    gpui_platform::application()
        .with_assets(icons::Assets)
        .run(move |cx| {
            init(cx);
            cx.on_window_closed(|cx, _| {
                if cx.windows().is_empty() {
                    cx.quit();
                }
            })
            .detach();
            cx.open_window(window_options(true, cx), |window, cx| {
                let workspace = cx.new(|cx| Workspace::new(store, window, cx));
                cx.new(|cx| Root::new(workspace, window, cx))
            })
            .detach();
        });
    Ok(())
}

fn main() {
    let has = |name: &str| std::env::args().any(|argument| argument == name);
    let measure = has("--measure");
    if measure || has("--smoke-test") {
        std::process::exit(smoke::run(measure));
    }
    if let Err(error) = run() {
        eprintln!("{error}");
        std::process::exit(1);
    }
}
