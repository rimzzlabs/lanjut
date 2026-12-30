//! What the store has read before. The library reads its files again at each
//! change of the page, and most of them are as they were.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, SystemTime};

use super::{Problem, fs, io, parse_resume, read_existing};
use crate::model::Resume;

/// Two writes in one step of the clock look the same from outside, so a file
/// that is this new is always read.
const FRESH: Duration = Duration::from_secs(2);

/// When a file was written, and how long it is.
type Stamp = (SystemTime, u64);

#[derive(Default)]
pub(super) struct Known(Mutex<HashMap<PathBuf, (Stamp, Arc<Resume>)>>);

impl Known {
    /// The résumé in a file, which is read only when it is not known.
    pub(super) fn read(
        &self,
        file: &fs::DirEntry,
        path: &Path,
    ) -> io::Result<Option<Result<Arc<Resume>, Problem>>> {
        // The stamp comes before the text: a write in between makes the next
        // read a real one.
        let stamp = file
            .metadata()
            .and_then(|details| Ok((details.modified()?, details.len())))
            .ok();
        let mut all = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some((known, resume)) = all.get(path)
            && Some(*known) == stamp
        {
            return Ok(Some(Ok(resume.clone())));
        }
        let read = read_existing(path, parse_resume)?.map(|read| read.map(Arc::new));
        all.remove(path);
        let is_old = |stamp: &Stamp| {
            let age = SystemTime::now().duration_since(stamp.0);
            age.is_ok_and(|age| age > FRESH)
        };
        if let (Some(stamp), Some(Ok(resume))) = (stamp.filter(is_old), &read) {
            all.insert(path.into(), (stamp, resume.clone()));
        }
        Ok(read)
    }
}
