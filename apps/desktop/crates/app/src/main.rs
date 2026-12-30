//! Lanjut for Windows.

#![windows_subsystem = "windows"]
// Only the smoke test uses some parts, and it runs on Windows only.
#![cfg_attr(target_os = "macos", allow(dead_code, unused_imports))]

mod after;
mod asks;
mod avatar;
mod balance;
mod blocks;
mod conflict;
mod control;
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
mod flight;
mod fold;
mod glide;
mod glow;
mod grab;
mod icons;
mod import_box;
mod joined;
mod language;
mod leave;
mod leaving;
mod letters;
mod library;
mod library_empty;
mod library_view;
mod limit;
mod links;
#[cfg(target_os = "macos")]
mod mac;
mod mark;
mod menu;
mod motion;
mod moving;
mod narrow;
mod open_tabs;
mod page;
mod pages;
mod panels;
mod passage;
mod placement;
mod popup;
mod preferences;
mod preview;
mod problems;
mod profiles;
mod rescue;
mod rich;
mod scale;
mod settle;
mod sheet;
mod shell;
mod slide;
mod slider;
#[cfg_attr(target_os = "macos", path = "smoke_mac.rs")]
mod smoke;
mod splash;
mod swap;
mod templates;
mod theme;
mod tile;
mod titlebar;
mod toast;
mod tours;
mod tracker;
mod ui;
mod wheel;
mod when;
mod word;
mod workspace;
mod wrong;

use std::path::PathBuf;

use gpui::{App, AppContext as _, KeyBinding, Styled as _};
use gpui_component::{Root, input};
use lanjut_core::store::Store;

use crate::editor::{CONTEXT, PastePhoto, Redo, Save, Undo};
use crate::rich::{FIELD, Nest, Unnest};

/// Another folder for the data, for tests.
const DATA_DIR: &str = "LANJUT_DATA_DIR";

#[cfg(windows)]
fn usual_data_dir() -> Option<PathBuf> {
    Some(PathBuf::from(std::env::var_os("APPDATA")?).join("Lanjut"))
}
#[cfg(target_os = "macos")]
use mac::usual_data_dir;

fn data_dir() -> Option<PathBuf> {
    std::env::var_os(DATA_DIR)
        .map(PathBuf::from)
        .or_else(usual_data_dir)
}

fn init(cx: &mut App) {
    gpui_component::init(cx);
    toast::init(cx);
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
        // On some keyboards the plus needs Shift, and on others it does not.
        KeyBinding::new("ctrl-=", scale::Larger, None),
        KeyBinding::new("ctrl-+", scale::Larger, None),
        KeyBinding::new("ctrl-shift-=", scale::Larger, None),
        KeyBinding::new("ctrl-shift-+", scale::Larger, None),
        KeyBinding::new("ctrl--", scale::Smaller, None),
        KeyBinding::new("ctrl-0", scale::UsualSize, None),
    ]);
}

fn run() {
    let folder = data_dir();
    // A start that fails says why in the window.
    let opened = splash::open(folder.as_ref());
    let settings = opened.as_ref().map(Store::settings).unwrap_or_default();
    let place = placement::Place::read(&settings);
    scale::load(&settings);
    language::load(&settings, || sys_locale::get_locales().collect());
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
            cx.open_window(placement::options(place, cx), move |window, cx| {
                scale::install(window);
                let splash = cx.new(|cx| splash::Splash::new(folder, opened, window, cx));
                splash::reveal(place, window, cx);
                cx.new(|cx| Root::new(splash, window, cx).font(theme::window_font()))
            })
            .detach();
        });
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
    run();
}
