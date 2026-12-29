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
