//! Merges the records of the older Lanjut into the store, and remembers what
//! came over. A document that the person deletes later never comes back.

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::{Found, Record, steps};
use crate::backup::{Profile, ProfileBackup};
use crate::backup_plan::plan_import;
use crate::links::move_legacy_links;
use crate::model::Resume;
use crate::profiles::GUEST;
use crate::store::{Library, SaveError, Store};

const MARK: &str = "older.json";
/// The documents as the older app stored them.
const KEPT: &str = "older";
/// The details of a guest that nobody saved are never the newer ones.
const BEFORE_ALL: &str = "1970-01-01T00:00:00.000Z";

/// What the store knows about the move.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
struct Mark {
    /// Everything that can come is here.
    done: bool,
    /// The edit time of each résumé and profile that came over, by its id.
    taken: BTreeMap<String, String>,
}

/// What a start brought over.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Brought {
    /// The résumés that were not here, or not as new.
    pub resumes: usize,
    /// The documents that this app cannot read. The library names them.
    pub unreadable: usize,
    /// The profile that the older app was on.
    pub active: Option<String>,
    /// The older app was open, so the next start looks again.
    pub open: bool,
    /// Documents can be missing, because the files are damaged.
    pub damaged: bool,
    /// An earlier start brought documents too, and told the person.
    pub again: bool,
}

fn mark_path(store: &Store) -> PathBuf {
    store.root().join(MARK)
}

fn mark(store: &Store) -> Mark {
    fs::read(mark_path(store))
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default()
}

/// Whether nothing is left to bring.
pub fn is_done(store: &Store) -> bool {
    mark(store).done
}

/// Whether no start has brought anything yet.
pub fn is_first(store: &Store) -> bool {
    !mark_path(store).exists()
}

fn text<'a>(value: &'a Value, key: &str) -> &'a str {
    value.get(key).and_then(Value::as_str).unwrap_or("")
}

/// The records of one object store. An id can come twice, when WebKit left the
/// files of an earlier version, and then the newest edit counts.
fn newest<'a>(records: &'a [Record], store: &str) -> Vec<&'a Record> {
    let edited = |record: &Record| {
        let value = record.value.as_ref().ok();
        value
            .map_or("", |value| text(value, "updatedAt"))
            .to_owned()
    };
    let mut all: Vec<&Record> = Vec::new();
    for record in records.iter().filter(|record| record.store == store) {
        match all.iter_mut().find(|known| known.key == record.key) {
            Some(known) if edited(record) > edited(known) => *known = record,
            Some(_) => {}
            None => all.push(record),
        }
    }
    all
}

fn read_resume(doc: &Value) -> Option<Resume> {
    serde_json::from_value(steps::climb(doc.clone()).ok()?).ok()
}

/// A profile has no schema version, and the web gives it its links as it reads
/// it.
fn read_profile(doc: &Value) -> Option<Profile> {
    let mut profile: Profile = serde_json::from_value(doc.clone()).ok()?;
    move_legacy_links(&mut profile.header);
    Some(profile)
}

/// The profile that stands in when the older app saved none.
fn guest(resumes: &[Resume]) -> Profile {
    let mut guest = Profile::guest();
    let first = resumes.iter().map(|resume| &resume.created_at).min();
    guest.created_at = first.cloned().unwrap_or_else(|| BEFORE_ALL.into());
    guest.updated_at = BEFORE_ALL.into();
    guest
}

impl Mark {
    fn is_new(&self, id: &str, edited: &str) -> bool {
        self.taken.get(id).is_none_or(|taken| taken != edited)
    }
}

impl Store {
    /// Two starts at the same moment bring the documents one after the other.
    pub fn hold_older(&self) -> io::Result<fs::File> {
        let lock = fs::File::options()
            .create(true)
            .truncate(false)
            .write(true)
            .open(self.root().join("older.lock"))?;
        lock.lock()?;
        Ok(lock)
    }

    /// Keeps a document as the older app stored it.
    fn keep_raw(&self, kind: &str, record: &Record) -> io::Result<()> {
        let bytes = match &record.value {
            Ok(value) => serde_json::to_vec(value)?,
            Err(bytes) => bytes.clone(),
        };
        let folder = self.root().join(KEPT).join(kind);
        fs::create_dir_all(&folder)?;
        let name = crate::store::file_name(&record.key);
        crate::store::write_atomic(&folder.join(name), &bytes)
    }

    /// Puts a document that this app cannot read where the library names it. A
    /// file with the same id stays.
    fn show_raw(&self, kind: &str, record: &Record) -> io::Result<()> {
        let name = crate::store::file_name(&record.key);
        let path = self.root().join(kind).join(&name);
        if path.try_exists()? {
            return Ok(());
        }
        let bytes = fs::read(self.root().join(KEPT).join(kind).join(name))?;
        crate::store::write_atomic(&path, &bytes)
    }

