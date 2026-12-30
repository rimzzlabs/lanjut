//! The first start: an empty library, the ways to start, and the backup that a
//! person drops on it.

use gpui::{ExternalPaths, FileDropEvent, InputEvent as _, point};
use gpui_component::WindowExt as _;
use lanjut_core::backup::{Profile, ProfileBackup};
use lanjut_core::backup_write::to_backup;
use lanjut_core::interchange::to_json;
use lanjut_core::model::now_iso;

use super::*;
use crate::create::Start;
use crate::editor::Tab;
use crate::library::LibraryEvent;

pub const PART: &str = "first";

/// A picture of one point.
const PHOTO: [u8; 70] = [
    137, 80, 78, 71, 13, 10, 26, 10, 0, 0, 0, 13, 73, 72, 68, 82, 0, 0, 0, 1, 0, 0, 0, 1, 8, 6, 0,
    0, 0, 31, 21, 196, 137, 0, 0, 0, 13, 73, 68, 65, 84, 120, 218, 99, 100, 248, 207, 80, 15, 0, 3,
    134, 1, 128, 90, 52, 125, 107, 0, 0, 0, 0, 73, 69, 78, 68, 174, 66, 96, 130,
];

impl Smoke {
    fn list<R>(
        &self,
        cx: &mut AsyncApp,
        act: impl FnOnce(
            &mut crate::library::LibraryView,
            &mut Window,
            &mut Context<crate::library::LibraryView>,
        ) -> R,
    ) -> Check<R> {
        self.update(cx, |workspace, window, cx| {
            let library = workspace.read(cx).library.clone();
            library.update(cx, |library, cx| act(library, window, cx))
        })
    }

    fn file_event(&self, event: FileDropEvent, cx: &mut AsyncApp) -> Check<bool> {
        self.update(cx, |_, window, cx| {
            window.dispatch_event(event.to_platform_input(), cx);
            cx.has_active_drag()
        })
    }

    /// The end of a drag is a release. The event of the platform would also
    /// bring the window to the front.
    fn let_go(&self, x: f32, y: f32, cx: &mut AsyncApp) -> Check {
        self.update(cx, |_, window, cx| {
            window.dispatch_event(super::speed::release(point(px(x), px(y))), cx);
        })
    }

    /// Drops a file at some places down the side panel, each time after a key,
    /// until `landed` says that the page took it.
    async fn drop_in_panel(
        &self,
        path: &Path,
        cx: &mut AsyncApp,
        landed: impl Fn(&mut Editor, &mut Window, &mut Context<Editor>) -> bool,
    ) -> Check {
        for place in 3..22 {
            let y = place as f32 * 40.0;
            self.key("escape", cx).await?;
            self.drag_at(path, 1230.0, y, cx)?;
            self.settled(cx).await?;
            self.let_go(1230.0, y, cx)?;
            cx.background_executor()
                .timer(Duration::from_millis(50))
                .await;
            self.settled(cx).await?;
            if self.act(cx, &landed)? {
                return Ok(());
            }
        }
        Err(format!("{} was dropped and lost", path.display()))
    }

    /// A photo and an import land after a key, as a backup does.
    async fn drops_after_a_key(&self, folder: &Path, cx: &mut AsyncApp) -> Check {
        self.update(cx, |workspace, window, cx| {
            let library = workspace.read(cx).library.clone();
            let resume = sample("en", "For drops");
            library.update(cx, |library, cx| library.create(&resume, &[], window, cx));
        })?;
        let editor = self.editor(cx)?;
        self.show_personal(&editor, "first-photo", cx).await?;
        let photo = folder.join("me.png");
        std::fs::write(&photo, PHOTO).map_err(text)?;
        self.drop_in_panel(&photo, cx, |editor, _, _| {
            editor.resume().header.photo.is_some()
        })
        .await?;

        let file = folder.join("resume.json");
        let mut other = sample("en", "Imported");
        other.header.fields.set_plain("firstName", "Ada");
        std::fs::write(&file, to_json(&other)).map_err(text)?;
        self.act(cx, |editor, _, cx| editor.show_tab(Tab::Document, cx))?;
        self.settled(cx).await?;
        self.drop_in_panel(&file, cx, |editor, window, cx| {
            editor.replace_pending(window, cx);
            editor.resume().header.fields.plain("firstName") == "Ada"
        })
        .await?;

        // The create sheet takes a file anywhere.
        self.list(cx, |_, _, cx| cx.emit(LibraryEvent::Create(None)))?;
        self.settled(cx).await?;
        self.key("shift", cx).await?;
        self.drag_at(&file, 800.0, 400.0, cx)?;
        self.settled(cx).await?;
        self.let_go(800.0, 400.0, cx)?;
        self.settled(cx).await?;
        let begins = self.update(cx, |workspace, _, cx| match &workspace.read(cx).sheet {
            Some(Sheet::Create(sheet)) => Some(sheet.read(cx).begins()),
            _ => None,
        })?;
        ensure(
            begins == Some((Start::Import, false)),
            "the create sheet lost a dropped file",
        )?;
        self.key("escape", cx).await?;
        self.settled(cx).await
    }

    async fn drag_in(&self, path: &Path, cx: &mut AsyncApp) -> Check {
        self.drag_at(path, 800.0, 400.0, cx)
    }

