//! Cover letters on disk, one file for each, as in
//! `packages/resume/src/db/letters.ts`.

use std::fs;
use std::path::PathBuf;

use serde_json::Value;

use super::{
    Library, Problem, SaveError, Store, file_name, io, is_newer, json_bytes, read_existing,
    write_atomic,
};
use crate::letter::{Letter, parse_letter};
use crate::model::Resume;
use crate::session::LetterSession;
use crate::words::fill;

/// The letters that went with their résumé, for an undo. They are kept as they
/// were stored, so one that a newer Lanjut wrote comes back whole too.
#[derive(Clone, Debug, Default)]
pub struct RemovedLetters(Vec<Value>);

impl RemovedLetters {
    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Takes the open letter with its last edits, if it is one of them, because
    /// an edit can fail to save before the delete.
    pub fn with_unsaved(mut self, open: &Letter) -> Self {
        let stored = self.0.iter_mut().find(|letter| letter["id"] == *open.id);
        if let (Some(stored), Ok(open)) = (stored, serde_json::to_value(open)) {
            *stored = open;
        }
        self
    }
}

impl Library {
    /// The letters of one résumé, newest first. A letter whose résumé is gone
    /// belongs to none, so nothing shows it, and it stays on disk.
    pub fn letters_of(&self, resume_id: &str) -> Vec<&Letter> {
        let letters = self.letters.iter();
        letters
            .filter(|letter| letter.resume_id == resume_id)
            .collect()
    }

    /// What the app calls a letter, in the language of the app: its own name,
    /// else its company, else "Cover letter", with a number when its résumé has
    /// more of those. The oldest is number one, so a number stays. It is for the
    /// screen only: never store it and never print it.
    pub fn letter_name(&self, letter: &Letter) -> String {
        if let Some(name) = letter.name() {
            return name.into();
        }
        let mut nameless = self.letters_of(&letter.resume_id);
        nameless.retain(|item| item.name().is_none());
        nameless.sort_by_key(|item| (&item.created_at, &item.id));
        let at = nameless.iter().position(|item| item.id == letter.id);
        match at.filter(|_| nameless.len() > 1) {
            Some(at) => fill("letter.numbered", &[("number", &(at + 1))]),
            None => fill("letter.title", &[]),
        }
    }

    /// The letter that takes over when this one goes: the one after it in the
    /// list of its résumé, else the one before.
    pub fn letter_after(&self, letter: &Letter) -> Option<&Letter> {
        let letters = self.letters_of(&letter.resume_id);
        let at = letters.iter().position(|item| item.id == letter.id)?;
        let next = letters.get(at + 1);
        next.or_else(|| letters.get(at.checked_sub(1)?)).copied()
    }
}

impl Store {
    pub(super) fn letter_path(&self, id: &str) -> PathBuf {
        self.root.join("letters").join(file_name(id))
    }

    pub fn read_letter(&self, id: &str) -> io::Result<Option<Result<Letter, Problem>>> {
        read_existing(&self.letter_path(id), parse_letter)
    }

    /// Writes a letter and gives its new revision. `expected` is the revision
    /// that was read or written last, or nothing for a new letter. A letter
    /// never outlives its résumé: with that gone, the write is a conflict, as
    /// for a letter that another window deleted.
    pub fn save_letter(&self, letter: &Letter, expected: Option<u64>) -> Result<u64, SaveError> {
        let _lock = self.lock()?;
        let stored = match self.read_letter(&letter.id)? {
            Some(Err(problem)) => return Err(SaveError::Refused(problem)),
            Some(Ok(stored)) => Some(stored.revision.unwrap_or(0)),
            None => None,
        };
        if stored != expected || !self.resume_path(&letter.resume_id).try_exists()? {
            return Err(SaveError::Conflict);
        }
        let revision = stored.unwrap_or(0) + 1;
        let mut next = letter.clone();
        next.revision = Some(revision);
        write_atomic(&self.letter_path(&letter.id), &json_bytes(&next)?)?;
        Ok(revision)
    }

