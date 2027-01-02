//! A person who used the older Lanjut (up to 1.8) finds their documents here.
//! They were in the storage of a web view. On Linux and macOS the first start
//! reads them from there (`lanjut_core::older`), and the person does nothing.
//!
//! The note is the last way out. It shows when that failed, and on Windows,
//! where nothing reads the files yet.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::Duration;

use gpui::{
    App, Context, Global, InteractiveElement as _, IntoElement, ParentElement as _,
    StatefulInteractiveElement as _, Styled as _, Window, div, px,
};
use gpui_component::{ActiveTheme as _, Disableable as _, h_flex, v_flex};
#[cfg(any(target_os = "linux", target_os = "macos"))]
use lanjut_core::older;
use lanjut_core::older::Brought;
#[cfg(any(target_os = "linux", target_os = "macos"))]
use lanjut_core::store::SaveError;
use lanjut_core::store::Store;

use crate::copy::old_lanjut as text;
use crate::feedback::outside;
use crate::library::LibraryView;
use crate::notice::Notice;
use crate::toast;
use crate::ui::{self, Look};

#[cfg(any(target_os = "linux", target_os = "macos", test))]
mod preferences;

/// The identifier of the older app, which names its folder.
const NAME: &str = "com.rimzzlabs.lanjut";
/// The last steps of the note are from this version.
pub const RELEASE: &str = "https://github.com/rimzzlabs/lanjut/releases/tag/v1.8.2";

/// How long the message about the documents shows. A person who has just updated
/// looks at the library first.
const LASTS: Duration = Duration::from_secs(8);

/// The start could not bring every document of the older app.
struct IsThere;

impl Global for IsThere {}

/// The folder of the older app. Only `look` sets it, so a test never reads the
/// one of the person who runs it.
static FOLDER: OnceLock<PathBuf> = OnceLock::new();

/// Where the older app keeps its data on this system. WebKit names the folder
/// by the identifier of the app on macOS.
#[cfg(target_os = "linux")]
fn usual_folder() -> Option<PathBuf> {
    crate::linux::data_dir(NAME)
}

#[cfg(not(target_os = "linux"))]
fn usual_folder() -> Option<PathBuf> {
    let (base, rest) = if cfg!(target_os = "macos") {
        ("HOME", "Library/WebKit")
    } else {
        ("LOCALAPPDATA", "")
    };
    Some(PathBuf::from(std::env::var_os(base)?).join(rest).join(NAME))
}

/// Asks once, before the app starts. An app with a folder of its own for the
/// data is a test, so it does not ask.
pub fn look() {
    if std::env::var_os(crate::DATA_DIR).is_none()
        && let Some(folder) = usual_folder().filter(|folder| folder.is_dir())
    {
        FOLDER.set(folder).ok();
    }
}

/// No source reads the files on this system yet, so the note shows at once.
#[cfg(not(any(target_os = "linux", target_os = "macos")))]
pub fn tell_at_start(cx: &mut App) {
    if let Some(folder) = FOLDER.get() {
        look_at(folder, cx);
    }
}

/// What the start did with the documents of the older app.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Move {
    /// There was nothing to bring, or it came at an earlier start.
    #[default]
    None,
    Came(Brought),
    /// Nothing came. The next start tries again.
    Failed,
}

