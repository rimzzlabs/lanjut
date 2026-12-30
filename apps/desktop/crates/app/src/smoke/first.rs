//! The first start: an empty library, the ways to start, and the backup that a
//! person drops on it.

use gpui::{ExternalPaths, FileDropEvent, InputEvent as _, point};
use gpui_component::WindowExt as _;
use lanjut_core::backup::{Profile, ProfileBackup};
use lanjut_core::backup_write::to_backup;
use lanjut_core::model::now_iso;

use super::*;
use crate::create::Start;
use crate::library::LibraryEvent;

pub const PART: &str = "first";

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

    async fn drag_in(&self, path: &Path, cx: &mut AsyncApp) -> Check {
        let entered = FileDropEvent::Entered {
            position: point(px(800.0), px(400.0)),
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
        ensure(!is_new && named.is_some(), "the empty profile has no name")
    }

    async fn restore_first(&self, folder: &Path, cx: &mut AsyncApp) -> Check {
        let file = folder.join("backup.lanjut.json");
        let mut grace = Profile::new("Grace");
        grace.header.fields.set_plain("firstName", "Grace");
        let backup = ProfileBackup {
            profile: grace,
            resumes: vec![sample("en", "From another device")],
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
        // The end of a drag is a release. The event of the platform would also
        // bring the window to the front.
        self.update(cx, |_, window, cx| {
            window.dispatch_event(super::speed::release(point(px(800.0), px(400.0))), cx);
        })?;
        self.settled(cx).await?;
        self.draw("first-restore", cx).await?;
        let asks = self.update(cx, |_, window, cx| window.has_active_dialog(cx))?;
        ensure(asks, "a dropped backup does not ask what to restore")?;
        self.update(cx, |_, window, cx| window.close_all_dialogs(cx))?;
        self.settled(cx).await
    }
}