    /// Deletes a letter, and gives it back as it was stored, for an undo with
    /// `save_letter`. A file that cannot be read is never deleted.
    pub fn delete_letter(&self, id: &str) -> Result<Option<Letter>, SaveError> {
        let _lock = self.lock()?;
        match self.read_letter(id)? {
            Some(Err(problem)) => Err(SaveError::Refused(problem)),
            Some(Ok(letter)) => {
                fs::remove_file(self.letter_path(id))?;
                Ok(Some(letter))
            }
            None => Ok(None),
        }
    }

    /// Gives a letter that is not open another name.
    pub fn rename_letter(&self, id: &str, title: &str) -> Result<Letter, SaveError> {
        let Some(read) = self.read_letter(id)? else {
            return Err(SaveError::Conflict);
        };
        let mut session = LetterSession::stored(read.map_err(SaveError::Refused)?);
        session.rename(title, self)?;
        let mut letter = session.letter().clone();
        letter.revision = session.revision();
        Ok(letter)
    }

    /// Deletes the letters of a résumé that was just deleted. The caller holds
    /// the store lock. A letter that the disk does not let go stays there with
    /// no résumé, where nothing shows it, and it is in the result all the same.
    pub(super) fn delete_letters_of(&self, resume_id: &str) -> RemovedLetters {
        let files = fs::read_dir(self.root.join("letters"));
        let mut removed = Vec::new();
        for file in files.into_iter().flatten().flatten() {
            let path = file.path();
            let letter = fs::read(&path)
                .ok()
                .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok());
            let Some(letter) = letter.filter(|letter| letter["resumeId"] == *resume_id) else {
                continue;
            };
            let is_named = letter["id"]
                .as_str()
                .is_some_and(|id| path == self.letter_path(id));
            if is_named {
                let _ = fs::remove_file(path);
                removed.push(letter);
            }
        }
        RemovedLetters(removed)
    }

    /// Puts a deleted résumé back with its letters. Each letter is tried, and
    /// the first error comes back.
    pub fn restore_resume(
        &self,
        resume: &Resume,
        letters: &RemovedLetters,
    ) -> Result<(), SaveError> {
        self.save_resume(resume, None)?;
        let _lock = self.lock()?;
        let write = |letter: &Value| -> Result<(), SaveError> {
            let Some(id) = letter["id"].as_str() else {
                return Ok(());
            };
            let path = self.letter_path(id);
            if path.try_exists()? {
                return Ok(());
            }
            let mut letter = letter.clone();
            letter["revision"] = 1.into();
            Ok(write_atomic(&path, &json_bytes(&letter)?)?)
        };
        let results: Vec<_> = letters.0.iter().map(write).collect();
        results.into_iter().collect()
    }

    /// Writes a letter of a backup, and gives the reason if its file must stay
    /// as it is. An edit since the backup was read is newer, and it stays.
    pub(super) fn import_letter(&self, letter: &Letter) -> Result<Option<Problem>, SaveError> {
        let stored = match self.read_letter(&letter.id)? {
            Some(Err(problem)) => return Ok(Some(problem)),
            Some(Ok(stored)) => stored,
            None => {
                return match self.save_letter(letter, None) {
                    Ok(_) => Ok(None),
                    Err(SaveError::Conflict) => {
                        Ok(Some(Problem::Unreadable("its résumé is gone".into())))
                    }
                    Err(error) => Err(error),
                };
            }
        };
        if !is_newer(&letter.updated_at, &stored.updated_at) {
            return Ok(None);
        }
        let mut next = letter.clone();
        for (key, value) in stored.extra {
            next.extra.entry(key).or_insert(value);
        }
        for (key, value) in stored.recipient.extra {
            next.recipient.extra.entry(key).or_insert(value);
        }
        self.save_letter(&next, Some(stored.revision.unwrap_or(0)))?;
        Ok(None)
    }
}
