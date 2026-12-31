//! What happens to work that is not saved: the "Not saved" button in the bar,
//! the question before it leaves the screen, and the question which version to
//! keep after another window got to the file first.

use std::cell::Cell;
use std::rc::Rc;

use gpui::{
    Anchor, App, Context, Entity, IntoElement, ParentElement as _, Styled as _, Window, div, px,
};
use gpui_component::WindowExt as _;

use crate::asks;
use crate::bar;
use crate::conflict::{self, Choice, Kind};
use crate::copy::{conflict as versions, leave as text};
use crate::editor::letter::DocumentKind;
use crate::editor::{Editor, Unsaved};
use crate::keys::IS_MAC;
use crate::notice::Notice;
use crate::popup::Popup;
use crate::ui::{self, Look};
use crate::word::Word;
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
fn ask(
    (leaving, kind): (Leaving, DocumentKind),
    editor: &Entity<Editor>,
    go: Go,
    window: &mut Window,
    cx: &mut App,
) {
    let editor = editor.clone();
    let title = match kind {
        DocumentKind::Resume => editor.read(cx).resume().title.clone(),
        DocumentKind::Letter => editor.read(cx).letter_name(),
    };
    // The other document can be unsaved too. It asks next.
    let go: Go = {
        let editor = editor.clone();
        Rc::new(move |window, cx| {
            if kind == DocumentKind::Resume && editor.read(cx).unsaved_letter().is_some() {
                ask(
                    (leaving, DocumentKind::Letter),
                    &editor,
                    go.clone(),
                    window,
                    cx,
                );
            } else {
                go(window, cx);
            }
        })
    };
    let failed = Rc::new(Cell::new(false));
    window.open_dialog(cx, move |dialog, window, cx| {
        let unsaved = editor.read(cx).unsaved_of(kind, cx);
        let words = text::words(leaving);
        let reason = unsaved.as_ref().map_or_else(
            || text::SAVED.into(),
            |unsaved| format!("{} {}", text::reason(unsaved, kind.item()), text::DROP),
        );
        let mut ask = asks::question(dialog, text::title(leaving, &title)).hint(reason);
        if failed.get() && unsaved.is_some() {
            ask = ask.child(Notice::error("save-failed", text::save_failed(kind.item())));
        }
        ask = ask.button(
            bar::plain("stay", Look::Outline, words.stay, cx)
                .on_click(|_, window, cx| window.close_dialog(cx)),
        );
        if unsaved.is_some() {
            let go = go.clone();
            ask = ask.button(bar::plain("drop", Look::Danger, words.drop, cx).on_click(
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
            ask = ask.button(bar::plain("save", Look::Primary, label, cx).on_click(
                move |_, window, cx| {
                    if editor.update(cx, |editor, cx| editor.save_one(kind, cx)) {
                        window.close_dialog(cx);
                        go(window, cx);
                    } else {
                        failed.set(true);
                        window.refresh();
                    }
                },
            ));
        }
        ask.show(window, cx)
    });
}

impl Workspace {
    /// Closes the window, and Lanjut with it, once nothing can be lost.
    pub fn ask_to_close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.save_tabs();
        if self.place_timer.take().is_some() {
            self.save_place(window);
        }
        // What waits in a sheet is saved as the sheet closes.
        self.close_sheet(window, cx);
        self.leave_editor(Leaving::Window, window, cx, |_, window, _| {
            window.remove_window();
        });
    }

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
        // The conflict dialog already asks about the work on screen.
        let conflict = editor.read(cx).any_conflict();
        if self.page == Page::Editor && conflict.is_some() {
            return self.ask_which(window, cx);
        }
        // The menu of macOS works over an open question, which asks once only.
        if IS_MAC && leaving != Leaving::Switch && window.has_active_dialog(cx) {
            return;
        }
        let kind = editor.read(cx).unsaved_kind(cx);
        let kind = kind.unwrap_or(DocumentKind::Resume);
        self.ask_to_leave(leaving, kind, window, cx, go);
    }

    /// Asks before unsaved work of a document goes away.
    pub(crate) fn ask_to_leave(
        &self,
        leaving: Leaving,
        kind: DocumentKind,
        window: &mut Window,
        cx: &mut Context<Self>,
        go: impl Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static,
    ) {
        let Some(editor) = self.editor.clone() else {
            return;
        };
        let this = cx.entity();
        let go = move |window: &mut Window, cx: &mut App| {
            this.update(cx, |this, cx| go(this, window, cx));
        };
        ask((leaving, kind), &editor, Rc::new(go), window, cx);
    }

    /// Asks which version to keep. No save lands until the person picks.
    pub fn ask_which(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // A letter cannot be saved without its résumé, so that one asks first.
        let found = self.editor.as_ref();
        let Some((document, kind)) = found.and_then(|editor| editor.read(cx).any_conflict()) else {
            return;
        };
        if self.asks_which || self.page != Page::Editor {
            return;
        }
        self.asks_which = true;
        let choice = |label, act| Self::choice(label, act, cx);
        let choices = match (document, kind) {
            (DocumentKind::Letter, _) => self.letter_choices(kind, cx),
            (_, Kind::Changed) => [
                choice(versions::SAVE_COPY, Self::keep_copy),
                choice(versions::KEEP_OTHER, |this, window, cx| {
                    this.on_open_editor(cx, |editor, cx| editor.show_saved(window, cx));
                }),
            ],
            (_, Kind::Deleted) => [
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
        conflict::ask(kind, document.item(), choices, window, cx);
    }

    /// A button of that question. The other document can have one too, and it
    /// asks next.
    pub(crate) fn choice(
        label: Word,
        act: fn(&mut Self, &mut Window, &mut Context<Self>),
        cx: &Context<Self>,
    ) -> Choice {
        let this = cx.entity();
        Choice {
            label,
            act: Rc::new(move |window, cx| {
                this.update(cx, |this, cx| {
                    this.asks_which = false;
                    act(this, window, cx);
                    this.ask_which(window, cx);
                });
            }),
        }
    }

    pub(crate) fn on_open_editor(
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
        // On every page: a document stays open behind the others.
        let editor = self.editor.as_ref()?;
        let kind = editor.read(cx).unsaved_kind(cx)?;
        let unsaved = editor.read(cx).unsaved_of(kind, cx)?;
        if matches!(unsaved, Unsaved::Waiting | Unsaved::Code) {
            return None;
        }
        let (title, body) = text::status(&unsaved, kind.item());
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
                .trigger(ui::small(bar::labeled(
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
