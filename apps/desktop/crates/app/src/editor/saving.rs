//! How the changes of the editor reach the disk, and what happens when they
//! do not.

use std::time::Instant;

use gpui::{App, Context, Window};
use lanjut_core::session::Session;
use lanjut_core::store::{Problem, SaveError};

use super::{CHECK_SHOWS, Editor, EditorEvent, LONGEST_WAIT, PAUSE, SaveState};
use crate::conflict::Kind;
use crate::{copy, files, problems, rescue};

/// Why the last changes are not on disk.
pub enum Unsaved {
    /// The save comes after a pause.
    Waiting,
    Failed(String),
    /// The file is one that must stay as it is.
    Refused {
        newer: bool,
        why: String,
    },
    Conflict(Kind),
    /// The code holds a text with an error.
    Code,
}

impl Unsaved {
    /// Whether another save can land.
    pub const fn can_save(&self) -> bool {
        matches!(self, Self::Waiting | Self::Failed(_))
    }
}

/// Why a document with changes is not on disk.
pub(super) fn unsaved_reason(state: &SaveState) -> Unsaved {
    match state {
        SaveState::Failed(SaveError::Refused(problem)) => Unsaved::Refused {
            newer: matches!(problem, Problem::Newer(_)),
            why: problems::problem(problem),
        },
        SaveState::Failed(error) => Unsaved::Failed(problems::save_error(error)),
        _ => Unsaved::Waiting,
    }
}

impl Editor {
    pub(super) fn schedule_save(&mut self, cx: &mut Context<Self>) {
        rescue::remember(&self.store, &self.session);
        let since = *self.waiting_since.get_or_insert_with(Instant::now);
        if matches!(self.state, SaveState::Rest | SaveState::Landed) {
            self.state = SaveState::Waiting;
        }
        if self.timer.is_some() && since.elapsed() > LONGEST_WAIT {
            return;
        }
        self.timer = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(PAUSE).await;
            this.update(cx, |this, cx| {
                this.save_resume(cx);
            })
            .ok();
        }));
    }

    /// Writes what waits. Gives whether nothing is left to save.
    pub fn save_resume(&mut self, cx: &mut Context<Self>) -> bool {
        self.settle_code(cx);
        self.waiting_since = None;
        if self.is_frozen() {
            // The other window has the file now.
            self.timer = None;
            return self.unsaved_resume(cx).is_none();
        }
        if !self.session.is_dirty() {
            // Something else wrote it, or an undo took the change back.
            if matches!(self.state, SaveState::Waiting) {
                self.state = SaveState::Rest;
                self.timer = None;
                cx.notify();
            }
            return !self.has_code_error(cx);
        }
        match self.session.save(&self.store) {
            Ok(()) => {
                self.landed(cx);
                !self.has_code_error(cx)
            }
            Err(error) => {
                self.refused(error, cx);
                false
            }
        }
    }

    fn refused(&mut self, error: SaveError, cx: &mut Context<Self>) {
        self.timer = None;
        if matches!(error, SaveError::Conflict) {
            self.conflict = Some(self.what_happened());
            cx.emit(EditorEvent::Conflict);
        }
        self.state = SaveState::Failed(error);
        cx.notify();
    }

    /// Shows the check in the tab for a moment.
    fn landed(&mut self, cx: &mut Context<Self>) {
        rescue::forget(&self.resume().id);
        cx.notify();
        self.waiting_since = None;
        self.conflict = None;
        self.state = SaveState::Landed;
        self.timer = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(CHECK_SHOWS).await;
            this.update(cx, |this, cx| {
                this.state = SaveState::Rest;
                this.timer = None;
                cx.notify();
            })
            .ok();
        }));
    }

    fn what_happened(&self) -> Kind {
        match self.store.read_resume(&self.resume().id) {
            Ok(None) => Kind::Deleted,
            _ => Kind::Changed,
        }
    }

    /// What another window did to the file, while the person has not decided.
    pub const fn conflict(&self) -> Option<Kind> {
        self.conflict
    }

    /// Only the code on the screen can hold an error that the person knows of.
    fn has_code_error(&self, cx: &App) -> bool {
        self.is_code_mode(cx) && self.code.has_error()
    }

    /// Another window edits the résumé now, and work of this one did not land.
    pub fn lost_with_work(&mut self, cx: &mut Context<Self>) {
        if self.session.is_dirty() && self.conflict.is_none() {
            self.timer = None;
            self.conflict = Some(self.what_happened());
            cx.emit(EditorEvent::Conflict);
            cx.notify();
        }
        self.letter_lost_with_work(cx);
    }

    /// Why the résumé is not saved, or nothing when it is.
    pub fn unsaved_resume(&self, cx: &App) -> Option<Unsaved> {
        if let Some(kind) = self.conflict {
            return Some(Unsaved::Conflict(kind));
        }
        if !self.session.is_dirty() {
            return self.has_code_error(cx).then_some(Unsaved::Code);
        }
        Some(match unsaved_reason(&self.state) {
            Unsaved::Waiting if self.has_code_error(cx) => Unsaved::Code,
            reason => reason,
        })
    }

    /// The file is gone, and another window took it away.
    pub fn was_deleted(&mut self, cx: &mut Context<Self>) {
        if self.conflict.is_none() {
            self.timer = None;
            self.conflict = Some(Kind::Deleted);
            cx.emit(EditorEvent::Conflict);
            cx.notify();
        }
    }

    /// Shows the version of the other window, and drops this one.
    pub fn show_saved(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        match self.store.read_resume(&self.resume().id) {
            Ok(Some(Ok(resume))) => {
                self.open(Session::stored(resume), cx);
            }
            Ok(Some(Err(problem))) => {
                files::failed(copy::save::FAILED, problems::problem(&problem), window, cx);
            }
            Ok(None) => {
                self.conflict = None;
                self.was_deleted(cx);
            }
            Err(error) => files::failed(copy::save::FAILED, error.to_string(), window, cx),
        }
    }

    /// Names the résumé and saves it. A name that does not land goes away
    /// again, and gives false.
    pub fn rename(&mut self, title: &str, window: &mut Window, cx: &mut Context<Self>) -> bool {
        self.settle_code(cx);
        match self.session.rename(title, &self.store) {
            Ok(()) => {
                let text = self.code.keep_error();
                self.changed(cx);
                self.code.restore(text);
                self.refresh_inputs(window, cx);
                self.landed(cx);
                true
            }
            Err(error) => {
                if matches!(error, SaveError::Conflict) {
                    self.refused(error, cx);
                }
                false
            }
        }
    }

    /// Writes the résumé back after another window deleted it.
    pub fn restore(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.conflict = None;
        self.state = match self.session.restore(&self.store) {
            Ok(()) => {
                self.restore_letter_along(window, cx);
                SaveState::Rest
            }
            Err(error) => {
                files::failed(copy::save::FAILED, problems::save_error(&error), window, cx);
                SaveState::Failed(error)
            }
        };
        cx.notify();
    }
}
