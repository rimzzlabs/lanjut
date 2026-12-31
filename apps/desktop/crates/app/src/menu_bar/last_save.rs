//! One last save when macOS ends the app: Quit in the Dock, a log out, a
//! restart, or a shutdown. gpui hears of it too late to ask a question.

use std::fs::File;

use gpui::{App, Context, Window};

use super::Open;
use crate::rescue;
use crate::workspace::{Sheet, Workspace};

/// A quit from the menu and a closed window save first and take the window
/// away, so nothing is left to do here then.
pub fn watch(cx: &App) {
    cx.on_app_quit(|cx| {
        save(cx);
        async {}
    })
    .detach();
}

fn save(cx: &mut App) {
    let open = cx.try_global::<Open>();
    let Some((window, workspace)) = open.and_then(|open| Some((open.0, open.1.upgrade()?))) else {
        return;
    };
    window
        .update(cx, |_, window, cx| {
            workspace.update(cx, |this, cx| this.save_last(window, cx));
        })
        .ok();
}

impl Workspace {
    fn save_last(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let editor = self.editor.clone();
        let work = editor.map(|editor| editor.update(cx, |editor, cx| editor.unsaved_work(cx)));
        let work = work.unwrap_or_default();
        let has_form = matches!(self.sheet, Some(Sheet::Profile(_) | Sheet::Application(_)));
        if work.is_empty() && !has_form {
            return;
        }
        let lock = self.store.root().join("store.lock");
        let in_time = rescue::in_time(move || {
            for one in &work {
                rescue::write(one);
            }
            // A form saves on this thread, so the store must be free for it.
            if has_form && let Ok(file) = File::options().write(true).open(lock) {
                file.lock().ok();
            }
        });
        if in_time && has_form {
            self.close_sheet(window, cx);
        }
    }
}