/// Takes the preferences that both apps have. A choice that the person made in
/// this app stays. It runs before the first paint, which shows them.
pub fn bring_preferences(store: &Store) {
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    if let Some(folder) = FOLDER.get()
        && older::is_first(store)
    {
        let own = store.settings();
        let found = older::files::preferences(folder, store.root());
        for (key, value) in preferences::read(&found) {
            if !own.contains_key(key) {
                // Without it the person picks it again.
                store.save_setting(key, value).ok();
            }
        }
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    let _ = store;
}

/// Brings the documents, away from the window.
pub fn bring(store: &Store) -> Move {
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    if let Some(folder) = FOLDER.get() {
        return bring_from(folder, store);
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    let _ = store;
    Move::None
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
fn bring_from(folder: &Path, store: &Store) -> Move {
    if older::is_done(store) {
        return Move::None;
    }
    let Ok(_held) = store.hold_older() else {
        return Move::Failed;
    };
    // Another start can have done it in the meantime.
    if older::is_done(store) {
        return Move::None;
    }
    let is_first = older::is_first(store);
    let found = older::files::documents(folder, store.root());
    let Ok(came) = found
        .map_err(SaveError::from)
        .and_then(|found| store.bring_older(&found))
    else {
        return Move::Failed;
    };
    // The person looks for the documents in the profile that they were on.
    if let Some(active) = came
        .active
        .as_deref()
        .filter(|_| is_first && came.resumes > 0)
    {
        store
            .save_setting(crate::library::ACTIVE, active.into())
            .ok();
    }
    Move::Came(came)
}

/// At most one short message, when the first page is there.
pub fn tell(moved: &Move, window: &mut Window, cx: &mut App) {
    let count = match moved {
        Move::None => return,
        Move::Failed => {
            cx.set_global(IsThere);
            let missed = toast::warning(text::MISSED).timeout(None);
            return toast::show(missed, window, cx);
        }
        Move::Came(came) if came.damaged => {
            cx.set_global(IsThere);
            if came.again && came.resumes == 0 {
                return;
            }
            return toast::show(toast::warning(text::MISSED).timeout(None), window, cx);
        }
        Move::Came(came) if came.open => {
            return toast::show(toast::warning(text::OPEN).timeout(None), window, cx);
        }
        Move::Came(came) => came.resumes,
    };
    if count > 0 {
        let came = toast::success(text::CAME.fill(&[("count", &count)]));
        toast::show(came.timeout(Some(LASTS)), window, cx);
    }
}

/// Asks the system only whether the folder exists. Nothing opens it or lists
/// what it holds.
pub fn look_at(folder: &Path, cx: &mut App) {
    if folder.is_dir() {
        cx.set_global(IsThere);
    }
}

impl LibraryView {
    /// The note stands until a résumé is on this device, in any profile.
    pub(crate) fn says_old(&self, cx: &App) -> bool {
        cx.has_global::<IsThere>()
            && self.error.is_none()
            && self.leaving.is_none()
            && self.library().resumes.is_empty()
    }

    pub(crate) fn old_note(&self, cx: &mut Context<Self>) -> Option<impl IntoElement + use<>> {
        if !self.says_old(cx) {
            return None;
        }
        let quiet = cx.theme().muted_foreground;
        let steps = text::STEPS.into_iter().enumerate().map(|(at, step)| {
            let number = format!("{}.", at + 1);
            h_flex()
                .id(("old-step", at))
                .role(gpui::Role::ListItem)
                .aria_label(format!("{number} {step}"))
                .w_full()
                .items_start()
                .gap(px(6.0))
                .text_color(quiet)
                .child(div().flex_none().w(px(16.0)).child(number))
                .child(div().flex_1().min_w_0().child(step))
        });
        let restore = ui::labeled(
            "restore-old",
            Look::Outline,
            "tray-arrow-up",
            text::RESTORE,
            cx,
        )
        .disabled(self.busy())
        .takes_focus()
        .on_click(cx.listener(|this, _, window, cx| this.ask_import(window, cx)));
        let download = ui::labeled(
            "download-old",
            Look::Link,
            "arrow-square-out",
            text::DOWNLOAD,
            cx,
        )
        .on_click(|_, _, cx| outside::open(RELEASE, cx));
        let steps = v_flex()
            .id("old-steps")
            .role(gpui::Role::List)
            .gap(px(4.0))
            .children(steps);
        let body = v_flex().w_full().gap(px(12.0)).child(steps).child(
            h_flex()
                .flex_wrap()
                .gap(px(8.0))
                .child(restore)
                .child(download),
        );
        let note = Notice::warning("old-lanjut", text::KEEP)
            .title(text::TITLE)
            .action(body);
        Some(note)
    }
}

#[cfg(all(
    test,
    any(feature = "screenshots", target_os = "macos", target_os = "linux")
))]
mod tests {
    use gpui::TestAppContext;

    use super::*;

    #[cfg(target_os = "linux")]
    #[test]
    fn the_older_app_keeps_its_data_beside_ours() {
        let ours = crate::linux::usual_data_dir().unwrap();
        assert_eq!(usual_folder(), Some(ours.with_file_name(NAME)));
    }

    /// One home holds both, so a test with a home of its own reaches neither of
    /// the real ones.
    #[cfg(target_os = "macos")]
    #[test]
    fn the_older_app_keeps_its_data_in_the_same_home() {
        let ours = crate::mac::usual_data_dir().unwrap();
        let library = ours.ancestors().nth(2).unwrap();
        assert_eq!(usual_folder(), Some(library.join("WebKit").join(NAME)));
    }

    #[gpui::test]
    fn the_note_needs_the_folder_of_the_older_app(cx: &mut TestAppContext) {
        let base = std::env::temp_dir().join(format!("lanjut-old-{}", std::process::id()));
        let folder = base.join(NAME);
        cx.update(|cx| {
            look_at(&folder, cx);
            assert!(!cx.has_global::<IsThere>());
        });
        std::fs::create_dir_all(&base).unwrap();
        // A file with the name is no folder of the older app.
        std::fs::write(&folder, "").unwrap();
        cx.update(|cx| {
            look_at(&folder, cx);
            assert!(!cx.has_global::<IsThere>());
        });
        std::fs::remove_file(&folder).unwrap();
        std::fs::create_dir(&folder).unwrap();
        cx.update(|cx| {
            look_at(&folder, cx);
            assert!(cx.has_global::<IsThere>());
        });
        std::fs::remove_dir_all(&base).unwrap();
    }
}
