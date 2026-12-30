//! One open document, a résumé or a cover letter: its undo steps, and what still
//! has to be saved.

use std::sync::Arc;
use std::time::{Duration, Instant};

use crate::letter::Letter;
use crate::model::{Resume, now_iso};
use crate::store::{SaveError, Store};

const LIMIT: usize = 100;
/// Edits closer together than this share one undo step, so a word typed is one
/// step and not one per letter.
const COALESCE: Duration = Duration::from_millis(600);

/// What a session can hold.
pub trait Document: Clone + PartialEq {
    fn stored_revision(&self) -> Option<u64>;
    fn set_updated(&mut self, now: String);
    fn set_title(&mut self, title: &str);
    /// Writes the document and gives its new revision, as `save_resume` does.
    fn write(&self, store: &Store, expected: Option<u64>) -> Result<u64, SaveError>;
}

impl Document for Resume {
    fn stored_revision(&self) -> Option<u64> {
        self.revision
    }

    fn set_updated(&mut self, now: String) {
        self.updated_at = now;
    }

    fn set_title(&mut self, title: &str) {
        title.clone_into(&mut self.title);
    }

    fn write(&self, store: &Store, expected: Option<u64>) -> Result<u64, SaveError> {
        store.save_resume(self, expected)
    }
}

impl Document for Letter {
    fn stored_revision(&self) -> Option<u64> {
        self.revision
    }

    fn set_updated(&mut self, now: String) {
        self.updated_at = now;
    }

    fn set_title(&mut self, title: &str) {
        title.trim().clone_into(&mut self.title);
    }

    fn write(&self, store: &Store, expected: Option<u64>) -> Result<u64, SaveError> {
        store.save_letter(self, expected)
    }
}

/// An earlier or a later document, and when its edit was made. A step from a
/// list has no time: it comes before every other one.
#[derive(Clone)]
struct Step<T> {
    document: Arc<T>,
    made: Option<Instant>,
}

#[derive(Clone)]
pub struct Session<T = Resume> {
    /// Shared with the undo steps, and with what reads it on another thread. A
    /// copy of a long résumé takes longer than all the rest of an edit.
    open: Arc<T>,
    past: Vec<Step<T>>,
    future: Vec<Step<T>>,
    /// How many of the oldest steps are gone, so a mark stays right.
    dropped: usize,
    last_edit: Option<Instant>,
    /// The revision on disk, or nothing before the first save.
    revision: Option<u64>,
    dirty: bool,
}

/// The open cover letter. The edit lock of its résumé covers it.
pub type LetterSession = Session<Letter>;

impl<T: Document> Session<T> {
    /// A document that was just read from the store.
    pub fn stored(open: T) -> Self {
        let revision = Some(open.stored_revision().unwrap_or(0));
        Self {
            open: Arc::new(open),
            past: Vec::new(),
            future: Vec::new(),
            dropped: 0,
            last_edit: None,
            revision,
            dirty: false,
        }
    }

    /// The count of the writes of the file that this session goes on from.
    pub fn revision(&self) -> Option<u64> {
        self.revision
    }

    /// The open document for what reads it later or on another thread.
    pub fn shared(&self) -> Arc<T> {
        self.open.clone()
    }

    pub fn is_dirty(&self) -> bool {
        self.dirty
    }

    pub fn can_undo(&self) -> bool {
        !self.past.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.future.is_empty()
    }

    fn remember(&mut self, document: Arc<T>, made: Option<Instant>) {
        self.past.push(Step { document, made });
        if self.past.len() > LIMIT {
            self.past.remove(0);
            self.dropped += 1;
        }
    }

    /// Changes the document. An edit that changes nothing leaves no undo step.
    pub fn edit(&mut self, now: Instant, change: impl FnOnce(&mut T)) -> bool {
        let mut next = T::clone(&self.open);
        change(&mut next);
        if next == *self.open {
            return false;
        }
        let joins = self
            .last_edit
            .is_some_and(|last| now.duration_since(last) < COALESCE);
        if !joins || self.past.is_empty() {
            self.remember(self.open.clone(), Some(now));
        }
        self.future.clear();
        self.last_edit = Some(now);
        self.replace(Arc::new(next));
        true
    }

    /// Ends the current undo step, so the next edit starts its own.
    pub fn end_step(&mut self) {
        self.last_edit = None;
    }

    /// Where the undo steps are now, for `take_back`.
    pub fn mark(&self) -> usize {
        self.dropped + self.past.len()
    }

    /// Puts a value back that must not get lost, such as an emptied name, and
    /// forgets the undo steps since a mark. Gives whether the document changed.
    pub fn take_back(&mut self, mark: usize, change: impl FnOnce(&mut T)) -> bool {
        self.past.truncate(mark.saturating_sub(self.dropped));
        self.future.clear();
        self.last_edit = None;
        let mut next = T::clone(&self.open);
        change(&mut next);
        let changed = next != *self.open;
        if changed {
            self.replace(Arc::new(next));
        }
        changed
    }

