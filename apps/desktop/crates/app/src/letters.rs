//! What the window does with the cover letters of the open résumé: it opens,
//! makes, names, copies, and deletes them, and it asks which version to keep.

use gpui::{App, AppContext as _, Context, ParentElement as _, Styled as _, Window, px};
use gpui_component::{
    WindowExt as _,
    button::{Button, ButtonVariant},
    dialog::{DialogEntrance, DialogFooter},
    input::InputState,
    notification::Notification,
    v_flex,
};
use lanjut_core::letter::{Letter, today};
use lanjut_core::store::SaveError;

use crate::conflict::{Choice, Kind};
use crate::copy::{self, conflict as versions, letter as text};
use crate::editor::Tab;
use crate::editor::letter::{DocumentKind, LetterAct, LetterRow};
use crate::leave::Leaving;
use crate::library::{LibraryView, UNDO_SHOWS};
use crate::ui::{self, Look};
use crate::workspace::Workspace;
use crate::{files, limit, problems, theme};

impl Workspace {
    pub fn shows_letter(&self, cx: &App) -> bool {
        let editor = self.editor.as_ref();
        editor.is_some_and(|editor| editor.read(cx).shows_letter())
    }

    /// Gives the document menu the letters of the open résumé.
    pub fn show_letters(&self, cx: &mut Context<Self>) {
        let Some(editor) = self.editor.clone() else {
            return;
        };
        let library = self.library.read(cx).library();
        let letters = library.letters_of(&editor.read(cx).resume().id);
        let rows = letters.into_iter().map(|letter| LetterRow {
            id: letter.id.clone(),
            name: library.letter_name(letter),
            is_own: letter.name().is_some(),
        });
        let (rows, unreadable) = (rows.collect(), library.bad_letters.len());
        editor.update(cx, |editor, cx| editor.set_letters(rows, unreadable, cx));
    }

    pub fn on_letter(&mut self, act: &LetterAct, window: &mut Window, cx: &mut Context<Self>) {
        match act {
            LetterAct::Resume => self.leave_letter(window, cx, |this, _, cx| {
                this.close_letter(cx);
            }),
            LetterAct::Show(id) => {
                let id = id.clone();
                self.leave_letter(window, cx, move |this, window, cx| {
                    this.show_letter(&id, false, window, cx);
                });
            }
            LetterAct::New => self.leave_letter(window, cx, Self::write_letter),
            LetterAct::Duplicate => self.leave_letter(window, cx, Self::copy_for_company),
            LetterAct::Rename(id) => self.ask_letter_name(id, window, cx),
            LetterAct::Delete(id) => self.ask_letter_delete(id, window, cx),
            LetterAct::Saved => {
                self.library.update(cx, LibraryView::reload);
                self.show_tabs(cx);
            }
        }
    }

    /// Runs something that takes the letter off the screen. Its résumé stays
    /// open. The letter is saved first, and if that fails the person decides.
    fn leave_letter(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
        go: impl Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static,
    ) {
        let Some(editor) = self.editor.clone() else {
            return;
        };
        if editor.update(cx, |editor, cx| editor.save_letter(cx)) {
            return go(self, window, cx);
        }
        if editor.read(cx).letter_conflict().is_some() {
            return self.ask_which(window, cx);
        }
        self.ask_to_leave(Leaving::Switch, DocumentKind::Letter, window, cx, go);
    }

    fn close_letter(&self, cx: &mut Context<Self>) {
        if let Some(editor) = &self.editor {
            editor.update(cx, |editor, cx| editor.close_letter(cx));
        }
    }