    /// Reads the records of one kind. The ones that stay unread are kept too,
    /// and never stop the others.
    fn read_older<T>(
        &self,
        kind: &str,
        found: &Found,
        mark: &mut Mark,
        unreadable: &mut usize,
        read: fn(&Value) -> Option<T>,
    ) -> io::Result<Vec<T>> {
        let mut all = Vec::new();
        for record in newest(&found.records, kind) {
            let value = record.value.as_ref().ok();
            let edited = value.map_or("", |value| text(value, "updatedAt"));
            if !mark.is_new(&record.key, edited) {
                continue;
            }
            self.keep_raw(kind, record)?;
            // The id names the file, so it must be the one of the record.
            let same = value.filter(|value| text(value, "id") == record.key);
            if let Some(item) = same.and_then(read) {
                all.push(item);
            } else {
                self.show_raw(kind, record)?;
                *unreadable += 1;
            }
            mark.taken.insert(record.key.clone(), edited.to_owned());
        }
        Ok(all)
    }

    /// Brings the documents of the older Lanjut here. Both can have the same
    /// one, and then the newest edit stays. An error leaves the move open, and
    /// the next start does it again without a second copy of anything.
    pub fn bring_older(&self, found: &Found) -> Result<Brought, SaveError> {
        if found.records.is_empty() && !found.damaged {
            return Ok(Brought::default());
        }
        let again = !is_first(self);
        let mut mark = mark(self);
        let mut unreadable = 0;
        let mut resumes =
            self.read_older("resumes", found, &mut mark, &mut unreadable, read_resume)?;
        let mut profiles =
            self.read_older("profiles", found, &mut mark, &mut unreadable, read_profile)?;
        profiles.sort_by(|a, b| a.created_at.cmp(&b.created_at));
        let library = self.load()?;
        let all = newest(&found.records, "profiles");
        if all.is_empty() && !resumes.is_empty() {
            profiles.push(guest(&resumes));
        }
        // A résumé with no profile showed under the oldest one.
        let stored = |record: &&Record| record.value.as_ref().ok().and_then(read_profile);
        let mut older: Vec<Profile> = all.iter().filter_map(stored).collect();
        older.sort_by(|a, b| a.created_at.cmp(&b.created_at));
        let home = older
            .first()
            .map_or(GUEST, |profile| &profile.id)
            .to_owned();
        for resume in &mut resumes {
            let owner = resume.profile_id.as_ref();
            if !owner.is_some_and(|id| older.iter().any(|profile| profile.id == *id)) {
                resume.profile_id = Some(home.clone());
            }
        }
        let count = self.merge_older(&library, profiles, resumes)?;
        for record in newest(&found.records, "leftovers") {
            self.bring_leftovers(record, &library)?;
        }
        mark.done = !found.open && !found.damaged;
        let bytes = serde_json::to_vec_pretty(&mark).map_err(io::Error::from)?;
        crate::store::write_atomic(&mark_path(self), &bytes)?;
        let active = found
            .records
            .iter()
            .find(|record| record.store == "app" && record.key == "activeProfileId");
        let active = active.and_then(|record| record.value.as_ref().ok()?.as_str());
        Ok(Brought {
            resumes: count,
            unreadable,
            active: active.map(Into::into),
            open: found.open,
            damaged: found.damaged,
            again,
        })
    }

    /// Gives how many résumés are new here, or newer than before.
    fn merge_older(
        &self,
        library: &Library,
        profiles: Vec<Profile>,
        mut resumes: Vec<Resume>,
    ) -> Result<usize, SaveError> {
        let mut backups = Vec::new();
        for profile in profiles {
            let is_own = |resume: &mut Resume| resume.profile_id.as_ref() == Some(&profile.id);
            backups.push(ProfileBackup {
                resumes: resumes.extract_if(.., is_own).collect(),
                profile,
                letters: Vec::new(),
            });
        }
        let mut shown = Library {
            resumes: library.resumes.clone(),
            profiles: library.profiles.clone(),
            ..Library::default()
        };
        if shown.profiles.is_empty() {
            // The library shows its résumés under the guest then.
            shown.profiles.push(Profile::guest());
        }
        let plans = plan_import(&backups, &shown);
        let changed = plans.iter().map(|plan| plan.add.len() + plan.update.len());
        let mut count: usize = changed.sum();
        count -= self.restore(&shown, &plans)?.len();
        // The rest has a profile that came over at an earlier start.
        for resume in resumes {
            count += usize::from(self.bring_one(&resume)?);
        }
        Ok(count)
    }

    fn bring_one(&self, resume: &Resume) -> Result<bool, SaveError> {
        let expected = match self.read_resume(&resume.id)? {
            None => None,
            Some(Ok(stored)) if stored.updated_at < resume.updated_at => {
                Some(stored.revision.unwrap_or(0))
            }
            Some(_) => return Ok(false),
        };
        self.save_resume(resume, expected)?;
        Ok(true)
    }

    /// The text that an import of a PDF could not place, for a résumé that was
    /// not here before.
    fn bring_leftovers(&self, record: &Record, before: &Library) -> io::Result<()> {
        let was_here = before.resumes.iter().any(|resume| resume.id == record.key);
        let items = record
            .value
            .as_ref()
            .ok()
            .and_then(|value| value.get("items"));
        let items: Vec<String> = items
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|item| item.as_str().map(Into::into))
            .collect();
        if was_here || items.is_empty() || !self.resume_path(&record.key).try_exists()? {
            return Ok(());
        }
        self.save_leftovers(&record.key, &items)
    }
}
