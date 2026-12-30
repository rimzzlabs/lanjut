//! What other windows changed on the disk, so that this window's lists follow.
//! It stands in for the messages between the windows of the web app
//! (`docs/multi-window.md`): it looks at the files, and it tells which item was
//! saved or deleted, never its content.

use std::collections::hash_map::DefaultHasher;
use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use serde_json::Value;

use super::{Store, file_name};

/// Every kind of stored item that a window follows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum StoredKind {
    Resume,
    Profile,
    /// A job application. It is stored in the file of its profile.
    Application,
    Letter,
}

/// An item that another window or program wrote or deleted.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Change {
    pub kind: StoredKind,
    pub id: String,
    /// The revision on the disk now, or nothing if the item was deleted.
    pub revision: Option<u64>,
}

type Key = (StoredKind, String);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Seen {
    revision: u64,
    /// The hash of the content. Nothing for a write of this window, which says
    /// only its revision.
    content: Option<u64>,
}

struct KnownFile {
    changed: Option<SystemTime>,
    size: u64,
    items: Vec<(Key, Seen)>,
}

/// The items on the disk as this window last saw them.
pub struct Changes {
    root: PathBuf,
    files: HashMap<PathBuf, KnownFile>,
    seen: BTreeMap<Key, Seen>,
}

impl Changes {
    /// Starts from what is on the disk now. Make it before the first `load`, so
    /// that no change falls between the two.
    pub fn new(store: &Store) -> Self {
        let mut changes = Self {
            root: store.root().to_owned(),
            files: HashMap::new(),
            seen: BTreeMap::new(),
        };
        changes.poll();
        changes
    }

    /// Tells that this window wrote an item, with its new revision, or deleted
    /// it. The next `poll` then leaves that write out.
    pub fn wrote(&mut self, kind: StoredKind, id: &str, revision: Option<u64>) {
        let key = (kind, id.to_owned());
        match revision {
            Some(revision) => {
                let seen = Seen {
                    revision,
                    content: None,
                };
                self.seen.insert(key, seen);
            }
            None => _ = self.seen.remove(&key),
        }
    }

    /// What changed since the last call. It reads only the files that are not
    /// as they were. Where a folder or a file cannot be read, or a file is
    /// damaged, nothing counts as changed: a disk that is gone for a moment
    /// must not empty the lists.
    pub fn poll(&mut self) -> Vec<Change> {
        let folders =
            ["resumes", "profiles", "letters"].map(|folder| files_in(&self.root.join(folder)));
        let [Some(resumes), Some(profiles), Some(letters)] = folders else {
            return Vec::new();
        };
        let mut files = HashMap::new();
        let folders = [
            (resumes, StoredKind::Resume),
            (profiles, StoredKind::Profile),
            (letters, StoredKind::Letter),
        ];
        for (paths, kind) in folders {
            for path in paths {
                let known = self.files.remove(&path);
                if let Some(file) = read_file(&path, kind, known) {
                    files.insert(path, file);
                }
            }
        }
        self.files = files;
        let items = self.files.values().flat_map(|file| &file.items);
        let now: BTreeMap<Key, Seen> = items.cloned().collect();
        let mut changes = Vec::new();
        for (key, seen) in &now {
            let is_known = self.seen.get(key).is_some_and(|known| {
                known.revision == seen.revision
                    && known
                        .content
                        .is_none_or(|known| seen.content == Some(known))
            });
            if !is_known {
                changes.push(Change {
                    kind: key.0,
                    id: key.1.clone(),
                    revision: Some(seen.revision),
                });
            }
        }
        for key in self.seen.keys().filter(|key| !now.contains_key(key)) {
            changes.push(Change {
                kind: key.0,
                id: key.1.clone(),
                revision: None,
            });
        }
        self.seen = now;
        changes
    }
}

fn files_in(folder: &Path) -> Option<Vec<PathBuf>> {
    fs::read_dir(folder)
        .ok()?
        .map(|file| Some(file.ok()?.path()))
        .filter(|path| {
            path.as_ref().is_none_or(|path| {
                path.extension()
                    .is_some_and(|extension| extension == "json")
            })
        })
        .collect()
}

/// Reads the items of a file, or gives back what is known of it.
fn read_file(path: &Path, kind: StoredKind, known: Option<KnownFile>) -> Option<KnownFile> {
    let details = match fs::metadata(path) {
        Ok(details) => details,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return None,
        Err(_) => return known,
    };
    let (changed, size) = (details.modified().ok(), details.len());
    let is_same = |known: &KnownFile| {
        known.changed.is_some() && known.changed == changed && known.size == size
    };
    if known.as_ref().is_some_and(is_same) {
        return known;
    }
    let value = fs::read(path)
        .ok()
        .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok());
    let Some(value) = value else {
        return known;
    };
    Some(KnownFile {
        changed,
        size,
        items: items_of(path, value, kind),
    })
}

fn items_of(path: &Path, mut value: Value, kind: StoredKind) -> Vec<(Key, Seen)> {
    // The store refuses a file under another name than the one of its id.
    let is_named = |id: &str| path.file_name().is_some_and(|name| name == &*file_name(id));
    if !value["id"].as_str().is_some_and(is_named) {
        return Vec::new();
    }
    if kind != StoredKind::Profile {
        return item(kind, &value).into_iter().collect();
    }
    let applications = value
        .as_object_mut()
        .and_then(|profile| profile.remove("applications"));
    let applications = applications.iter().filter_map(Value::as_array).flatten();
    item(StoredKind::Profile, &value)
        .into_iter()
        .chain(applications.filter_map(|value| item(StoredKind::Application, value)))
        .collect()
}

fn item(kind: StoredKind, value: &Value) -> Option<(Key, Seen)> {
    let mut hasher = DefaultHasher::new();
    value.to_string().hash(&mut hasher);
    let seen = Seen {
        revision: value["revision"].as_u64().unwrap_or(0),
        content: Some(hasher.finish()),
    };
    Some(((kind, value["id"].as_str()?.to_owned()), seen))
}
