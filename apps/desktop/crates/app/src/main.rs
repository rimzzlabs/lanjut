//! Lanjut for Windows.

#![windows_subsystem = "windows"]
// Only the smoke test uses some parts, and it runs on Windows only.
#![cfg_attr(not(windows), allow(unused_imports))]
// A build without the smoke test does not call them. Clippy runs with the
// feature too, and finds there what nothing uses.
#![cfg_attr(any(target_os = "macos", not(feature = "smoke")), allow(dead_code))]

mod after;
mod asks;
mod avatar;
mod balance;
mod bar;
mod blocks;
mod check_box;
mod chosen;
mod conflict;
mod control;
mod copy;
mod create;
mod dashes;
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
mod kept;
mod keys;
mod language;
mod last_save;
mod leave;
mod leaving;
mod letters;
mod library;
mod library_empty;
mod library_view;
mod limit;
mod links;
#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "macos")]
mod mac;
mod mark;
mod menu;
#[cfg(target_os = "macos")]
mod menu_bar;
mod motion;
mod moving;
mod narrow;
mod notice;
mod old_lanjut;
mod open_tabs;
mod over;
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
mod ring;
#[cfg(windows)]
mod running;
mod scale;
mod settle;
mod sheet;
mod shell;
mod slide;
mod slider;
#[cfg_attr(target_os = "macos", path = "smoke_mac.rs")]
#[cfg_attr(
    all(not(target_os = "macos"), not(feature = "smoke")),
    path = "smoke_off.rs"
)]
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
mod visible;
mod warm;
mod wheel;
mod when;
mod word;
mod workspace;
mod wrong;

use std::path::PathBuf;

use gpui::{App, AppContext as _, KeyBinding, Styled as _};
use gpui_component::Root;
#[cfg(not(target_os = "macos"))]
use gpui_component::input;
use lanjut_core::store::Store;

use crate::editor::{CONTEXT, PastePhoto, Redo, Save, Undo};
use crate::keys::command;
use crate::rich::{FIELD, Nest, Unnest};

/// Another folder for the data, for tests.
const DATA_DIR: &str = "LANJUT_DATA_DIR";

#[cfg(windows)]
fn usual_data_dir() -> Option<PathBuf> {
    Some(PathBuf::from(std::env::var_os("APPDATA")?).join("Lanjut"))
}
#[cfg(target_os = "linux")]
use linux::usual_data_dir;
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
        KeyBinding::new(command!("z"), Undo, in_editor),
        KeyBinding::new(command!("y"), Redo, in_editor),
        KeyBinding::new(command!("shift-z"), Redo, in_editor),
        KeyBinding::new(command!("s"), Save, in_editor),
        KeyBinding::new(command!("v"), PastePhoto, in_editor),
        // On macOS the field has this key already.
        #[cfg(not(target_os = "macos"))]
        KeyBinding::new("ctrl-shift-z", input::Redo, Some("Input")),
        KeyBinding::new("tab", Nest, Some(FIELD)),
        KeyBinding::new("shift-tab", Unnest, Some(FIELD)),
    ]);
    if scale::CAN_RESIZE {
        bind_sizes(cx);
    }
}

fn bind_sizes(cx: &mut App) {
    cx.bind_keys([
        // On some keyboards the plus needs Shift, and on others it does not.
        KeyBinding::new(command!("="), scale::Larger, None),
        KeyBinding::new(command!("+"), scale::Larger, None),
        KeyBinding::new(command!("shift-="), scale::Larger, None),
        KeyBinding::new(command!("shift-+"), scale::Larger, None),
        KeyBinding::new(command!("-"), scale::Smaller, None),
        KeyBinding::new(command!("0"), scale::UsualSize, None),
    ]);
}

fn run() {
    #[cfg(windows)]
    running::tell();
    let folder = data_dir();
    // A start that fails says why in the window.
    let opened = splash::open(folder.as_ref());
    old_lanjut::look();
    if let Ok(store) = &opened {
        old_lanjut::bring_preferences(store);
    }
    let settings = opened.as_ref().map(Store::settings).unwrap_or_default();
    let place = placement::Place::read(&settings);
    scale::load(&settings);
    language::load(&settings, || sys_locale::get_locales().collect());
    #[cfg(not(target_os = "linux"))]
    use gpui_platform::application;
    #[cfg(target_os = "linux")]
    use linux::application;
    application().with_assets(icons::Assets).run(move |cx| {
        init(cx);
        #[cfg(target_os = "macos")]
        menu_bar::install(cx);
        #[cfg(target_os = "linux")]
        linux::install(cx);
        last_save::watch(cx);
        rescue::install();
        feedback::outside::connect(cx);
        #[cfg(not(any(target_os = "linux", target_os = "macos")))]
        old_lanjut::tell_at_start(cx);
        cx.on_window_closed(|cx, _| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();
        cx.open_window(placement::options(place, cx), move |window, cx| {
            #[cfg(target_os = "linux")]
            linux::open(window, cx);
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

#[cfg(all(test, target_os = "macos"))]
mod tests {
    use gpui::{Action, TestAppContext};

    use super::*;

    #[gpui::test]
    fn the_shortcuts_of_the_app_use_cmd_on_macos(cx: &mut TestAppContext) {
        cx.update(init);
        let keys = |action: &dyn Action| {
            cx.update(|cx| {
                let keymap = cx.key_bindings();
                let keymap = keymap.borrow();
                let bindings = keymap.bindings_for_action(action);
                let strokes = bindings.flat_map(KeyBinding::keystrokes);
                let os = gpui::OperatingSystem::Mac;
                strokes
                    .map(|key| key.inner().unparse(os))
                    .collect::<Vec<_>>()
            })
        };
        assert_eq!(keys(&Undo), ["cmd-z"]);
        assert_eq!(keys(&Redo), ["cmd-y", "cmd-shift-z"]);
        assert_eq!(keys(&Save), ["cmd-s"]);
        assert_eq!(keys(&PastePhoto), ["cmd-v"]);
        assert_eq!(keys(&gpui_component::input::Redo), ["cmd-shift-z"]);
        let sizes: [&dyn Action; 3] = [&scale::Smaller, &scale::UsualSize, &scale::Larger];
        if !scale::CAN_RESIZE {
            assert!(sizes.iter().all(|size| keys(*size).is_empty()));
            cx.update(bind_sizes);
        }
        assert_eq!(keys(&scale::Smaller), ["cmd--"]);
        assert_eq!(keys(&scale::UsualSize), ["cmd-0"]);
        let larger = ["cmd-=", "cmd-+", "cmd-shift-=", "cmd-shift-+"];
        assert_eq!(keys(&scale::Larger), larger);
    }
}