    fn drag_at(&self, path: &Path, x: f32, y: f32, cx: &mut AsyncApp) -> Check {
        let entered = FileDropEvent::Entered {
            position: point(px(x), px(y)),
            paths: ExternalPaths([path.to_path_buf()].into_iter().collect()),
        };
        ensure(self.file_event(entered, cx)?, "no file is over the window")
    }

    pub(super) async fn first_start(&self, cx: &mut AsyncApp) -> Check {
        self.draw("first-start", cx).await?;
        let new = |cx: &mut AsyncApp| {
            self.list(cx, |list, _, _| {
                (
                    list.is_new(),
                    list.empty_profile(),
                    list.holds_only_bad_files(),
                )
            })
        };
        ensure(new(cx)? == (true, None, false), "the library is not new")?;

        // The lead opens the create sheet on its first step.
        self.list(cx, |_, _, cx| cx.emit(LibraryEvent::Create(None)))?;
        self.settled(cx).await?;
        self.draw("first-create", cx).await?;
        let opened = self.update(cx, |workspace, _, cx| match &workspace.read(cx).sheet {
            Some(Sheet::Create(sheet)) => Some(sheet.read(cx).begins()),
            _ => None,
        })?;
        ensure(
            opened == Some((Start::Sample, true)),
            "the example does not start on the template step",
        )?;
        self.key("escape", cx).await?;
        self.settled(cx).await?;

        // A backup from another device, over the window and then dropped.
        let elsewhere = self.folder.with_extension("elsewhere");
        std::fs::create_dir_all(&elsewhere).map_err(text)?;
        let result = self.restore_first(&elsewhere, cx).await;
        std::fs::remove_dir_all(&elsewhere).map_err(text)?;
        result?;

        // A library that was not read takes no drop.
        self.list(cx, |list, _, cx| {
            list.error = Some("the disk does not answer".into());
            cx.notify();
        })?;
        self.settled(cx).await?;
        self.key("escape", cx).await?;
        self.drag_at(&self.folder, 800.0, 400.0, cx)?;
        self.settled(cx).await?;
        let noted =
            |cx: &mut AsyncApp| self.update(cx, |_, window, cx| window.notifications(cx).len());
        let before = noted(cx)?;
        self.let_go(800.0, 400.0, cx)?;
        self.settled(cx).await?;
        ensure(noted(cx)? == before, "a library with an error took a drop")?;

        // Two profiles and nothing saved: the text of a new device.
        let store = Store::open(&self.folder).map_err(text)?;
        for id in ["one", "two"] {
            let mut profile = Profile::new(id);
            profile.id = id.into();
            store
                .save_profile(&profile, None)
                .map_err(|_| "could not save a profile")?;
        }
        self.list(cx, |list, _, cx| list.reload(cx))?;
        self.draw("first-two-profiles", cx).await?;
        ensure(
            new(cx)? == (true, None, false),
            "a profile without files counts",
        )?;

        // Only a file that nobody can read: the two buttons, and no "nothing yet".
        std::fs::write(store.resume_path("damaged"), "{ not json").map_err(text)?;
        self.list(cx, |list, _, cx| list.reload(cx))?;
        self.draw("first-damaged", cx).await?;
        ensure(
            new(cx)? == (false, None, true),
            "a damaged file counts as nothing",
        )?;
        std::fs::remove_file(store.resume_path("damaged")).map_err(text)?;

        // The other profile has a résumé, so the text names this one.
        let mut resume = sample("en", "Of the other one");
        resume.profile_id = Some("two".into());
        store
            .save_resume(&resume, None)
            .map_err(|_| "could not save")?;
        self.list(cx, |list, window, cx| {
            list.reload(cx);
            list.switch_to("one", window, cx);
        })?;
        self.draw("first-other-profile", cx).await?;
        let (is_new, named, _) = new(cx)?;
        ensure(!is_new && named.is_some(), "the empty profile has no name")?;

        std::fs::create_dir_all(&elsewhere).map_err(text)?;
        let result = self.drops_after_a_key(&elsewhere, cx).await;
        std::fs::remove_dir_all(&elsewhere).map_err(text)?;
        result
    }

    async fn restore_first(&self, folder: &Path, cx: &mut AsyncApp) -> Check {
        let file = folder.join("backup.lanjut.json");
        let mut grace = Profile::new("Grace");
        grace.header.fields.set_plain("firstName", "Grace");
        let backup = ProfileBackup {
            profile: grace,
            resumes: vec![sample("en", "From another device")],
            letters: Vec::new(),
        };
        std::fs::write(&file, to_backup(&[backup], &now_iso())).map_err(text)?;
        self.drag_in(&file, cx).await?;
        self.draw("first-drag", cx).await?;
        ensure(
            !self.file_event(FileDropEvent::Exited, cx)?,
            "the file is still over the window",
        )?;
        self.draw("first-drag-left", cx).await?;
        self.drag_in(&file, cx).await?;
        self.draw("first-drag-again", cx).await?;
        self.let_go(800.0, 400.0, cx)?;
        self.settled(cx).await?;
        self.draw("first-restore", cx).await?;
        let asks = self.update(cx, |_, window, cx| window.has_active_dialog(cx))?;
        ensure(asks, "a dropped backup does not ask what to restore")?;
        self.update(cx, |_, window, cx| window.close_all_dialogs(cx))?;
        self.settled(cx).await
    }
}