    /// Shows a letter of the open résumé. A new one starts in its first field.
    pub fn show_letter(
        &mut self,
        id: &str,
        starts: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(editor) = self.editor.clone() else {
            return;
        };
        if editor.read(cx).letter().is_some_and(|open| open.id == id) {
            return;
        }
        let resume = editor.read(cx).resume().id.clone();
        let message = match self.store.read_letter(id) {
            Ok(Some(Ok(letter))) if letter.resume_id == resume => {
                return editor.update(cx, |editor, cx| {
                    if starts {
                        editor.show_tab(Tab::Content, cx);
                    }
                    editor.open_letter(letter, cx);
                    if starts {
                        editor.start_letter(window, cx);
                    }
                });
            }
            Ok(Some(Err(problem))) => problems::problem(&problem),
            Ok(_) => text::NOT_FOUND.into(),
            Err(error) => error.to_string(),
        };
        files::failed(copy::library::LOAD_FAILED, message, window, cx);
        self.library.update(cx, LibraryView::reload);
        self.show_tabs(cx);
    }

    /// Saves a letter that is new, and shows it.
    fn add_letter(&mut self, letter: &Letter, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let saved = self.store.save_letter(letter, None);
        let landed = saved.is_ok();
        if landed {
            self.library.update(cx, LibraryView::reload);
            self.show_letter(&letter.id, true, window, cx);
            self.show_tabs(cx);
        } else {
            window.push_notification(Notification::error(text::SAVE_FAILED), cx);
        }
        landed
    }

    fn may_change(&self, cx: &Context<Self>) -> bool {
        let editor = self.editor.as_ref();
        editor.is_some_and(|editor| !editor.read(cx).is_frozen())
    }

    pub fn write_letter(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(resume) = self.shown(cx).filter(|_| self.may_change(cx)) else {
            return;
        };
        self.add_letter(&Letter::new(&resume, &today(), None), window, cx);
    }

    /// The text comes along, so the person must check it for the old company.
    fn copy_for_company(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let source = self.editor.as_ref().filter(|_| self.may_change(cx));
        let Some(source) = source.and_then(|editor| editor.read(cx).letter().cloned()) else {
            return;
        };
        let copy = source.duplicate_for_company(&today());
        // The template follows the new company by itself.
        let has_text = {
            let blocks = lanjut_core::rich::blocks_of(copy.body.as_ref());
            !lanjut_core::rich::is_empty(&blocks)
        };
        if self.add_letter(&copy, window, cx) && has_text {
            let company = source.recipient.company.trim();
            let note = Notification::info(text::check(company))
                .title(text::COPIED)
                .timeout(Some(UNDO_SHOWS));
            window.push_notification(note, cx);
        }
    }

    /// The letter with this id as the menu shows it: with its edits, when this
    /// window edits it, and else as the disk has it.
    fn letter_of(&self, id: &str, cx: &Context<Self>) -> Option<Letter> {
        let editor = self.editor.as_ref()?.read(cx);
        let open = editor.letter().filter(|open| open.id == id);
        if let Some(open) = open.filter(|_| !editor.is_frozen()) {
            return Some(open.clone());
        }
        self.store.read_letter(id).ok().flatten()?.ok()
    }

    fn name_of_letter(&self, letter: &Letter, cx: &Context<Self>) -> String {
        self.library.read(cx).library().letter_name(letter)
    }

