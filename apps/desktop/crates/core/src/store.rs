//! Files in the person's app data folder. Each résumé and each profile is one
//! JSON file. A write is atomic, and it never replaces a file that this version
//! cannot read, that a newer Lanjut wrote, or that changed since it was read.

mod applications;
pub mod changes;
pub mod edit_lock;
mod known;
mod leftovers;
mod letters;

pub use letters::RemovedLetters;

use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use serde_json::{Map, Value};

use crate::backup::{Profile, ProfileBackup};
use crate::letter::{Letter, parse_letter};
use crate::model::{Resume, SCHEMA_VERSION};

/// Why a stored file cannot be opened. The file stays as it is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Problem {
    Unreadable(String),
    /// Written by a newer Lanjut, with this schema version.
    Newer(u64),
    /// Written with a schema from before the first desktop version.
    Older(u64),
}

#[derive(Debug)]
pub enum SaveError {
    /// The file on disk is one that must not be replaced.
    Refused(Problem),
    /// Another window or program wrote or deleted the file first.
    Conflict,
    Io(io::Error),
}

impl From<io::Error> for SaveError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

/// A file in the library that cannot be opened.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BadFile {
    pub path: PathBuf,
    /// What the person calls it, when that part can still be read.
    pub title: Option<String>,
    pub problem: Problem,
}

#[derive(Debug, Default)]
pub struct Library {
    /// The newest edit first.
    pub resumes: Vec<Arc<Resume>>,
    pub profiles: Vec<Profile>,
    pub bad_files: Vec<BadFile>,
    /// The cover letters of every résumé, the newest edit first.
    pub letters: Vec<Letter>,
    /// Letters that cannot be opened. They stay on disk.
    pub bad_letters: Vec<BadFile>,
}

/// What an import of a backup changed.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct ImportSummary {
    pub added: usize,
    pub updated: usize,
    pub kept: usize,
    /// Résumés whose file on this device must not be replaced.
    pub refused: usize,
    pub applications: usize,
    pub letters: usize,
}

pub struct Store {
    root: PathBuf,
    known: known::Known,
}

/// Reads a résumé document, and refuses one of another schema version.
pub fn parse_resume(text: &str) -> Result<Resume, Problem> {
    let unreadable = |error: serde_json::Error| Problem::Unreadable(error.to_string());
    let value: Value = serde_json::from_str(text).map_err(unreadable)?;
    match value.get("schemaVersion").and_then(Value::as_u64) {
        Some(version) if version > SCHEMA_VERSION => return Err(Problem::Newer(version)),
        Some(version) if version < SCHEMA_VERSION => return Err(Problem::Older(version)),
        Some(_) => {}
        None => return Err(Problem::Unreadable("no schemaVersion".into())),
    }
    serde_json::from_value(value).map_err(unreadable)
}

fn parse_profile(text: &str) -> Result<Profile, Problem> {
    serde_json::from_str(text).map_err(|error| Problem::Unreadable(error.to_string()))
}

/// The title of a résumé or the name of a profile, from a file that this app
/// cannot open. It can also hold a value of the older Lanjut as it was.
fn title_of(bytes: &[u8]) -> Option<String> {
    let title = match serde_json::from_slice::<Value>(bytes) {
        Ok(value) => ["title", "name"]
            .iter()
            .find_map(|key| value.get(key)?.as_str().map(str::to_owned)),
        Err(_) => crate::older::webkit::title(bytes),
    };
    title.filter(|title| !title.trim().is_empty())
}

/// A file name for an id. The hash keeps ids apart that differ only in case or
/// in a character that a file name cannot hold.
pub(crate) fn file_name(id: &str) -> String {
    let hash = id.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
    });
    let safe: String = id
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_'))
        .take(40)
        .collect();
    format!("{safe}-{hash:016x}.json")
}

/// Writes beside the target and renames over it, so a crash leaves the old
/// file or the new one, never a part.
pub fn write_atomic(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let temporary = path.with_extension(format!("{}.tmp", crate::model::new_id()));
    let write = || -> io::Result<()> {
        let mut file = File::create(&temporary)?;
        file.write_all(bytes)?;
        file.sync_all()?;
        drop(file);
        fs::rename(&temporary, path)
    };
    let result = write();
    if result.is_err() {
        // The first error is the one to report.
        let _ = fs::remove_file(&temporary);
    }
    result
}

