//! A new profile, its name, its own saves, a backup, and a delete.

use lanjut_core::backup::Profile;
use lanjut_core::backup_write::to_backup;
use lanjut_core::model::now_iso;
use lanjut_core::profiles::GUEST;

use super::*;
use crate::profiles::{Mode, ProfileForm, ask_delete, ask_export};

/// Longer than the pause before a profile saves itself.
const SAVES_ITSELF: Duration = Duration::from_millis(1700);

impl Smoke {
    fn profiles(&self, cx: &mut AsyncApp) -> Check<(Vec<Profile>, String)> {
        self.update(cx, |workspace, _, cx| {
            let library = workspace.read(cx).library.read(cx);
            let active = library.active().map(|profile| profile.id.clone());
            (
                library.library().profiles.clone(),
                active.unwrap_or_default(),
            )
        })
    }

    pub(super) async fn profile_form(
        &self,
        mode: Mode,
        name: &str,
        cx: &mut AsyncApp,
    ) -> Check<Entity<ProfileForm>> {
        self.overlay(name, cx, |workspace, window, cx| {
            workspace.show_profile(mode, window, cx);
        })
        .await?;
        self.draw_both(name, cx).await?;
        self.update(cx, |workspace, _, cx| match &workspace.read(cx).sheet {
            Some(Sheet::Profile(form)) => Some(form.clone()),
            _ => None,
        })?
        .ok_or_else(|| "the form of a profile did not open".into())
    }

    pub(super) fn close_all(&self, cx: &mut AsyncApp) -> Check {
        self.update(cx, |workspace, window, cx| {
            window.close_all_dialogs(cx);
            workspace.update(cx, |workspace, cx| workspace.close_sheet(window, cx));
        })
    }

    pub(super) async fn people(&self, cx: &mut AsyncApp) -> Check {
        let (before, active) = self.profiles(cx)?;
        ensure(
            before.len() == 1 && active == GUEST,
            "the guest does not stand in for a profile",
        )?;

        // The guest names itself, and saves itself.
        let form = self.profile_form(Mode::Active, "profile-edit", cx).await?;
        let fields = self.update(cx, |_, _, cx| form.read(cx).fields.clone())?;
        self.type_text(&fields, "Ada", cx)?;
        cx.background_executor().timer(SAVES_ITSELF).await;
        let store = Store::open(&self.folder).map_err(text)?;
        let saved = store.load().map_err(text)?.profiles;
        ensure(
            saved.len() == 1 && saved[0].display_name() == "Ada",
            "a profile does not save itself",
        )?;
        self.close_all(cx)?;

        // A second one with the same name asks before it is saved.
        let form = self.profile_form(Mode::New, "profile-new", cx).await?;
        let fields = self.update(cx, |_, _, cx| form.read(cx).fields.clone())?;
        self.type_text(&fields, "ada", cx)?;
        self.draw_both("profile-same-name", cx).await?;
        let asks = self.update(cx, |_, window, cx| {
            form.update(cx, |form, cx| form.submit(window, cx));
            let asks = window.has_active_dialog(cx);
            window.close_all_dialogs(cx);
            asks
        })?;
        ensure(asks, "a second profile with one name did not ask")?;
        self.type_text(&fields, "Alan", cx)?;
        self.still(cx).await?;
        // Enter in a field is the button of the form.
        let name = self.first_name(&fields, cx)?;
        let name = name.ok_or("the form has no first name")?;
        self.update(cx, |_, window, cx| {
            name.update(cx, |name, cx| name.focus(window, cx));
        })?;
        self.key("enter", cx).await?;
        self.draw("profile-added", cx).await?;
        let (both, active) = self.profiles(cx)?;
        ensure(
            both.len() == 2 && active == GUEST,
            "a new profile must not become the active one",
        )?;
        let alan = both
            .iter()
            .find(|profile| profile.id != GUEST)
            .cloned()
            .ok_or("the new profile is gone")?;
        // The end of the form, where a profile can go once there is another.
        self.profile_form(Mode::Active, "profile-edit-two", cx)
            .await?;
        self.update(cx, |_, window, cx| {
            let middle = gpui::point(gpui::px(1000.0), gpui::px(500.0));
            window.dispatch_event(super::speed::wheel(middle, -100.0), cx);
        })?;
        self.update(cx, |_, window, cx| crate::toast::check::clear(window, cx))?;
        self.draw_both("profile-end", cx).await?;
        self.close_all(cx)?;
        self.menu_and_backup(&alan, cx).await?;
        self.give_away(&alan, cx).await
    }

    async fn menu_and_backup(&self, alan: &Profile, cx: &mut AsyncApp) -> Check {
        self.overlay("menu-profiles", cx, |workspace, _, cx| {
            workspace.profile_open = true;
            cx.notify();
        })
        .await?;
        self.overlay("menu-profiles-selected", cx, |workspace, _, cx| {
            workspace.picked = vec![alan.id.clone()];
            cx.notify();
        })
        .await?;
        self.overlay("dialog-export-profiles", cx, |workspace, window, cx| {
            workspace.profile_open = false;
            workspace.picked.clear();
            ask_export(&workspace.library, vec![GUEST.into()], window, cx);
        })
        .await?;
        self.close_all(cx)?;

        // A backup from another device: a person of its own with one résumé.
        let mut grace = Profile::new("Grace");
        grace.header.fields.set_plain("firstName", "Grace");
        let backup = lanjut_core::backup::ProfileBackup {
            profile: grace.clone(),
            resumes: vec![sample("en", "From another device")],
            letters: Vec::new(),
        };
        let file = to_backup(&[backup], &now_iso());
        let ask = self.update(cx, |workspace, window, cx| {
            let library = workspace.read(cx).library.clone();
            library.update(cx, |library, cx| library.import_text(&file, window, cx))
        })?;
        let ask = ask.ok_or("the backup was refused")?;
        self.draw_both("dialog-restore", cx).await?;
        self.update(cx, |_, window, cx| {
            ask.update(cx, |ask, cx| ask.submit(window, cx));
        })?;
        self.draw("library-restored", cx).await?;
        let (all, active) = self.profiles(cx)?;
        let shown = self.update(cx, |workspace, _, cx| {
            workspace.read(cx).library.read(cx).resumes().len()
        })?;
        ensure(
            all.len() == 3 && active == grace.id && shown == 1,
            "the restore did not switch to the profile of the file",
        )
    }

    async fn give_away(&self, alan: &Profile, cx: &mut AsyncApp) -> Check {
        let (_, grace) = self.profiles(cx)?;
        let ids = [grace, alan.id.clone()];
        let form = self.update(cx, |workspace, window, cx| {
            let library = workspace.read(cx).library.clone();
            ask_delete(&library, &ids, window, cx)
        })?;
        let form = form.ok_or("the delete did not ask")?;
        self.draw_both("dialog-delete-profiles", cx).await?;
        self.update(cx, |_, window, cx| {
            form.update(cx, |form, cx| form.submit(window, cx));
        })?;
        self.draw("library-one-profile", cx).await?;
        let (left, active) = self.profiles(cx)?;
        let titles = self.update(cx, |workspace, _, cx| {
            let resumes = workspace.read(cx).library.read(cx).resumes();
            resumes
                .iter()
                .any(|resume| resume.title == "From another device")
        })?;
        ensure(
            left.len() == 1 && active == GUEST && titles,
            "a deleted profile did not give its résumés away",
        )
    }
}
