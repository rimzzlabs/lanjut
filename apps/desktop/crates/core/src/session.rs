//! One open résumé: its undo steps, and what still has to be saved.

use std::time::{Duration, Instant};

use crate::model::{Resume, now_iso};
use crate::store::{SaveError, Store};

const LIMIT: usize = 100;
/// Edits closer together than this share one undo step, so a word typed is one
/// step and not one per letter.
const COALESCE: Duration = Duration::from_millis(600);

#[derive(Clone)]
pub struct Session {
    resume: Resume,
    past: Vec<Resume>,
    future: Vec<Resume>,
    /// How many of the oldest steps are gone, so a mark stays right.
    dropped: usize,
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
            dropped: 0,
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
                self.dropped += 1;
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

    /// Where the undo steps are now, for `take_back`.
    pub fn mark(&self) -> usize {
        self.dropped + self.past.len()
    }

    /// Puts a value back that must not get lost, such as an emptied name, and
    /// forgets the undo steps since a mark. Gives whether the résumé changed.
    pub fn take_back(&mut self, mark: usize, change: impl FnOnce(&mut Resume)) -> bool {
        self.past.truncate(mark.saturating_sub(self.dropped));
        self.future.clear();
        self.last_edit = None;
        let mut next = self.resume.clone();
        change(&mut next);
        let changed = next != self.resume;
        if changed {
            self.replace(next);
        }
        changed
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

    /// Gives the résumé another name and saves it. A name that does not land
    /// leaves the session as it was, with its steps and its state.
    pub fn rename(&mut self, title: &str, store: &Store) -> Result<(), SaveError> {
        let before = self.clone();
        self.end_step();
        self.edit(Instant::now(), |resume| title.clone_into(&mut resume.title));
        self.end_step();
        let saved = self.save(store);
        if saved.is_err() {
            *self = before;
        }
        saved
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
            self.dropped += 1;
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
