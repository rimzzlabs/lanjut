//! The files of the older Lanjut on Linux and macOS, where WebKit wrote them.
//! Each database is copied first, and only the copy is opened, so the older app
//! finds its own files as it left them.
//!
//! The databases are the same on both. The folders differ, and so does the way
//! to see that the older app is open.

use std::collections::HashSet;
use std::fs::{self, Metadata};
use std::io;
use std::os::unix::fs::{DirBuilderExt as _, MetadataExt as _};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use rusqlite::types::ValueRef;
use rusqlite::{Connection, OpenFlags, Row};
#[cfg(target_os = "macos")]
use rustix::process::{Flock, FlockType, fcntl_getlk};

use super::{Found, Preferences, Record, webkit};

/// The name of the database that the older app made.
const DATABASE: &str = "lanjut";
/// WebKit changed its folders twice, and this name stayed.
const DOCUMENTS: &str = "IndexedDB.sqlite3";
/// SQLite keeps the newest changes beside the database until it closes it. An
/// app that runs, or that crashed, can have all of its data there. On macOS some
/// of it stays there after a proper end too.
const PARTS: [&str; 3] = ["", "-wal", "-journal"];
/// More folders than WebKit ever puts into each other.
const DEEPEST: usize = 8;
/// A copy takes milliseconds. An app that saves all the time leaves a gap.
const TRIES: usize = 8;
const PAUSE: Duration = Duration::from_millis(120);

/// The databases under a folder that `wanted` takes, by their file names.
fn find(folder: &Path, wanted: fn(&str) -> bool) -> Vec<PathBuf> {
    fn look(folder: &Path, wanted: fn(&str) -> bool, depth: usize, found: &mut Vec<PathBuf>) {
        let Ok(files) = fs::read_dir(folder) else {
            return;
        };
        for file in files.flatten() {
            let name = file.file_name();
            let name = name.to_string_lossy();
            let Ok(kind) = file.file_type() else { continue };
            // The caches hold thousands of files and no document.
            if kind.is_dir() && depth > 0 && !name.contains("Cache") {
                look(&file.path(), wanted, depth - 1, found);
            } else if kind.is_file() && wanted(&name) {
                found.push(file.path());
            }
        }
    }
    let mut found = Vec::new();
    look(folder, wanted, DEEPEST, &mut found);
    found.sort();
    found
}

fn part_of(database: &Path, part: &str) -> PathBuf {
    let mut path = database.as_os_str().to_owned();
    path.push(part);
    path.into()
}

type Stamp = (u64, u64, Option<SystemTime>);

fn stamps(database: &Path) -> io::Result<[Option<Stamp>; PARTS.len()]> {
    let stamp = |details: Metadata| (details.ino(), details.len(), details.modified().ok());
    let mut all = [None; PARTS.len()];
    for (slot, part) in all.iter_mut().zip(PARTS) {
        *slot = match fs::metadata(part_of(database, part)) {
            Ok(details) => Some(stamp(details)),
            Err(error) if error.kind() == io::ErrorKind::NotFound && !part.is_empty() => None,
            Err(error) => return Err(error),
        };
    }
    Ok(all)
}

/// Copies a database with the files beside it. A change in the middle would mix
/// two states, so the files must be the same before and after.
fn copy(database: &Path, folder: &Path) -> io::Result<PathBuf> {
    let target = folder.join("copy.sqlite3");
    for _ in 0..TRIES {
        for part in PARTS {
            match fs::remove_file(part_of(&target, part)) {
                Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error),
                _ => {}
            }
        }
        let before = stamps(database)?;
        let mut whole = true;
        for (part, stamp) in PARTS.iter().zip(&before) {
            if stamp.is_some() {
                let copied = fs::copy(part_of(database, part), part_of(&target, part));
                whole &= copied.is_ok();
            }
        }
        if whole && stamps(database).is_ok_and(|after| after == before) {
            return Ok(target);
        }
        std::thread::sleep(PAUSE);
    }
    Err(io::Error::other(
        "the older Lanjut changes its files all the time",
    ))
}

/// A new folder for the copies, which nobody else can read.
struct Copies(PathBuf);

impl Copies {
    fn new(inside: &Path) -> io::Result<Self> {
        let folder = inside.join(format!("older-copy-{}", std::process::id()));
        match fs::remove_dir_all(&folder) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error),
            _ => {}
        }
        fs::DirBuilder::new().mode(0o700).create(&folder)?;
        Ok(Self(folder))
    }
}

