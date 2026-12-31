//! The menu bar of macOS, and what its items do. A key goes to the window
//! first, and to the menu only when nothing in the window took it, so no key
//! acts twice.

pub mod last_save;

use gpui::{
    AnyWindowHandle, App, Context, Global, KeyBinding, Menu, MenuItem, OsAction, SystemMenuType,
    WeakEntity, Window, actions,
};
use gpui_component::{WindowExt as _, input};

use crate::copy::{APP, menu_bar as text};
use crate::editor::Save;
use crate::workspace::{Page, Workspace};

actions!(
    lanjut,
    [
        Hide,
        HideOthers,
        ShowAll,
        Quit,
        CloseTab,
        CloseWindow,
        Minimize,
        Zoom,
        FullScreen
    ]
);

/// The window with the pages, from the end of the start on.
struct Open(AnyWindowHandle, WeakEntity<Workspace>);

impl Global for Open {}

pub fn install(cx: &mut App) {
    crate::mac::follow_pixels(cx);
    crate::mac::keep_turns();
    crate::mac::own_full_screen();
    crate::mac::load_code_font(cx);
    cx.bind_keys([
        KeyBinding::new("cmd-h", Hide, None),
        KeyBinding::new("cmd-alt-h", HideOthers, None),
        KeyBinding::new("cmd-q", Quit, None),
        KeyBinding::new("cmd-w", CloseTab, None),
        KeyBinding::new("cmd-shift-w", CloseWindow, None),
        KeyBinding::new("cmd-m", Minimize, None),
        // The menu shows the first of the two. The other is the one of macOS.
        KeyBinding::new("ctrl-cmd-f", FullScreen, None),
        KeyBinding::new("fn-f", FullScreen, None),
    ]);
    cx.on_action(|_: &Hide, cx| cx.hide());
    cx.on_action(|_: &HideOthers, cx| cx.hide_other_apps());
    cx.on_action(|_: &ShowAll, cx| cx.unhide_other_apps());
    // The window is busy with the key, so each of these waits for it.
    cx.on_action(|_: &Quit, cx| cx.defer(quit));
    cx.on_action(|_: &CloseTab, cx| {
        in_front(cx, |window, cx| {
            // A panel of macOS over the window has the keyboard.
            if window.is_window_active() && !window.has_active_dialog(cx) {
                in_workspace(window, cx, Workspace::close_front);
            }
        });
    });
    cx.on_action(|_: &CloseWindow, cx| {
        in_front(cx, |window, cx| {
            if window.is_window_active() {
                in_workspace(window, cx, Workspace::ask_to_close);
            }
        });
    });
    cx.on_action(|_: &Minimize, cx| in_front(cx, |window, _| window.minimize_window()));
    cx.on_action(|_: &Zoom, cx| in_front(cx, |window, _| window.zoom_window()));
    cx.on_action(|_: &FullScreen, cx| {
        if !crate::mac::repeats_key() {
            in_front(cx, |window, _| window.toggle_fullscreen());
        }
    });
    show(false, cx);
}

/// Shows the names in the language of the interface.
pub fn show(is_full: bool, cx: &App) {
    let full = if is_full { text::NOT_FULL } else { text::FULL };
    cx.set_menus([
        Menu::new(APP).items([
            MenuItem::os_submenu(text::SERVICES, SystemMenuType::Services),
            MenuItem::separator(),
            MenuItem::action(text::HIDE, Hide),
            MenuItem::action(text::HIDE_OTHERS, HideOthers),
            MenuItem::action(text::SHOW_ALL, ShowAll),
            MenuItem::separator(),
            MenuItem::action(text::QUIT, Quit),
        ]),
        Menu::new(text::FILE).items([
            MenuItem::action(text::SAVE, Save),
            MenuItem::separator(),
            MenuItem::action(text::CLOSE_TAB, CloseTab),
            MenuItem::action(text::CLOSE_WINDOW, CloseWindow),
        ]),
        Menu::new(text::EDIT).items([
            MenuItem::os_action(text::UNDO, input::Undo, OsAction::Undo),
            MenuItem::os_action(text::REDO, input::Redo, OsAction::Redo),
            MenuItem::separator(),
            MenuItem::os_action(text::CUT, input::Cut, OsAction::Cut),
            MenuItem::os_action(text::COPY, input::Copy, OsAction::Copy),
            MenuItem::os_action(text::PASTE, input::Paste, OsAction::Paste),
            MenuItem::os_action(text::SELECT_ALL, input::SelectAll, OsAction::SelectAll),
        ]),
        Menu::new(text::WINDOW).items([
            MenuItem::action(text::MINIMIZE, Minimize),
            MenuItem::action(text::ZOOM, Zoom),
            MenuItem::separator(),
            MenuItem::action(full, FullScreen),
        ]),
    ]);
    crate::mac::know_window_menu();
}

fn in_front(cx: &mut App, act: impl FnOnce(&mut Window, &mut App) + 'static) {
    cx.defer(move |cx| {
        if let Some(window) = cx.active_window() {
            window.update(cx, |_, window, cx| act(window, cx)).ok();
        }
    });
}

/// Before the pages are there nothing can be lost, so the window only goes.
fn in_workspace(
    window: &mut Window,
    cx: &mut App,
    act: fn(&mut Workspace, &mut Window, &mut Context<Workspace>),
) {
    let open = cx.try_global::<Open>();
    match open.and_then(|open| open.1.upgrade()) {
        Some(workspace) => workspace.update(cx, |this, cx| act(this, window, cx)),
        None => window.remove_window(),
    }
}

/// Closes the window with its questions. The app ends with its last window.
fn quit(cx: &mut App) {
    let open = cx.try_global::<Open>().map(|open| open.0);
    let Some(window) = open.or_else(|| cx.windows().first().copied()) else {
        return cx.quit();
    };
    let asked = window.update(cx, |_, window, cx| {
        in_workspace(window, cx, Workspace::ask_to_close);
        // The question can be in a window that is in the Dock.
        if window.has_active_dialog(cx) && !window.is_window_active() {
            window.activate_window();
        }
    });
    if asked.is_err() {
        cx.quit();
    }
}

impl Workspace {
    /// Lets the menu bar act on this window, and follow it to full screen.
    pub fn follow_menu_bar(window: &mut Window, cx: &mut Context<Self>) {
        let this = cx.weak_entity();
        cx.set_global(Open(window.window_handle(), this));
        let mut was_full = window.is_fullscreen();
        show(was_full, cx);
        cx.observe_window_bounds(window, move |_, window, cx| {
            if window.is_fullscreen() != was_full {
                was_full = !was_full;
                show(was_full, cx);
            }
        })
        .detach();
    }

    /// Closes the tab on screen, or the window when none shows. What covers
    /// the page has the keyboard, so the tab behind it stays.
    fn close_front(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let covered = self.sheet.is_some() || self.feedback_sheet.open;
        if covered || self.tours.shown().is_some() {
            return;
        }
        let shown = self.shown(cx).filter(|_| self.page == Page::Editor);
        match shown {
            Some(id) => self.close_tab(&id, window, cx),
            None => self.ask_to_close(window, cx),
        }
    }
}

#[cfg(test)]
mod tests;
