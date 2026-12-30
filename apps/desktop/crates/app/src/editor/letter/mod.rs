//! The cover letters of the open résumé. One of them can show in the place of
//! the résumé, with the same strip, bar, and panel. It is a document of its
//! own, with its own undo steps and its own save. Its header and its look are
//! those of the résumé, which stays open beside it.

pub mod calendar;
mod control;
pub mod document;
mod form;
mod length;
pub mod page;
mod saving;
pub mod text;

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Instant;

use gpui::{Context, Entity, Subscription, Task, Window};
use lanjut_core::letter::Letter;
use lanjut_core::letter_words::{LetterField, ResolvedLetter};
use lanjut_core::session::{LetterSession, StepKind, StepOwner, step_owner};

use self::calendar::DayCalendar;
use self::document::LetterDownload;
use super::{Editor, Input, SaveState};
use crate::conflict::Kind;
use crate::rescue;

/// One of the two documents that the editor can show.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DocumentKind {
    Resume,
    Letter,
}

impl DocumentKind {
    /// The name of the item in the messages.
    pub const fn item(self) -> &'static str {
        match self {
            Self::Resume => "resume",
            Self::Letter => "letter",
        }
    }
}

/// What the document menu asks of the window.
#[derive(Clone, Debug)]
pub enum LetterAct {
    /// Goes back to the résumé.
    Resume,
    Show(String),
    New,
    /// Copies the letter on screen for another company.
    Duplicate,
    Rename(String),
    Delete(String),
    /// A write of the letter just landed, so the lists follow.
    Saved,
}

/// A letter in the document menu.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LetterRow {
    pub id: String,
    pub name: String,
    /// Whether that is a name of its own, and not a number that the app gives.
    pub is_own: bool,
}

/// The letter on screen.
pub struct OpenLetter {
    pub(crate) session: LetterSession,
    pub(crate) state: SaveState,
    conflict: Option<Kind>,
    waiting_since: Option<Instant>,
    timer: Option<Task<()>>,
    /// An edit of the résumé from before this is not undone from the letter.
    since: Instant,
}

#[derive(Default)]
pub struct Letters {
    pub(crate) rows: Vec<LetterRow>,
    /// How many letters are on this device and do not open.
    pub(crate) unreadable: usize,
    pub(crate) open: Option<OpenLetter>,
    /// The letter that showed last, with its undo steps.
    last: Option<LetterSession>,
    /// The inputs of the form of the letter on screen.
    pub(crate) inputs: HashMap<LetterField, (Input, Subscription)>,
    /// The calendar that opened last, of the form or of the page.
    days: Option<(Entity<DayCalendar>, Subscription)>,
    pub(crate) days_open: bool,
    download: LetterDownload,
}

impl Editor {
    /// The letter on screen, or nothing while the résumé shows.
    pub fn letter(&self) -> Option<&Letter> {
        let open = self.letters.open.as_ref()?;
        Some(open.session.letter())
    }

    pub const fn shows_letter(&self) -> bool {
        self.letters.open.is_some()
    }

    /// What names the page on screen, so that another one comes in with a
    /// motion.
    pub(super) fn document_key(&self) -> (String, String) {
        let letter = self.letter().map_or("", |letter| &letter.id);
        (self.resume().id.clone(), letter.into())
    }

    /// Shows a letter of the open résumé, as it was just read from the disk.
    pub fn open_letter(&mut self, letter: Letter, cx: &mut Context<Self>) {
        self.put_letter_away();
        let known = self.letters.last.take().filter(|last| {
            last.letter().id == letter.id && last.revision() == Some(letter.revision.unwrap_or(0))
        });
        self.letters.open = Some(OpenLetter {
            session: known.unwrap_or_else(|| LetterSession::stored(letter)),
            state: SaveState::Rest,
            conflict: None,
            waiting_since: None,
            timer: None,
            since: Instant::now(),
        });
        self.turn_document(cx);
    }

    /// Shows the résumé again. What the letter did not save goes away.
    pub fn close_letter(&mut self, cx: &mut Context<Self>) {
        if self.shows_letter() {
            self.put_letter_away();
            self.turn_document(cx);
        }
    }

    /// Takes the letter off the screen. Its undo steps stay for the way back.
    pub(super) fn put_letter_away(&mut self) {
        self.letters.inputs.clear();
        self.letters.days = None;
        self.letters.days_open = false;
        self.letters.download = LetterDownload::default();
        if let Some(open) = self.letters.open.take() {
            rescue::forget(&open.session.letter().id);
            if !open.session.is_dirty() {
                self.letters.last = Some(open.session);
            }
        }
    }

    /// Another document shows, so nothing of the one before is in use.
    fn turn_document(&mut self, cx: &mut Context<Self>) {
        self.session.end_step();
        self.date_open = None;
        self.let_go();
        self.readiness_open = false;
        self.document = None;
        self.leave_page();
        self.panel_scroll.set_offset(gpui::Point::default());
        self.show_page(true, cx);
        cx.notify();
    }

    /// Changes the letter as it prints. Only what differs from the words of
    /// Lanjut becomes the person's own. Gives whether something changed.
    pub(crate) fn edit_letter(
        &mut self,
        cx: &mut Context<Self>,
        change: impl FnOnce(&mut ResolvedLetter),
    ) -> bool {
        if self.is_frozen() {
            return false;
        }
        let resume = self.session.resume();
        let Some(open) = &mut self.letters.open else {
            return false;
        };
        let mut next = ResolvedLetter::of(open.session.letter(), resume);
        change(&mut next);
        let next = next.content();
        let changed = open.session.edit(Instant::now(), |letter| *letter = next);
        if changed {
            self.letter_changed(cx);
        }
        changed
    }

    fn letter_changed(&mut self, cx: &mut Context<Self>) {
        self.show_page(false, cx);
        self.schedule_letter_save(cx);
        cx.notify();
    }

    fn step_of(&self, kind: StepKind) -> Option<StepOwner> {
        let open = self.letters.open.as_ref()?;
        step_owner(kind, &open.session, &self.session, open.since)
    }

    /// Whether the button for an undo or a redo has something to do.
    pub(super) fn can_step(&self, kind: StepKind) -> bool {
        match (self.shows_letter(), kind) {
            (true, _) => self.step_of(kind).is_some(),
            (false, StepKind::Undo) => self.session.can_undo(),
            (false, StepKind::Redo) => self.session.can_redo(),
        }
    }

    /// An undo or a redo while a letter shows. The person can change the look
    /// of the résumé there, so the steps of both count.
    pub(super) fn step_letter(
        &mut self,
        kind: StepKind,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.is_frozen() {
            return;
        }
        match (self.step_of(kind), &mut self.letters.open) {
            (Some(StepOwner::Letter), Some(open)) => {
                let done = match kind {
                    StepKind::Undo => open.session.undo(),
                    StepKind::Redo => open.session.redo(),
                };
                if done {
                    self.letter_changed(cx);
                    self.refresh_inputs(window, cx);
                }
            }
            (Some(StepOwner::Resume), _) => {
                let done = match kind {
                    StepKind::Undo => self.session.undo(),
                    StepKind::Redo => self.session.redo(),
                };
                if done {
                    self.changed(cx);
                    self.refresh_inputs(window, cx);
                }
            }
            _ => {}
        }
    }

    /// The letter for the pages, which another thread lays out.
    pub(super) fn letter_to_draw(&self) -> Option<Arc<Letter>> {
        let open = self.letters.open.as_ref()?;
        Some(open.session.shared())
    }
}