    fn replace(&mut self, mut next: Arc<T>) {
        Arc::make_mut(&mut next).set_updated(now_iso());
        self.open = next;
        self.dirty = true;
    }

    pub fn undo(&mut self) -> bool {
        let Some(Step { document, made }) = self.past.pop() else {
            return false;
        };
        let current = self.open.clone();
        self.future.push(Step {
            document: current,
            made,
        });
        self.last_edit = None;
        self.replace(document);
        true
    }

    pub fn redo(&mut self) -> bool {
        let Some(Step { document, made }) = self.future.pop() else {
            return false;
        };
        let current = self.open.clone();
        self.past.push(Step {
            document: current,
            made,
        });
        self.last_edit = None;
        self.replace(document);
        true
    }

    /// Gives the document another name and saves it. A name that does not land
    /// leaves the session as it was, with its steps and its state.
    pub fn rename(&mut self, title: &str, store: &Store) -> Result<(), SaveError> {
        let before = self.clone();
        self.end_step();
        self.edit(Instant::now(), |open| open.set_title(title));
        self.end_step();
        let saved = self.save(store);
        if saved.is_err() {
            *self = before;
        }
        saved
    }

    /// Writes the document back, with its id, after another program deleted it.
    /// A letter needs its résumé, so that one goes first.
    pub fn restore(&mut self, store: &Store) -> Result<(), SaveError> {
        self.revision = None;
        self.dirty = true;
        self.save(store)
    }

    /// Writes the document if it changed since the last save.
    pub fn save(&mut self, store: &Store) -> Result<(), SaveError> {
        if !self.dirty {
            return Ok(());
        }
        self.revision = Some(self.open.write(store, self.revision)?);
        self.dirty = false;
        Ok(())
    }
}

impl Session<Letter> {
    pub fn letter(&self) -> &Letter {
        &self.open
    }
}

impl Session<Resume> {
    pub fn resume(&self) -> &Resume {
        &self.open
    }

    /// Follows a rename that the library wrote to the file. It is one more
    /// undo step, as a rename in the editor is. Unsaved work and a file that
    /// someone else wrote give false.
    pub fn renamed(&mut self, before: u64, written: Resume) -> bool {
        if self.dirty || self.revision != Some(before) {
            return false;
        }
        self.revision = Some(written.revision.unwrap_or(0));
        let old = std::mem::replace(&mut self.open, Arc::new(written));
        self.remember(old, None);
        self.future.clear();
        self.last_edit = None;
        true
    }

    /// Follows a move to another profile. It is no undo step, and the steps
    /// move along, so an undo never brings the old profile back. A file that
    /// changed in another way gives false.
    pub fn moved(&mut self, stored: &Resume) -> bool {
        let mut mine = Resume::clone(&self.open);
        mine.profile_id.clone_from(&stored.profile_id);
        mine.revision = stored.revision;
        if mine != *stored {
            return false;
        }
        let steps = self.past.iter_mut().chain(&mut self.future);
        let steps = steps.map(|step| &mut step.document);
        for resume in steps.chain([&mut self.open]) {
            Arc::make_mut(resume)
                .profile_id
                .clone_from(&stored.profile_id);
        }
        self.revision = Some(stored.revision.unwrap_or(0));
        true
    }

    /// Saves the open version as a new résumé, after another program changed
    /// or removed the file. Gives the copy as its own session.
    pub fn save_as_copy(&self, store: &Store, title: &str) -> Result<Self, SaveError> {
        let mut copy = self.open.duplicate(title);
        copy.revision = Some(store.save_resume(&copy, None)?);
        Ok(Self::stored(copy))
    }
}

/// One step back, or one step forward again.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StepKind {
    Undo,
    Redo,
}

/// The document that the next step belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StepOwner {
    Letter,
    Resume,
}

