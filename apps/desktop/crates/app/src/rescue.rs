//! Saves the last changes when the app ends because of a fault. gpui draws
//! again after Windows resets the graphics device, but it ends the app if that
//! fails five times. An autosave can still wait then.

use std::path::PathBuf;
use std::sync::{Mutex, mpsc};
use std::time::Duration;

use lanjut_core::model::Resume;
use lanjut_core::session::Session;
use lanjut_core::store::Store;

/// The thread of gpui that draws again after a reset, or ends the app.
const FRAMES: &str = "VSyncProvider";

struct Unsaved {
    root: PathBuf,
    resume: Resume,
    revision: Option<u64>,
}

static UNSAVED: Mutex<Option<Unsaved>> = Mutex::new(None);

/// Keeps what waits for its save.
pub fn remember(store: &Store, session: &Session) {
    if let Ok(mut unsaved) = UNSAVED.lock() {
        *unsaved = Some(Unsaved {
            root: store.root().to_owned(),
            resume: session.resume().clone(),
            revision: session.revision(),
        });
    }
}

/// The changes of the résumé are saved, or the person dropped them.
pub fn forget(id: &str) {
    if let Ok(mut unsaved) = UNSAVED.lock()
        && unsaved.as_ref().is_some_and(|one| one.resume.id == id)
    {
        *unsaved = None;
    }
}

fn write(unsaved: &Unsaved) -> bool {
    let store = Store::open(&unsaved.root);
    store.is_ok_and(|store| store.save_resume(&unsaved.resume, unsaved.revision).is_ok())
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
    let Some(unsaved) = UNSAVED.try_lock().ok().and_then(|mut one| one.take()) else {
        return;
    };
    let (done, wait) = mpsc::channel();
    std::thread::spawn(move || done.send(write(&unsaved)));
    wait.recv_timeout(Duration::from_secs(2)).ok();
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

        // Another window wrote meanwhile, so its version stays.
        remember(&store, &session);
        save();
        assert_eq!(stored().revision, Some(session.revision().unwrap() + 1));
        std::fs::remove_dir_all(root).unwrap();
    }
}
