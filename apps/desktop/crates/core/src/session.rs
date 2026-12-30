//! One open résumé: its undo steps, and what still has to be saved.

use std::time::{Duration, Instant};

use crate::model::{Resume, now_iso};
use crate::store::{SaveError, Store};

const LIMIT: usize = 100;
/// Edits closer together than this share one undo step, so a word typed is one
/// step and not one per letter.
const COALESCE: Duration = Duration::from_millis(600);

pub struct Session {
    resume: Resume,
    past: Vec<Resume>,
    future: Vec<Resume>,
    last_edit: Option<Instant>,
    /// The revision on disk, or nothing before the first save.
    revision: Option<u64>,
    dirty: bool,
}

impl Session {
    /// A résumé that was just read from the store.
    pub fn stored(resume: Resume) -> Self {
        let revision = Some(resume.revision.unwrap_or(0));
        Self {
            resume,
            past: Vec::new(),
            future: Vec::new(),
            last_edit: None,
            revision,
            dirty: false,
        }
    }

    pub fn resume(&self) -> &Resume {
        &self.resume
    }

    /// The count of the writes of the file that this session goes on from.
    pub fn revision(&self) -> Option<u64> {
        self.revision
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

    /// Changes the résumé. An edit that changes nothing leaves no undo step.
    pub fn edit(&mut self, now: Instant, change: impl FnOnce(&mut Resume)) -> bool {
        let mut next = self.resume.clone();
        change(&mut next);
        if next == self.resume {
            return false;
        }
        let joins = self
            .last_edit
            .is_some_and(|last| now.duration_since(last) < COALESCE);
        if !joins || self.past.is_empty() {
            self.past.push(self.resume.clone());
            if self.past.len() > LIMIT {
                self.past.remove(0);
            }
        }
        self.future.clear();
        self.last_edit = Some(now);
        self.replace(next);
        true
    }

    /// Ends the current undo step, so the next edit starts its own.
    pub fn end_step(&mut self) {
        self.last_edit = None;
    }

    fn replace(&mut self, mut next: Resume) {
        next.updated_at = now_iso();
        self.resume = next;
        self.dirty = true;
    }

    pub fn undo(&mut self) -> bool {
        let Some(previous) = self.past.pop() else {
            return false;
        };
        self.future.push(self.resume.clone());
        self.last_edit = None;
        self.replace(previous);
        true
    }

    pub fn redo(&mut self) -> bool {
        let Some(next) = self.future.pop() else {
            return false;
        };
        self.past.push(self.resume.clone());
        self.last_edit = None;
        self.replace(next);
        true
    }

    /// Follows a rename that the library wrote to the file. It is one more
    /// undo step, as a rename in the editor is. Unsaved work and a file that
    /// someone else wrote give false.
    pub fn renamed(&mut self, before: u64, written: Resume) -> bool {
        if self.dirty || self.revision != Some(before) {
            return false;
        }
        self.revision = Some(written.revision.unwrap_or(0));
        self.past.push(std::mem::replace(&mut self.resume, written));
        if self.past.len() > LIMIT {
            self.past.remove(0);
        }
        self.future.clear();
        self.last_edit = None;
        true
    }

    /// Follows a move to another profile. It is no undo step, and the steps
    /// move along, so an undo never brings the old profile back. A file that
    /// changed in another way gives false.
    pub fn moved(&mut self, stored: &Resume) -> bool {
        let mut mine = self.resume.clone();
        mine.profile_id.clone_from(&stored.profile_id);
        mine.revision = stored.revision;
        if mine != *stored {
            return false;
        }
        let steps = self.past.iter_mut().chain(&mut self.future);
        for resume in steps.chain([&mut self.resume]) {
            resume.profile_id.clone_from(&stored.profile_id);
        }
        self.revision = Some(stored.revision.unwrap_or(0));
        true
    }

    /// Writes the résumé back, with its id, after another program deleted it.
    pub fn restore(&mut self, store: &Store) -> Result<(), SaveError> {
        self.revision = None;
        self.dirty = true;
        self.save(store)
    }

    /// Writes the résumé if it changed since the last save.
    pub fn save(&mut self, store: &Store) -> Result<(), SaveError> {
        if !self.dirty {
            return Ok(());
        }
        self.revision = Some(store.save_resume(&self.resume, self.revision)?);
        self.dirty = false;
        Ok(())
    }

    /// Saves the open version as a new résumé, after another program changed
    /// or removed the file. Gives the copy as its own session.
    pub fn save_as_copy(&self, store: &Store, title: &str) -> Result<Self, SaveError> {
        let mut copy = self.resume.duplicate(title);
        copy.revision = Some(store.save_resume(&copy, None)?);
        Ok(Self::stored(copy))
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