    fn ask_letter_name(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        let Some(letter) = self.letter_of(id, cx).filter(|_| self.may_change(cx)) else {
            return;
        };
        let was = letter.title;
        let input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(text::naming::placeholder())
                .default_value(was.clone())
        });
        limit::set(&input, files::TITLE_MAX, window, cx);
        input.update(cx, |input, cx| input.focus(window, cx));
        let (this, id) = (cx.entity(), id.to_owned());
        let tried = std::rc::Rc::new(std::cell::Cell::new(false));
        window.open_dialog(cx, move |dialog, _, cx| {
            let (state, this, id) = (input.clone(), this.clone(), id.clone());
            let (asked, was) = (tried.clone(), was.clone());
            // Gives whether the name is one that the dialog can close with.
            let rename = std::rc::Rc::new(move |window: &mut Window, cx: &mut gpui::App| {
                let title = state.read(cx).value().trim().to_string();
                let fits = files::title_problem(&title).is_none();
                if fits && title != was {
                    this.update(cx, |this, cx| this.rename_letter(&id, &title, window, cx));
                }
                asked.set(true);
                cx.refresh_windows();
                fits
            });
            let problem = files::title_problem(&input.read(cx).value());
            let confirm = rename.clone();
            ui::dialog(dialog, cx)
                .w(px(448.0))
                .title(copy::rename::TITLE)
                .child(
                    v_flex()
                        .gap(px(20.0))
                        .child(ui::muted(text::naming::hint(), 14.0, cx))
                        .child(ui::labeled_field(
                            text::naming::label(),
                            v_flex()
                                .gap(px(8.0))
                                .child(ui::field(&input, text::naming::label(), cx))
                                .child(ui::muted(copy::rename::LIMITS, 14.0, cx))
                                .children(
                                    problem
                                        .filter(|_| tried.get())
                                        .map(|why| ui::error(why, cx)),
                                ),
                        )),
                )
                .footer(
                    DialogFooter::new()
                        .child(
                            ui::labeled("cancel", Look::Outline, "x", copy::create::CANCEL, cx)
                                .on_click(|_, window, cx| window.close_dialog(cx)),
                        )
                        .child(
                            ui::labeled(
                                "save-name",
                                Look::Primary,
                                "floppy-disk",
                                copy::rename::SAVE,
                                cx,
                            )
                            .on_click(move |_, window, cx| {
                                if rename(window, cx) {
                                    window.close_dialog(cx);
                                }
                            }),
                        ),
                )
                .on_ok(move |_, window, cx| confirm(window, cx))
        });
    }

    /// Gives a letter another name. A name that was not saved goes away again.
    pub fn rename_letter(
        &mut self,
        id: &str,
        title: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let editor = self.editor.clone().filter(|editor| {
            let editor = editor.read(cx);
            !editor.is_frozen() && editor.letter().is_some_and(|open| open.id == id)
        });
        let named = match editor {
            Some(editor) => editor.update(cx, |editor, cx| editor.rename_letter(title, cx)),
            None => self.store.rename_letter(id, title).is_ok(),
        };
        if !named {
            let note = Notification::error(copy::editor::tabs::RENAME_FAILED);
            window.push_notification(note, cx);
        }
        self.library.update(cx, LibraryView::reload);
        self.show_tabs(cx);
    }

    fn ask_letter_delete(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        let Some(letter) = self.letter_of(id, cx).filter(|_| self.may_change(cx)) else {
            return;
        };
        let (this, name) = (cx.entity(), self.name_of_letter(&letter, cx));
        window.open_alert_dialog(cx, move |alert, _, cx| {
            let (this, id, named) = (this.clone(), letter.id.clone(), name.clone());
            alert
                .centered()
                .entrance(DialogEntrance::FadeSlide)
                .bg(theme::card(cx))
                .title(copy::library::delete_title(&name))
                .description(copy::library::delete_body(&name, 0))
                .show_cancel(true)
                .cancel_text(copy::create::CANCEL)
                .ok_text(copy::library::DELETE)
                .ok_variant(ButtonVariant::Danger)
                .on_ok(move |_, window, cx| {
                    this.update(cx, |this, cx| this.delete_letter(&id, &named, window, cx));
                    true
                })
        });
    }

    /// Deletes a letter, and offers it back for ten seconds. After the one on
    /// screen comes the next one, or the résumé.
    pub fn delete_letter(
        &mut self,
        id: &str,
        name: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // The lock can go while the question shows.
        let Some(letter) = self.letter_of(id, cx).filter(|_| self.may_change(cx)) else {
            return;
        };
        let deleted = self.store.delete_letter(id).map(|_| ());
        let library = self.library.clone();
        let next = library.read(cx).library().letter_after(&letter);
        let next = next.map(|next| next.id.clone());
        if !library.update(cx, |library, cx| library.after(deleted, window, cx)) {
            return;
        }
        self.go_on_without_letter(id, next.as_deref(), window, cx);
        let this = cx.entity();
        let note = Notification::info(copy::library::deleted(name))
            .action(move |_, _, cx| {
                let (this, letter) = (this.clone(), letter.clone());
                Button::new("undo-delete")
                    .label(copy::library::UNDO)
                    .on_click(cx.listener(move |note, _, window, cx| {
                        this.update(cx, |this, cx| {
                            let result = this.store.save_letter(&letter, None).map(|_| ());
                            let library = this.library.clone();
                            library.update(cx, |library, cx| library.after(result, window, cx));
                            this.show_tabs(cx);
                        });
                        note.dismiss(window, cx);
                    }))
            })
            .timeout(Some(UNDO_SHOWS));
        window.push_notification(note, cx);
    }

    /// A letter is gone. If it was on screen, another document comes.
    fn go_on_without_letter(
        &mut self,
        id: &str,
        next: Option<&str>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let editor = self.editor.as_ref().map(|editor| editor.read(cx));
        let letter = editor.and_then(|editor| editor.letter());
        if letter.is_some_and(|open| open.id == id) {
            self.close_letter(cx);
            if let Some(next) = next {
                self.show_letter(next, false, window, cx);
            }
        }
        self.show_tabs(cx);
    }

    /// Asks which version of the letter to keep.
    pub(crate) fn letter_choices(&self, kind: Kind, cx: &Context<Self>) -> [Choice; 2] {
        match kind {
            Kind::Changed => [
                Self::choice(versions::SAVE_COPY, Self::keep_letter_copy, cx),
                Self::choice(
                    versions::KEEP_OTHER,
                    |this, window, cx| {
                        this.on_open_editor(cx, |editor, cx| editor.show_saved_letter(window, cx));
                    },
                    cx,
                ),
            ],
            Kind::Deleted => [
                Self::choice(versions::CLOSE, Self::drop_letter, cx),
                Self::choice(
                    versions::RESTORE,
                    |this, window, cx| {
                        this.on_open_editor(cx, |editor, cx| editor.restore_letter(window, cx));
                    },
                    cx,
                ),
            ],
        }
    }

    /// Saves the work on screen as a letter of its own. The original stays with
    /// the version of the other window.
    fn keep_letter_copy(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let editor = self.editor.as_ref().map(|editor| editor.read(cx));
        let Some(open) = editor.and_then(|editor| editor.letter()) else {
            return;
        };
        // A letter with no name gives a copy with no name: the app numbers them.
        let title = open.name().map_or_else(String::new, copy::library::copy_of);
        let letter = open.duplicate(&title);
        match self.store.save_letter(&letter, None) {
            Ok(_) => {
                self.library.update(cx, LibraryView::reload);
                self.close_letter(cx);
                self.show_letter(&letter.id, false, window, cx);
            }
            Err(error) => {
                let why = match error {
                    SaveError::Conflict => text::SAVE_FAILED.into(),
                    error => problems::save_error(&error),
                };
                files::failed(copy::save::FAILED, why, window, cx);
            }
        }
        self.show_tabs(cx);
    }

    /// The résumé on screen becomes a copy. A letter that did not land yet goes
    /// along as a letter of that copy, so its text is not lost.
    pub(crate) fn keep_letter_with(
        &self,
        editor: &gpui::Entity<crate::editor::Editor>,
        copy: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if editor.update(cx, |editor, cx| editor.save_letter(cx)) {
            return;
        }
        let Some(mut letter) = editor
            .read(cx)
            .letter()
            .map(|open| open.duplicate(&open.title))
        else {
            return;
        };
        letter.resume_id = copy.into();
        if self.store.save_letter(&letter, None).is_err() {
            window.push_notification(Notification::error(text::SAVE_FAILED), cx);
        }
    }

    /// Lets go of a letter that another window deleted.
    fn drop_letter(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let editor = self.editor.as_ref().map(|editor| editor.read(cx));
        let Some(open) = editor.and_then(|editor| editor.letter()).cloned() else {
            return;
        };
        // The list still has it, if the library did not look again.
        let library = self.library.read(cx).library();
        let next = library
            .letter_after(&open)
            .or_else(|| library.letters_of(&open.resume_id).into_iter().next());
        let next = next.map(|letter| letter.id.clone());
        self.library.update(cx, LibraryView::reload);
        self.go_on_without_letter(&open.id, next.as_deref(), window, cx);
    }
}