fn read_existing<T>(
    path: &Path,
    parse: fn(&str) -> Result<T, Problem>,
) -> io::Result<Option<Result<T, Problem>>> {
    match fs::read(path) {
        Ok(bytes) => Ok(Some(match std::str::from_utf8(&bytes) {
            Ok(text) => parse(text),
            Err(error) => Err(Problem::Unreadable(error.to_string())),
        })),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

fn json_bytes<T: serde::Serialize>(value: &T) -> io::Result<Vec<u8>> {
    let mut bytes = serde_json::to_vec_pretty(value)?;
    bytes.push(b'\n');
    Ok(bytes)
}

fn is_newer(candidate: &str, current: &str) -> bool {
    let read = |text: &str| text.parse::<jiff::Timestamp>().ok();
    match (read(candidate), read(current)) {
        (Some(candidate), Some(current)) => candidate > current,
        _ => false,
    }
}

impl Library {
    /// The profile that a résumé shows under: its own, or the first one when it
    /// names none that is here.
    pub fn owner(&self, resume: &Resume) -> Option<&Profile> {
        self.profiles
            .iter()
            .find(|profile| Some(&profile.id) == resume.profile_id.as_ref())
            .or(self.profiles.first())
    }
}

impl Store {
    pub fn open(root: impl Into<PathBuf>) -> io::Result<Self> {
        let root = root.into();
        fs::create_dir_all(root.join("resumes"))?;
        fs::create_dir_all(root.join("profiles"))?;
        fs::create_dir_all(root.join("letters"))?;
        Ok(Self {
            root,
            known: known::Known::default(),
        })
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn resume_path(&self, id: &str) -> PathBuf {
        self.root.join("resumes").join(file_name(id))
    }

    fn profile_path(&self, id: &str) -> PathBuf {
        self.root.join("profiles").join(file_name(id))
    }

    /// Held while a file is checked and written, so two running copies of the
    /// app cannot both pass the check.
    fn lock(&self) -> io::Result<File> {
        let lock = File::options()
            .create(true)
            .truncate(false)
            .write(true)
            .open(self.root.join("store.lock"))?;
        lock.lock()?;
        Ok(lock)
    }

    fn read_folder<T>(
        &self,
        folder: &str,
        read: impl Fn(&fs::DirEntry, &Path) -> io::Result<Option<Result<T, Problem>>>,
        id: fn(&T) -> &str,
        bad_files: &mut Vec<BadFile>,
    ) -> io::Result<Vec<T>> {
        let mut found = Vec::new();
        for file in fs::read_dir(self.root.join(folder))? {
            let file = file?;
            let path = file.path();
            if path.extension().is_none_or(|extension| extension != "json") {
                continue;
            }
            let problem = match read(&file, &path) {
                Ok(None) => continue,
                Ok(Some(Ok(item))) => {
                    // A save goes to the name that the id gives, so a copy
                    // under another name would split into two files.
                    if path
                        .file_name()
                        .is_some_and(|name| name == &*file_name(id(&item)))
                    {
                        found.push(item);
                        continue;
                    }
                    Problem::Unreadable("the file was renamed or copied".into())
                }
                Ok(Some(Err(problem))) => problem,
                Err(error) => Problem::Unreadable(error.to_string()),
            };
            let title = fs::read(&path).ok().and_then(|bytes| title_of(&bytes));
            bad_files.push(BadFile {
                path,
                title,
                problem,
            });
        }
        Ok(found)
    }

    pub fn load(&self) -> io::Result<Library> {
        let mut bad_files = Vec::new();
        let mut resumes = self.read_folder(
            "resumes",
            |file, path| self.known.read(file, path),
            |resume: &Arc<Resume>| &resume.id,
            &mut bad_files,
        )?;
        let mut profiles = self.read_folder(
            "profiles",
            |_, path| read_existing(path, parse_profile),
            |profile| &profile.id,
            &mut bad_files,
        )?;
        let mut bad_letters = Vec::new();
        let mut letters = self.read_folder(
            "letters",
            |_, path| read_existing(path, parse_letter),
            |letter| &letter.id,
            &mut bad_letters,
        )?;
        resumes.sort_by(|a, b| b.updated_at.cmp(&a.updated_at));
        letters.sort_by(|a, b| b.updated_at.cmp(&a.updated_at));
        profiles.sort_by(|a, b| a.created_at.cmp(&b.created_at));
        Ok(Library {
            resumes,
            profiles,
            bad_files,
            letters,
            bad_letters,
        })
    }

    pub fn read_resume(&self, id: &str) -> io::Result<Option<Result<Resume, Problem>>> {
        read_existing(&self.resume_path(id), parse_resume)
    }

    /// Writes a résumé and gives its new revision. `expected` is the revision
    /// that was read or written last, or nothing for a new résumé.
    pub fn save_resume(&self, resume: &Resume, expected: Option<u64>) -> Result<u64, SaveError> {
        let _lock = self.lock()?;
        let path = self.resume_path(&resume.id);
        let stored = match read_existing(&path, parse_resume)? {
            Some(Err(problem)) => return Err(SaveError::Refused(problem)),
            Some(Ok(stored)) => Some(stored.revision.unwrap_or(0)),
            None => None,
        };
        if stored != expected {
            return Err(SaveError::Conflict);
        }
        let revision = stored.or(resume.revision).unwrap_or(0) + 1;
        let mut next = resume.clone();
        next.revision = Some(revision);
        write_atomic(&path, &json_bytes(&next)?)?;
        Ok(revision)
    }

    /// Deletes a résumé with its cover letters, and gives the letters for an undo
    /// with `restore_resume`. A résumé that cannot be read is never deleted.
    pub fn delete_resume(&self, id: &str) -> Result<RemovedLetters, SaveError> {
        let _lock = self.lock()?;
        let path = self.resume_path(id);
        match read_existing(&path, parse_resume)? {
            Some(Err(problem)) => Err(SaveError::Refused(problem)),
            Some(Ok(_)) => {
                fs::remove_file(path)?;
                // They mean nothing without it, and nobody can act on an error.
                let _ = self.save_leftovers(id, &[]);
                Ok(self.delete_letters_of(id))
            }
            None => Ok(RemovedLetters::default()),
        }
    }

    fn import_resume(&self, resume: &Resume, summary: &mut ImportSummary) -> Result<(), SaveError> {
        let stored = match self.read_resume(&resume.id)? {
            None => {
                self.save_resume(resume, None)?;
                summary.added += 1;
                return Ok(());
            }
            Some(Err(_)) => {
                summary.refused += 1;
                return Ok(());
            }
            Some(Ok(stored)) => stored,
        };
        if !is_newer(&resume.updated_at, &stored.updated_at) {
            summary.kept += 1;
            return Ok(());
        }
        let mut next = resume.clone();
        for (key, value) in &stored.extra {
            next.extra.entry(key.clone()).or_insert(value.clone());
        }
        self.save_resume(&next, Some(stored.revision.unwrap_or(0)))?;
        summary.updated += 1;
        Ok(())
    }

    /// Merges a profile by id. The newer copy of the profile and of each job
    /// application wins, and nothing is deleted.
    fn import_profile(&self, incoming: &Profile) -> Result<(), SaveError> {
        let _lock = self.lock()?;
        let path = self.profile_path(&incoming.id);
        let next = match read_existing(&path, parse_profile)? {
            Some(Err(problem)) => return Err(SaveError::Refused(problem)),
            None => incoming.clone(),
            Some(Ok(stored)) => merge_profile(stored, incoming),
        };
        Ok(write_atomic(&path, &json_bytes(&next)?)?)
    }

    pub fn import_backup(&self, backups: &[ProfileBackup]) -> Result<ImportSummary, SaveError> {
        let mut summary = ImportSummary::default();
        for backup in backups {
            self.import_profile(&backup.profile)?;
            summary.applications += backup.profile.applications.len();
            for resume in &backup.resumes {
                self.import_resume(resume, &mut summary)?;
            }
            for letter in &backup.letters {
                if self.import_letter(letter)?.is_none() {
                    summary.letters += 1;
                }
            }
        }
        Ok(summary)
    }

    fn settings_path(&self) -> PathBuf {
        self.root.join("settings.json")
    }

    /// The saved settings, or nothing when there are none or they are broken.
    pub fn settings(&self) -> Map<String, Value> {
        fs::read_to_string(self.settings_path())
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default()
    }

    pub fn save_setting(&self, key: &str, value: Value) -> io::Result<()> {
        let _lock = self.lock()?;
        let mut settings = self.settings();
        settings.insert(key.into(), value);
        write_atomic(&self.settings_path(), &json_bytes(&settings)?)
    }
}

fn merge_profile(stored: Profile, incoming: &Profile) -> Profile {
    let text = |item: &Value, key: &str| -> String {
        item.get(key).and_then(Value::as_str).unwrap_or("").into()
    };
    let mut applications = stored.applications.clone();
    for item in &incoming.applications {
        let id = text(item, "id");
        match applications
            .iter_mut()
            .find(|known| text(known, "id") == id)
        {
            None => applications.push(item.clone()),
            Some(known) if is_newer(&text(item, "updatedAt"), &text(known, "updatedAt")) => {
                *known = item.clone();
            }
            Some(_) => {}
        }
    }
    let mut next = if is_newer(&incoming.updated_at, &stored.updated_at) {
        let mut next = incoming.clone();
        for (key, value) in stored.extra {
            next.extra.entry(key).or_insert(value);
        }
        next
    } else {
        stored
    };
    next.applications = applications;
    next
}
