//! What happens to work that is not saved: the "Not saved" button in the bar,
//! the question before it leaves the screen, and the question which version to
//! keep after another window got to the file first.

use std::cell::Cell;
use std::rc::Rc;

use gpui::{
    Anchor, App, Context, Entity, IntoElement, ParentElement as _, Styled as _, Window, div,
    prelude::FluentBuilder as _, px,
};
use gpui_component::{WindowExt as _, alert::Alert, dialog::DialogFooter, v_flex};

use crate::conflict::{self, Choice, Kind};
use crate::copy::{conflict as versions, leave as text};
use crate::editor::{Editor, Unsaved};
use crate::popup::Popup;
use crate::theme;
use crate::ui::{self, Look};
use crate::workspace::{Page, Workspace};

/// What the person was about to do when unsaved work stopped them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Leaving {
    /// The tab on screen closes.
    Close,
    /// The window closes, and Lanjut with it.
    Window,
    /// Another résumé takes the place of the open one.
    Switch,
}

type Go = Rc<dyn Fn(&mut Window, &mut App)>;

/// Asks before unsaved work goes away. The dialog follows the save: once the
/// work is saved, it only offers to go on.
fn ask(leaving: Leaving, editor: &Entity<Editor>, go: Go, window: &mut Window, cx: &mut App) {
    let editor = editor.clone();
    let title = editor.read(cx).resume().title.clone();
    let failed = Rc::new(Cell::new(false));
    window.open_dialog(cx, move |dialog, _, cx| {
        let unsaved = editor.read(cx).unsaved(cx);
        let words = text::words(leaving);
        let mut footer = DialogFooter::new().child(
            ui::plain("stay", Look::Outline, words.stay, cx)
                .on_click(|_, window, cx| window.close_dialog(cx)),
        );
        if unsaved.is_some() {
            let go = go.clone();
            footer = footer.child(ui::plain("drop", Look::Danger, words.drop, cx).on_click(
                move |_, window, cx| {
                    window.close_dialog(cx);
                    go(window, cx);
                },
            ));
        }
        if unsaved.as_ref().is_none_or(Unsaved::can_save) {
            let (editor, go, failed) = (editor.clone(), go.clone(), failed.clone());
            let label = if unsaved.is_some() {
                words.save
            } else {
                words.leave
            };
            footer = footer.child(ui::plain("save", Look::Primary, label, cx).on_click(
                move |_, window, cx| {
                    if editor.update(cx, |editor, cx| editor.save(cx)) {
                        window.close_dialog(cx);
                        go(window, cx);
                    } else {
                        failed.set(true);
                        window.refresh();
                    }
                },
            ));
        }
        let reason = unsaved.as_ref().map_or_else(
            || text::SAVED.to_owned(),
            |unsaved| format!("{} {}", text::reason(unsaved), text::DROP),
        );
        dialog
            .w(px(512.0))
            .bg(theme::card(cx))
            .title(text::title(leaving, &title))
            .close_button(false)
            .overlay_closable(false)
            .child(
                v_flex()
                    .gap(px(12.0))
                    .child(ui::muted(reason, 14.0, cx))
                    .when(failed.get() && unsaved.is_some(), |this| {
                        this.child(Alert::error("save-failed", text::SAVE_FAILED))
                    }),
            )
            .footer(footer)
    });
}

impl Workspace {
    /// Runs something that takes the work on screen away. It is saved first.
    /// If that fails, the person decides, and `go` waits for the choice.
    pub fn leave_editor(
        &mut self,
        leaving: Leaving,
        window: &mut Window,
        cx: &mut Context<Self>,
        go: impl Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static,
    ) {
        let Some(editor) = self.editor.clone() else {
            return go(self, window, cx);
        };
        if editor.update(cx, |editor, cx| editor.save(cx)) {
            return go(self, window, cx);
        }
        // The conflict dialog already asks about the résumé on screen.
        if self.page == Page::Editor && editor.read(cx).conflict().is_some() {
            return self.ask_which(window, cx);
        }
        let this = cx.entity();
        let go = move |window: &mut Window, cx: &mut App| {
            this.update(cx, |this, cx| go(this, window, cx));
        };
        ask(leaving, &editor, Rc::new(go), window, cx);
    }

    /// Asks which version to keep. No save lands until the person picks.
    pub fn ask_which(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(kind) = self.editor.as_ref().and_then(|editor| {
            let editor = editor.read(cx);
            editor.conflict()
        }) else {
            return;
        };
        if self.asks_which || self.page != Page::Editor {
            return;
        }
        self.asks_which = true;
        let choice = |label, act: fn(&mut Self, &mut Window, &mut Context<Self>)| {
            let this = cx.entity();
            Choice {
                label,
                act: Rc::new(move |window, cx| {
                    this.update(cx, |this, cx| {
                        this.asks_which = false;
                        act(this, window, cx);
                    });
                }),
            }
        };
        let choices = match kind {
            Kind::Changed => [
                choice(versions::SAVE_COPY, Self::keep_copy),
                choice(versions::KEEP_OTHER, |this, window, cx| {
                    this.on_open_editor(cx, |editor, cx| editor.show_saved(window, cx));
                }),
            ],
            Kind::Deleted => [
                choice(versions::CLOSE, |this, window, cx| {
                    if let Some(id) = this.shown(cx) {
                        this.forget(&id, window, cx);
                    }
                }),
                choice(versions::RESTORE, |this, window, cx| {
                    this.on_open_editor(cx, |editor, cx| editor.restore(window, cx));
                }),
            ],
        };
        // A question about leaving gives way: the two never stack.
        window.close_all_dialogs(cx);
        conflict::ask(kind, versions::RESUME, choices, window, cx);
    }

    fn on_open_editor(
        &mut self,
        cx: &mut Context<Self>,
        act: impl FnOnce(&mut Editor, &mut Context<Editor>),
    ) {
        if let Some(editor) = self.editor.clone() {
            editor.update(cx, act);
        }
        self.library.update(cx, crate::library::LibraryView::reload);
        self.show_tabs(cx);
    }

    /// The button of the bar while the work on screen is not saved.
    pub fn unsaved_button(&self, cx: &mut Context<Self>) -> Option<impl IntoElement + use<>> {
        let editor = self.editor.as_ref().filter(|_| self.page == Page::Editor)?;
        let unsaved = editor.read(cx).unsaved(cx)?;
        if matches!(unsaved, Unsaved::Waiting | Unsaved::Code) {
            return None;
        }
        let (title, body) = text::status(&unsaved);
        let this = cx.entity();
        Some(
            Popup::new("not-saved")
                .anchor(Anchor::TopRight)
                .open(self.unsaved_open)
                .on_open_change(move |open, _, cx| {
                    this.update(cx, |this, cx| {
                        this.unsaved_open = open;
                        cx.notify();
                    });
                })
                .trigger(ui::small(ui::labeled(
                    "not-saved-button",
                    Look::Danger,
                    "warning",
                    text::NOT_SAVED,
                    cx,
                )))
                .content(move |_, cx| {
                    ui::popover(cx)
                        .w(px(320.0))
                        .p(px(16.0))
                        .gap(px(4.0))
                        .child(ui::label(title.clone()))
                        .child(div().child(ui::muted(body.clone(), 14.0, cx)))
                }),
        )
    }
}
