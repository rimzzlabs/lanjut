//! How the changes of the open letter reach the disk. The rules are those of
//! the résumé (`editor/saving.rs`). The edit lock of the résumé covers it.

use std::time::Instant;

use gpui::{App, Context, Window};
use lanjut_core::session::LetterSession;
use lanjut_core::store::SaveError;

use super::super::saving::unsaved_reason;
use super::super::{CHECK_SHOWS, Editor, EditorEvent, LONGEST_WAIT, PAUSE, SaveState, Unsaved};
use super::{DocumentKind, LetterAct, OpenLetter};
use crate::conflict::Kind;
use crate::{copy, files, problems, rescue};

impl Editor {
    pub(super) fn schedule_letter_save(&mut self, cx: &mut Context<Self>) {
        let Some(open) = &mut self.letters.open else {
            return;
        };
        rescue::remember_letter(&self.store, &open.session);
        let since = *open.waiting_since.get_or_insert_with(Instant::now);
        if matches!(open.state, SaveState::Rest | SaveState::Landed) {
            open.state = SaveState::Waiting;
        }
        if open.timer.is_some() && since.elapsed() > LONGEST_WAIT {
            return;
        }
        open.timer = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(PAUSE).await;
            this.update(cx, |this, cx| {
                this.save_letter(cx);
            })
            .ok();
        }));
    }

    /// Writes what waits of both documents. Gives whether nothing is left to
    /// save.
    pub fn save(&mut self, cx: &mut Context<Self>) -> bool {
        let resume = self.save_resume(cx);
        self.save_letter(cx) && resume
    }

    /// What the tab says about the two documents together. A problem comes
    /// first, then a save under way, then one that just landed.
    pub(in crate::editor) fn shown_state(&self) -> &SaveState {
        const ORDER: [fn(&SaveState) -> bool; 3] = [
            |state| matches!(state, SaveState::Failed(_)),
            |state| matches!(state, SaveState::Waiting),
            |state| matches!(state, SaveState::Landed),
        ];
        let letter = self.letters.open.as_ref().map(|open| &open.state);
        let both = [Some(&self.state), letter];
        let mut found = ORDER
            .iter()
            .filter_map(|is| both.into_iter().flatten().find(|state| is(state)));
        found.next().unwrap_or(&self.state)
    }

    pub fn save_one(&mut self, kind: DocumentKind, cx: &mut Context<Self>) -> bool {
        match kind {
            DocumentKind::Resume => self.save_resume(cx),
            DocumentKind::Letter => self.save_letter(cx),
        }
    }

    /// Writes what waits of the letter.
    pub fn save_letter(&mut self, cx: &mut Context<Self>) -> bool {
        let frozen = self.is_frozen();
        let Some(open) = &mut self.letters.open else {
            return true;
        };
        open.waiting_since = None;
        if frozen {
            open.timer = None;
            return self.unsaved_letter().is_none();
        }
        if !open.session.is_dirty() {
            if matches!(open.state, SaveState::Waiting) {
                open.state = SaveState::Rest;
                open.timer = None;
                cx.notify();
            }
            return true;
        }
        match open.session.save(&self.store) {
            Ok(()) => {
                self.letter_landed(cx);
                true
            }
            Err(error) => {
                self.letter_refused(error, cx);
                false
            }
        }
    }

    fn letter_refused(&mut self, error: SaveError, cx: &mut Context<Self>) {
        let happened = matches!(error, SaveError::Conflict).then(|| self.what_happened_to_letter());
        if let Some(open) = &mut self.letters.open {
            open.timer = None;
            open.state = SaveState::Failed(error);
            if happened.is_some() {
                open.conflict = happened;
                cx.emit(EditorEvent::Conflict);
            }
        }
        cx.notify();
    }

    fn what_happened_to_letter(&self) -> Kind {
        let id = self.letter().map(|letter| &letter.id);
        match id.map(|id| self.store.read_letter(id)) {
            Some(Ok(None)) => Kind::Deleted,
            _ => Kind::Changed,
        }
    }

    /// Shows the check in the tab for a moment.
    fn letter_landed(&mut self, cx: &mut Context<Self>) {
        let Some(open) = &mut self.letters.open else {
            return;
        };
        rescue::forget(&open.session.letter().id);
        open.waiting_since = None;
        open.conflict = None;
        open.state = SaveState::Landed;
        open.timer = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(CHECK_SHOWS).await;
            this.update(cx, |this, cx| {
                if let Some(open) = &mut this.letters.open {
                    open.state = SaveState::Rest;
                    open.timer = None;
                    cx.notify();
                }
            })
            .ok();
        }));
        cx.emit(EditorEvent::Letter(LetterAct::Saved));
        cx.notify();
    }

    /// Why the letter is not saved, or nothing when it is.
    pub fn unsaved_letter(&self) -> Option<Unsaved> {
        let open = self.letters.open.as_ref()?;
        if let Some(kind) = open.conflict {
            return Some(Unsaved::Conflict(kind));
        }
        let dirty = open.session.is_dirty();
        dirty.then(|| unsaved_reason(&open.state))
    }

    /// The first of the two documents that is not saved.
    pub fn unsaved_kind(&self, cx: &App) -> Option<DocumentKind> {
        if self.unsaved_resume(cx).is_some() {
            return Some(DocumentKind::Resume);
        }
        let letter = self.unsaved_letter();
        letter.map(|_| DocumentKind::Letter)
    }

    pub fn unsaved_of(&self, kind: DocumentKind, cx: &App) -> Option<Unsaved> {
        match kind {
            DocumentKind::Resume => self.unsaved_resume(cx),
            DocumentKind::Letter => self.unsaved_letter(),
        }
    }

    /// Why the work on screen is not saved, or nothing when all of it is.
    pub fn unsaved(&self, cx: &App) -> Option<Unsaved> {
        self.unsaved_of(self.unsaved_kind(cx)?, cx)
    }

    /// What another window did to the letter, while the person has not decided.
    pub fn letter_conflict(&self) -> Option<Kind> {
        self.letters.open.as_ref()?.conflict
    }

    /// The first of the two documents that another window got to first.
    pub fn any_conflict(&self) -> Option<(DocumentKind, Kind)> {
        let resume = self.conflict().map(|kind| (DocumentKind::Resume, kind));
        let letter = || Some((DocumentKind::Letter, self.letter_conflict()?));
        resume.or_else(letter)
    }

    /// Another window edits the résumé now, and work of the letter did not land.
    pub(in crate::editor) fn letter_lost_with_work(&mut self, cx: &mut Context<Self>) {
        let happened = self.what_happened_to_letter();
        if let Some(open) = &mut self.letters.open
            && open.session.is_dirty()
            && open.conflict.is_none()
        {
            open.timer = None;
            open.conflict = Some(happened);
            cx.emit(EditorEvent::Conflict);
            cx.notify();
        }
    }

    /// Follows what another window did to the file of the open letter. Work
    /// that is not saved stays, and its save meets the revision check.
    pub fn follow_letter(&mut self, cx: &mut Context<Self>) {
        // What is frozen stays as it was, until "Edit here".
        self.read_letter(!self.is_frozen(), cx);
    }

    /// The same, right before the person edits here: a letter that is still
    /// frozen shows what the other window saved.
    pub fn take_letter(&mut self, cx: &mut Context<Self>) {
        self.read_letter(true, cx);
    }

    fn read_letter(&mut self, takes: bool, cx: &mut Context<Self>) {
        let Some(open) = &mut self.letters.open else {
            return;
        };
        let stored = self.store.read_letter(&open.session.letter().id);
        match stored {
            Ok(None) if open.conflict.is_none() => {
                open.timer = None;
                open.conflict = Some(Kind::Deleted);
                cx.emit(EditorEvent::Conflict);
                cx.notify();
            }
            Ok(Some(Ok(stored)))
                if takes
                    && !open.session.is_dirty()
                    && open.conflict.is_none()
                    && open.session.revision() != Some(stored.revision.unwrap_or(0)) =>
            {
                self.replace_letter(LetterSession::stored(stored), cx);
            }
            _ => {}
        }
    }

    /// Shows another version of the letter on screen.
    fn replace_letter(&mut self, session: LetterSession, cx: &mut Context<Self>) {
        rescue::forget(&session.letter().id);
        self.letters.last = None;
        self.letters.open = Some(OpenLetter {
            session,
            state: SaveState::Rest,
            conflict: None,
            waiting_since: None,
            timer: None,
            since: Instant::now(),
        });
        self.letters.inputs.clear();
        self.letters.days_open = false;
        self.leave_page();
        self.show_page(false, cx);
        cx.notify();
    }

    /// Shows the version of the other window, and drops this one.
    pub fn show_saved_letter(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(id) = self.letter().map(|letter| letter.id.clone()) else {
            return;
        };
        match self.store.read_letter(&id) {
            Ok(Some(Ok(letter))) => self.replace_letter(LetterSession::stored(letter), cx),
            Ok(Some(Err(problem))) => {
                files::failed(copy::save::FAILED, problems::problem(&problem), window, cx);
            }
            Ok(None) => {
                if let Some(open) = &mut self.letters.open {
                    open.conflict = None;
                }
                self.follow_letter(cx);
            }
            Err(error) => files::failed(copy::save::FAILED, error.to_string(), window, cx),
        }
    }

    /// Names the letter and saves it. A name that does not land goes away
    /// again, and gives false.
    pub fn rename_letter(&mut self, title: &str, cx: &mut Context<Self>) -> bool {
        let Some(open) = &mut self.letters.open else {
            return false;
        };
        match open.session.rename(title, &self.store) {
            Ok(()) => {
                self.letter_landed(cx);
                true
            }
            Err(error) => {
                if matches!(error, SaveError::Conflict) {
                    self.letter_refused(error, cx);
                }
                false
            }
        }
    }

    /// Writes the letter back after another window deleted it.
    pub fn restore_letter(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(open) = &mut self.letters.open else {
            return;
        };
        open.conflict = None;
        match open.session.restore(&self.store) {
            Ok(()) => self.letter_landed(cx),
            Err(error) => {
                files::failed(copy::save::FAILED, problems::save_error(&error), window, cx);
                open.state = SaveState::Failed(error);
            }
        }
        cx.notify();
    }

    /// A résumé that came back brings its open letter, if that went along.
    pub(in crate::editor) fn restore_letter_along(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.shows_letter() && self.what_happened_to_letter() == Kind::Deleted {
            self.restore_letter(window, cx);
        }
    }
}
