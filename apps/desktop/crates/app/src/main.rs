//! Lanjut for Windows.

#![windows_subsystem = "windows"]

mod after;
mod avatar;
mod conflict;
mod copy;
mod create;
mod download;
mod drawer;
mod edit_lock;
mod editor;
mod faces;
mod feedback;
mod field;
mod file_drag;
mod files;
mod guide;
mod icons;
mod import_box;
mod language;
mod leave;
mod library;
mod library_empty;
mod library_view;
mod limit;
mod links;
mod menu;
mod motion;
mod narrow;
mod open_tabs;
mod page;
mod popup;
mod preferences;
mod preview;
mod problems;
mod profiles;
mod rescue;
mod rich;
mod sheet;
mod shell;
mod slider;
mod smoke;
mod templates;
mod theme;
mod tile;
mod tours;
mod tracker;
mod ui;
mod when;
mod word;
mod workspace;

use std::path::PathBuf;

use gpui::{
    App, AppContext as _, Bounds, KeyBinding, Styled as _, TitlebarOptions, WindowBounds,
    WindowOptions, px, size,
};
use gpui_component::{Root, input};
use lanjut_core::store::Store;

use crate::editor::{CONTEXT, PastePhoto, Redo, Save, Undo};
use crate::rich::{FIELD, Nest, Unnest};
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
    // A text field has an undo of its own, as in the web app. These keys only
    // reach the résumé when no field has the focus.
    cx.bind_keys([
        KeyBinding::new("ctrl-z", Undo, in_editor),
        KeyBinding::new("ctrl-y", Redo, in_editor),
        KeyBinding::new("ctrl-shift-z", Redo, in_editor),
        KeyBinding::new("ctrl-s", Save, in_editor),
        KeyBinding::new("ctrl-v", PastePhoto, in_editor),
        KeyBinding::new("ctrl-shift-z", input::Redo, Some("Input")),
        KeyBinding::new("tab", Nest, Some(FIELD)),
        KeyBinding::new("shift-tab", Unnest, Some(FIELD)),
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
    language::load(&store.settings(), || sys_locale::get_locales().collect());
    gpui_platform::application()
        .with_assets(icons::Assets)
        .run(move |cx| {
            init(cx);
            rescue::install();
            feedback::outside::connect(cx);
            cx.on_window_closed(|cx, _| {
                if cx.windows().is_empty() {
                    cx.quit();
                }
            })
            .detach();
            cx.open_window(window_options(true, cx), |window, cx| {
                let workspace = cx.new(|cx| Workspace::new(store, window, cx));
                workspace.update(cx, |_, cx| Workspace::watch_windows(window, cx));
                cx.new(|cx| Root::new(workspace, window, cx).font(theme::window_font()))
            })
            .detach();
        });
    Ok(())
}

fn main() {
    for argument in std::env::args() {
        let part = argument
            .strip_prefix(smoke::SMOKE)
            .and_then(|rest| rest.strip_prefix('='));
        if argument == smoke::SMOKE {
            std::process::exit(smoke::run_all());
        } else if argument == smoke::MEASURE {
            std::process::exit(smoke::run(argument));
        } else if let Some(part) = part {
            std::process::exit(smoke::run(part.into()));
        }
    }
    if let Err(error) = run() {
        eprintln!("{error}");
        std::process::exit(1);
    }
}
