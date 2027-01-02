//! The note for a person who used the older Lanjut (1.8, before this app). Its
//! résumés are in the storage of a web view, which this app cannot read. Only
//! the older app can write them as a backup.

use std::path::{Path, PathBuf};

use gpui::{
    App, Context, Global, InteractiveElement as _, IntoElement, ParentElement as _,
    StatefulInteractiveElement as _, Styled as _, div, px,
};
use gpui_component::{ActiveTheme as _, Disableable as _, h_flex, v_flex};

use crate::copy::old_lanjut as text;
use crate::feedback::outside;
use crate::library::LibraryView;
use crate::notice::Notice;
use crate::ui::{self, Look};

/// The identifier of the older app, which names its folder.
const NAME: &str = "com.rimzzlabs.lanjut";
/// The last steps of the note are from this version.
pub const RELEASE: &str = "https://github.com/rimzzlabs/lanjut/releases/tag/v1.8.2";

/// The folder of the older app was there as this app started.
struct IsThere;

impl Global for IsThere {}

/// Where the older app keeps its data on this system.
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

/// Asks once, as the app starts. An app with a folder of its own for the data
/// is a test, so it does not ask.
pub fn look(cx: &mut App) {
    if std::env::var_os(crate::DATA_DIR).is_none()
        && let Some(folder) = usual_folder()
    {
        look_at(&folder, cx);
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