/// Which document the next step belongs to while a letter shows, because the
/// look on its screen is the one of the résumé. Undo takes the last edit back
/// first, and redo starts with the first one that was undone. A step of the
/// résumé from before the letter came on the screen does not count.
pub fn step_owner(
    kind: StepKind,
    letter: &LetterSession,
    resume: &Session,
    shown_since: Instant,
) -> Option<StepOwner> {
    fn last<T>(kind: StepKind, session: &Session<T>) -> Option<Option<Instant>> {
        let steps = match kind {
            StepKind::Undo => &session.past,
            StepKind::Redo => &session.future,
        };
        steps.last().map(|step| step.made)
    }
    let look = last(kind, resume).filter(|made| *made >= Some(shown_since));
    match (last(kind, letter), look) {
        (None, None) => None,
        (Some(_), None) => Some(StepOwner::Letter),
        (None, Some(_)) => Some(StepOwner::Resume),
        (Some(own), Some(look)) => {
            let own_first = match kind {
                StepKind::Undo => own >= look,
                StepKind::Redo => own <= look,
            };
            Some(if own_first {
                StepOwner::Letter
            } else {
                StepOwner::Resume
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::sample;

    fn typed(session: &mut Session, value: &str) {
        session.end_step();
        session.edit(Instant::now(), |resume| {
            resume.header.fields.set_plain("firstName", value);
        });
    }

    fn saved() -> Session {
        let mut resume = sample("en", "Old");
        resume.revision = Some(4);
        let mut session = Session::stored(resume);
        typed(&mut session, "Ada");
        session.dirty = false;
        session.revision = Some(5);
        session
    }

    #[test]
    fn one_undo_brings_the_stored_order_of_an_unsorted_import_back() {
        let mut resume = sample("en", "Import");
        let mut jobs = resume.sections.iter_mut();
        let jobs = jobs
            .find(|section| section.type_id == "experience")
            .unwrap();
        jobs.entries.reverse();
        let (section, first) = (jobs.id.clone(), jobs.entries[0].id.clone());
        let stored = resume.sections.clone();
        let mut session = Session::stored(resume);
        session.edit(Instant::now(), |resume| {
            crate::edit::set_plain(resume, (&section, &first), "title", "Lead");
        });
        assert_ne!(session.resume().sections, stored);
        assert!(session.undo());
        assert_eq!(session.resume().sections, stored);
        assert!(!session.can_undo());
    }

    #[test]
    fn a_rename_from_the_library_keeps_the_undo_steps_and_is_one_itself() {
        let mut session = saved();
        let mut written = session.resume().clone();
        written.title = "New".into();
        written.revision = Some(6);
        assert!(!session.renamed(4, written.clone()));
        assert!(session.renamed(5, written));
        assert_eq!(session.revision(), Some(6));
        assert!(session.undo());
        assert_eq!(session.resume().title, "Old");
        assert_eq!(session.resume().header.fields.plain("firstName"), "Ada");
        assert!(session.undo());
        assert_ne!(session.resume().header.fields.plain("firstName"), "Ada");
    }

    /// Another program holds the file open, so Windows refuses the write.
    #[cfg(windows)]
    #[test]
    fn a_name_that_the_disk_refuses_leaves_no_trace() {
        use std::os::windows::fs::OpenOptionsExt as _;
        const SHARE_READ: u32 = 1;

        let folder = std::env::temp_dir().join(format!("lanjut-{}", crate::model::new_id()));
        let store = Store::open(&folder).unwrap();
        let resume = sample("en", "Old");
        store.save_resume(&resume, None).unwrap();
        let mut session = Session::stored(store.read_resume(&resume.id).unwrap().unwrap().unwrap());
        typed(&mut session, "Ada");
        session.save(&store).unwrap();
        assert!(session.undo() && session.save(&store).is_ok());

        let path = store.resume_path(&resume.id);
        let held = std::fs::OpenOptions::new()
            .read(true)
            .share_mode(SHARE_READ)
            .open(&path)
            .unwrap();
        assert!(matches!(
            session.rename("New", &store),
            Err(SaveError::Io(_))
        ));
        assert_eq!(session.resume().title, "Old");
        assert!(!session.is_dirty() && !session.can_undo());
        // The step ahead is still the typed one, not the refused name.
        drop(held);
        assert!(session.redo());
        assert_eq!(session.resume().title, "Old");
        assert_eq!(session.resume().header.fields.plain("firstName"), "Ada");
        session.rename("New", &store).unwrap();
        assert!(session.undo());
        assert_eq!(session.resume().title, "Old");
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_value_that_goes_back_takes_its_undo_steps_along() {
        let mut session = saved();
        let mark = session.mark();
        for value in ["Ad", "A"] {
            typed(&mut session, value);
        }
        let name = |resume: &mut Resume| resume.header.fields.set_plain("firstName", "Ada");
        assert!(session.take_back(mark, name) && !session.can_redo());
        assert_eq!(session.resume().header.fields.plain("firstName"), "Ada");
        assert!(session.undo());
        assert_ne!(session.resume().header.fields.plain("firstName"), "Ada");
        // The mark still holds after the oldest steps went.
        for count in 0..LIMIT + 5 {
            typed(&mut session, &count.to_string());
        }
        let mark = session.mark();
        typed(&mut session, "x");
        assert!(session.take_back(mark, |resume| {
            resume.header.fields.set_plain("firstName", "y");
        }));
        assert_eq!(session.past.len(), LIMIT - 1);
    }

    #[test]
    fn a_move_to_another_profile_takes_the_undo_steps_along() {
        let mut session = saved();
        let mut stored = session.resume().clone();
        stored.profile_id = Some("next".into());
        stored.revision = Some(6);
        assert!(session.moved(&stored));
        assert!(session.undo());
        assert_eq!(session.resume().profile_id.as_deref(), Some("next"));
        // Another person's words are no move.
        stored.title = "Other".into();
        assert!(!session.moved(&stored));
    }
}
