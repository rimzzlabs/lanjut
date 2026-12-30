//! Cover letters on disk, one file for each, as in
//! `packages/resume/src/db/letters.ts`.

use std::path::PathBuf;

use super::{Problem, SaveError, Store, file_name, io, is_newer, json_bytes, read_existing};
use crate::letter::{Letter, parse_letter};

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
        super::write_atomic(&self.letter_path(&letter.id), &json_bytes(&next)?)?;
        Ok(revision)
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
