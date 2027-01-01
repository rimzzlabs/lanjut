//! Saves the last changes when the app ends because of a fault. gpui draws
//! again after Windows resets the graphics device, but it ends the app if that
//! fails five times. An autosave can still wait then.

use std::path::PathBuf;
use std::sync::{Arc, Mutex, mpsc};
use std::time::Duration;

use lanjut_core::letter::Letter;
use lanjut_core::model::Resume;
use lanjut_core::session::{LetterSession, Session};
use lanjut_core::store::Store;

/// The thread of gpui that draws again after a reset, or ends the app.
const FRAMES: &str = "VSyncProvider";

enum Document {
    Resume(Arc<Resume>),
    Letter(Arc<Letter>),
}

impl Document {
    fn id(&self) -> &str {
        match self {
            Self::Resume(resume) => &resume.id,
            Self::Letter(letter) => &letter.id,
        }
    }
}

pub struct Unsaved {
    root: PathBuf,
    document: Document,
    revision: Option<u64>,
}

impl Unsaved {
    pub fn resume(store: &Store, session: &Session) -> Self {
        Self {
            root: store.root().to_owned(),
            document: Document::Resume(session.shared()),
            revision: session.revision(),
        }
    }

    pub fn letter(store: &Store, session: &LetterSession) -> Self {
        Self {
            root: store.root().to_owned(),
            document: Document::Letter(session.shared()),
            revision: session.revision(),
        }
    }
}

/// The open résumé, and its open letter.
#[cfg(not(test))]
fn waiting() -> &'static Mutex<Vec<Unsaved>> {
    static UNSAVED: Mutex<Vec<Unsaved>> = Mutex::new(Vec::new());
    &UNSAVED
}

/// The tests run at the same time, so each has a list of its own.
#[cfg(test)]
fn waiting() -> &'static Mutex<Vec<Unsaved>> {
    thread_local!(static UNSAVED: &'static Mutex<Vec<Unsaved>> = Box::leak(Box::default()));
    UNSAVED.with(|unsaved| *unsaved)
}

fn keep(work: Unsaved) {
    if let Ok(mut unsaved) = waiting().lock() {
        unsaved.retain(|one| one.document.id() != work.document.id());
        unsaved.push(work);
    }
}

/// Keeps what waits for its save.
pub fn remember(store: &Store, session: &Session) {
    keep(Unsaved::resume(store, session));
}

pub fn remember_letter(store: &Store, session: &LetterSession) {
    keep(Unsaved::letter(store, session));
}

/// The changes of the document are saved, or the person dropped them.
pub fn forget(id: &str) {
    if let Ok(mut unsaved) = waiting().lock() {
        unsaved.retain(|one| one.document.id() != id);
    }
}

/// A write that fails has nobody left to tell.
pub fn write(unsaved: &Unsaved) {
    let Ok(store) = Store::open(&unsaved.root) else {
        return;
    };
    match &unsaved.document {
        Document::Resume(resume) => _ = store.save_resume(resume, unsaved.revision),
        Document::Letter(letter) => _ = store.save_letter(letter, unsaved.revision),
    }
}

/// Writes the changes before a fault ends the app. A fault in another thread
/// does not end it, and the usual save comes after that one.
pub fn install() {
    let usual = std::panic::take_hook();
    let window = std::thread::current().id();
    std::panic::set_hook(Box::new(move |fault| {
        let thread = std::thread::current();
        if thread.id() == window || thread.name() == Some(FRAMES) {
            save();
        }
        usual(fault);
    }));
}

/// The fault can hold the lock of the store, so nobody waits for long.
fn save() {
    let Ok(unsaved) = waiting()
        .try_lock()
        .map(|mut all| std::mem::take(&mut *all))
    else {
        return;
    };
    if unsaved.is_empty() {
        return;
    }
    in_time(move || unsaved.iter().for_each(write));
}

/// Does the work away from the window. Gives whether it ended in 2 seconds.
pub fn in_time(work: impl FnOnce() + Send + 'static) -> bool {
    let (done, wait) = mpsc::channel();
    std::thread::spawn(move || {
        work();
        done.send(())
    });
    wait.recv_timeout(Duration::from_secs(2)).is_ok()
}

#[cfg(test)]
mod tests {
    use std::time::Instant;

    use super::*;

    #[test]
    fn a_fault_saves_what_waits_and_nothing_that_was_dropped() {
        let root = std::env::temp_dir().join(format!("lanjut-{}", lanjut_core::model::new_id()));
        let store = Store::open(&root).unwrap();
        let resume = Resume::blank("Saved");
        store.save_resume(&resume, None).unwrap();
        let stored = || {
            store
                .read_resume(&resume.id)
                .unwrap()
                .unwrap()
                .ok()
                .unwrap()
        };
        let mut session = Session::stored(stored());
        session.edit(Instant::now(), |resume| resume.title = "Typed".into());

        remember(&store, &session);
        forget(&resume.id);
        save();
        assert_eq!(stored().title, "Saved");

        remember(&store, &session);
        forget("another");
        save();
        assert_eq!(stored().title, "Typed");

        // The open letter comes along.
        let letter = Letter::new(&resume.id, "2026-07-01", None);
        store.save_letter(&letter, None).unwrap();
        let read = || {
            store
                .read_letter(&letter.id)
                .unwrap()
                .unwrap()
                .ok()
                .unwrap()
        };
        let mut open = LetterSession::stored(read());
        open.edit(Instant::now(), |letter| letter.title = "Typed".into());
        remember_letter(&store, &open);
        save();
        assert_eq!(read().title, "Typed");

        // Another window wrote meanwhile, so its version stays.
        remember(&store, &session);
        save();
        assert_eq!(stored().revision, Some(session.revision().unwrap() + 1));
        std::fs::remove_dir_all(root).unwrap();
    }
}