impl Drop for Copies {
    fn drop(&mut self) {
        // What stays is a copy, and the next start removes it.
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Removes the copies of a start that was stopped.
fn clean(inside: &Path) {
    for file in fs::read_dir(inside).into_iter().flatten().flatten() {
        if file
            .file_name()
            .to_string_lossy()
            .starts_with("older-copy-")
        {
            let _ = fs::remove_dir_all(file.path());
        }
    }
}

/// The preferences of a web view are in databases of their own.
fn is_preferences(name: &str) -> bool {
    name.ends_with(".localstorage") || name == "localstorage.sqlite3"
}

/// Whether a program has one of the databases open. SQLite keeps a lock on a
/// database for as long as it is open, and Linux lists the locks.
#[cfg(target_os = "linux")]
fn is_open(databases: &[PathBuf]) -> bool {
    let files: HashSet<_> = databases
        .iter()
        .filter_map(|path| Some(fs::metadata(path).ok()?.ino().to_string()))
        .collect();
    let locks = fs::read_to_string("/proc/locks").unwrap_or_default();
    locks
        .lines()
        .filter(|line| line.contains("POSIX"))
        .filter_map(|line| {
            line.split_whitespace()
                .find(|part| part.matches(':').count() == 2)
        })
        .filter_map(|file| file.rsplit(':').next())
        .any(|file| files.contains(file))
}

/// Whether a program has one of the databases open. SQLite keeps a lock on a
/// database for as long as it is open, and macOS names the lock that stops ours.
/// This asks only, and locks nothing.
#[cfg(target_os = "macos")]
fn is_open(databases: &[PathBuf]) -> bool {
    let ours = Flock::from(FlockType::WriteLock);
    databases
        .iter()
        .filter_map(|path| fs::File::open(path).ok())
        .any(|file| fcntl_getlk(&file, &ours).is_ok_and(|held| held.is_some()))
}

/// The updater of the older app starts the new one before it ends, so a lock
/// gets a moment to go.
fn stays_open(databases: &[PathBuf]) -> bool {
    const WAITS: u32 = 15;
    for _ in 0..WAITS {
        if !is_open(databases) {
            return false;
        }
        std::thread::sleep(PAUSE);
    }
    true
}

fn open(copy: &Path) -> rusqlite::Result<Connection> {
    // SQLite writes the changes beside the copy into it.
    let flags = OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_NO_MUTEX;
    Connection::open_with_flags(copy, flags)
}

fn bytes_of<'a>(row: &'a Row, column: usize) -> rusqlite::Result<&'a [u8]> {
    Ok(match row.get_ref(column)? {
        ValueRef::Blob(bytes) | ValueRef::Text(bytes) => bytes,
        _ => &[],
    })
}

fn is_ours(database: &Connection) -> rusqlite::Result<bool> {
    let name = "SELECT value FROM IDBDatabaseInfo WHERE key = 'DatabaseName'";
    database.query_row(name, [], |row| {
        let name = bytes_of(row, 0)?;
        Ok(name == DATABASE.as_bytes() || webkit::utf16(name) == DATABASE)
    })
}

/// Reads the records one by one, and stops at the first page that is damaged.
/// The indexes use an order of WebKit that SQLite does not know.
fn walk(
    database: &Connection,
    order: &str,
    seen: &mut HashSet<i64>,
    records: &mut Vec<Record>,
) -> rusqlite::Result<()> {
    let text = format!(
        "SELECT Records.recordID, ObjectStoreInfo.name, Records.key, Records.value
         FROM Records NOT INDEXED JOIN ObjectStoreInfo ON ObjectStoreInfo.id = Records.objectStoreID
         ORDER BY Records.recordID {order}"
    );
    let mut ask = database.prepare(&text)?;
    let mut rows = ask.query([])?;
    while let Some(row) = rows.next()? {
        if !seen.insert(row.get(0)?) {
            continue;
        }
        let stored = bytes_of(row, 3)?;
        records.push(Record {
            store: row.get(1)?,
            key: webkit::key(bytes_of(row, 2)?).unwrap_or_default(),
            value: webkit::value(stored).ok_or_else(|| stored.to_vec()),
        });
    }
    Ok(())
}

/// The records of one copy, and whether all of them are there.
fn records(copy: &Path) -> rusqlite::Result<(Vec<Record>, bool)> {
    let database = open(copy)?;
    if !is_ours(&database)? {
        return Ok((Vec::new(), true));
    }
    let (mut seen, mut records) = (HashSet::new(), Vec::new());
    let whole = walk(&database, "ASC", &mut seen, &mut records).is_ok();
    if !whole {
        // The records behind the damage.
        let _ = walk(&database, "DESC", &mut seen, &mut records);
    }
    Ok((records, whole))
}

/// Reads every document of the older app. `folder` is its own, and the copies
/// are in `beside` for a moment.
pub fn documents(folder: &Path, beside: &Path) -> io::Result<Found> {
    clean(beside);
    let databases = find(folder, |name| name == DOCUMENTS);
    let mut found = Found::default();
    if databases.is_empty() {
        return Ok(found);
    }
    // The older app can run for a while before it opens its documents. It opens
    // the preferences at once.
    let all = find(folder, |name| name == DOCUMENTS || is_preferences(name));
    found.open = stays_open(&all);
    let copies = Copies::new(beside)?;
    for database in &databases {
        let copy = copy(database, &copies.0)?;
        match records(&copy) {
            Ok((records, whole)) => {
                found.records.extend(records);
                found.damaged |= !whole;
            }
            Err(_) => found.damaged = true,
        }
    }
    // A document that was saved while the files were read is not in them.
    found.open |= is_open(&all);
    Ok(found)
}

fn read_preferences(copy: &Path) -> rusqlite::Result<Preferences> {
    let database = open(copy)?;
    let mut ask = database.prepare("SELECT key, value FROM ItemTable")?;
    let rows = ask.query_map([], |row| {
        let key = String::from_utf8_lossy(bytes_of(row, 0)?).into_owned();
        Ok((key, webkit::utf16(bytes_of(row, 1)?)))
    })?;
    rows.collect()
}

/// The preferences of the older app. Without them the person picks them again,
/// so a file that cannot be read is no fault.
pub fn preferences(folder: &Path, beside: &Path) -> Preferences {
    let databases = find(folder, is_preferences);
    let Ok(copies) = Copies::new(beside) else {
        return Preferences::new();
    };
    databases
        .iter()
        .filter_map(|database| read_preferences(&copy(database, &copies.0).ok()?).ok())
        .flatten()
        .collect()
}
