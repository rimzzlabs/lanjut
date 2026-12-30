//! How the library saves, deletes, backs up, and restores profiles.

use std::path::Path;

use gpui::{Context, PathPromptOptions, Window};
use gpui_component::{WindowExt as _, button::Button, notification::Notification};
use lanjut_core::backup::{BackupError, Profile, parse_backup};
use lanjut_core::backup_plan::{ImportPlan, plan_import};
use lanjut_core::backup_write::{self, to_backup};
use lanjut_core::model::now_iso;
use lanjut_core::profiles::next_active;
use lanjut_core::store::SaveError;

use super::restore;
use crate::conflict::{self, Choice, Kind};
use crate::copy::{self, profiles as text};
use crate::library::{LibraryEvent, LibraryView};
use crate::word::Word;
use crate::{avatar, files, problems};

/// A backup holds text and a few photos. A file far past this is something
/// else.
const MOST_BYTES: u64 = 25 * 1024 * 1024;

/// Marks the note of a saved profile, so a new one takes its place.
struct Saved;

fn read_backup(path: &Path) -> Result<String, Word> {
    let size = std::fs::metadata(path).map_err(|_| text::UNREADABLE)?.len();
    if size > MOST_BYTES {
        return Err(text::TOO_LARGE);
    }
    let bytes = std::fs::read(path).map_err(|_| text::UNREADABLE)?;
    let shown = String::from_utf8_lossy(&bytes);
    Ok(shown.trim_start_matches('\u{feff}').to_owned())
}

impl LibraryView {
    /// Saves a new profile. It does not become the active one by itself: the
    /// note offers to switch to it.
    pub fn add_profile(
        &mut self,
        profile: &Profile,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let result = self.store.add_profile(self.library(), profile);
        // The guest is a profile among others from now on.
        if !self.after(result, window, cx) {
            return false;
        }
        let (view, id) = (cx.entity(), profile.id.clone());
        let note = Notification::success(text::created(&avatar::label(profile))).action(
            move |_, _, cx| {
                let (view, id) = (view.clone(), id.clone());
                Button::new("switch-profile")
                    .label(text::SWITCH)
                    .on_click(cx.listener(move |note, _, window, cx| {
                        view.update(cx, |view, cx| view.switch_to(&id, window, cx));
                        note.dismiss(window, cx);
                    }))
            },
        );
        window.push_notification(note, cx);
        true
    }

    /// Saves changes to a profile, and gives the stored copy. A save that
    /// another window got to first asks which version to keep.
    pub fn save_details(
        &mut self,
        profile: &Profile,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<Profile> {
        match self.store.save_details(profile) {
            Ok(saved) => {
                self.reload(cx);
                let note = Notification::success(text::SAVED).id::<Saved>();
                window.push_notification(note, cx);
                Some(saved)
            }
            Err(SaveError::Conflict) => {
                self.ask_which(profile, window, cx);
                None
            }
            Err(error) => {
                files::failed(copy::save::FAILED, problems::save_error(&error), window, cx);
                None
            }
        }
    }

    fn ask_which(&mut self, profile: &Profile, window: &mut Window, cx: &mut Context<Self>) {
        let stored = matches!(self.store.read_profile(&profile.id), Ok(Some(_)));
        let reload = {
            let view = cx.entity();
            std::rc::Rc::new(move |_: &mut Window, cx: &mut gpui::App| {
                view.update(cx, |view, cx| view.reload(cx));
            })
        };
        let (view, mine) = (cx.entity(), profile.clone());
        let write = move |next: Profile| -> conflict::Act {
            let view = view.clone();
            std::rc::Rc::new(move |window, cx| {
                view.update(cx, |view, cx| {
                    let result = view.store.save_profile(&next, None).map(|_| ());
                    view.after(result, window, cx);
                });
            })
        };
        let (kind, choices) = if stored {
            let mut copied = Profile::new(&copy::library::copy_of(&mine.name));
            copied.header = mine.header.clone();
            copied.summary = mine.summary.clone();
            let save = Choice {
                label: copy::conflict::SAVE_COPY,
                act: write(copied),
            };
            let keep = Choice {
                label: copy::conflict::KEEP_OTHER,
                act: reload,
            };
            (Kind::Changed, [save, keep])
        } else {
            let close = Choice {
                label: copy::conflict::CLOSE,
                act: reload,
            };
            let restore = Choice {
                label: copy::conflict::RESTORE,
                act: write(mine),
            };
            (Kind::Deleted, [close, restore])
        };
        conflict::ask(kind, copy::conflict::PROFILE, choices, window, cx);
    }

    pub fn remove_profiles(
        &mut self,
        ids: &[String],
        target: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let active = self.active().map(|profile| profile.id.clone());
        let next = active
            .as_deref()
            .and_then(|active| next_active(&self.library().profiles, ids, active))
            .map(ToOwned::to_owned);
        let result = self.store.remove_profiles(self.library(), ids, target);
        if self.after(result, window, cx)
            && next != active
            && let Some(next) = next
        {
            self.switch_to(&next, window, cx);
        }
        cx.emit(LibraryEvent::Rewritten);
    }

    /// Writes profiles, with their résumés and applications, as one file.
    pub fn back_up(&mut self, ids: &[String], window: &mut Window, cx: &mut Context<Self>) {
        let library = self.library();
        let picked: Vec<_> = library
            .profiles
            .iter()
            .filter(|profile| ids.contains(&profile.id))
            .collect();
        let name = match &*picked {
            [] => return,
            [one] => avatar::label(one),
            _ => backup_name(),
        };
        let backups: Vec<_> = picked
            .iter()
            .map(|profile| library.backup_of(profile))
            .collect();
        let suggestion = files::clean_name(&name, backup_write::EXTENSION);
        files::save_as(
            &suggestion,
            move || Ok(to_backup(&backups, &now_iso()).into_bytes()),
            |saved, window, cx| match saved {
                Ok(_) => {
                    window.push_notification(Notification::success(text::BACKUP_SAVED), cx);
                    window.close_all_dialogs(cx);
                }
                Err(message) => files::failed(text::BACKUP_FAILED, message, window, cx),
            },
            window,
            cx,
        );
    }

    /// Asks for a backup file, then for what to restore from it.
    pub fn ask_import(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let answer = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: None,
        });
        self.importing = true;
        cx.spawn_in(window, async move |this, cx| {
            let answer = answer.await;
            this.update_in(cx, |this, window, cx| {
                this.importing = false;
                if let Ok(Ok(Some(paths))) = answer
                    && let Some(path) = paths.first()
                {
                    this.import(path, window, cx);
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// Reads a backup file and asks which profiles to restore.
    pub fn import(&mut self, path: &Path, window: &mut Window, cx: &mut Context<Self>) {
        match read_backup(path) {
            Ok(file) => {
                self.import_text(&file, window, cx);
            }
            Err(message) => window.push_notification(Notification::error(message), cx),
        }
    }

    pub fn import_text(
        &mut self,
        file: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<gpui::Entity<restore::RestoreForm>> {
        let message = match parse_backup(file) {
            Ok(backups) => {
                self.reload(cx);
                let plans = plan_import(&backups, self.library());
                return Some(restore::ask(cx.entity(), plans, window, cx));
            }
            Err(BackupError::ResumeFile) => text::ONE_RESUME,
            Err(BackupError::NewerVersion) => text::NEWER,
            Err(BackupError::Syntax | BackupError::NotBackup | BackupError::Invalid) => {
                text::NOT_BACKUP
            }
        };
        window.push_notification(Notification::error(message), cx);
        None
    }

    /// Writes what the picked profiles change, and switches to the first one.
    pub fn restore(&mut self, plans: &[ImportPlan], window: &mut Window, cx: &mut Context<Self>) {
        let Some(first) = plans.first().map(|plan| plan.profile.id.clone()) else {
            return;
        };
        match self.store.restore(self.library(), plans) {
            Ok(refused) => {
                let names: Vec<_> = plans
                    .iter()
                    .map(|plan| avatar::label(&plan.profile))
                    .collect();
                window.push_notification(Notification::success(text::restored(&names)), cx);
                if !refused.is_empty() {
                    let note = Notification::warning(text::refused(refused.len()));
                    window.push_notification(note.autohide(false), cx);
                }
                self.reload(cx);
                self.switch_to(&first, window, cx);
            }
            Err(error) => {
                files::failed(
                    text::RESTORE_FAILED,
                    problems::save_error(&error),
                    window,
                    cx,
                );
                self.reload(cx);
            }
        }
        cx.emit(LibraryEvent::Rewritten);
    }
}

/// `lanjut-backup-2026-12-30`, with the day of this device.
fn backup_name() -> String {
    format!(
        "lanjut-backup-{}",
        jiff::ZonedDateTime::now().strftime("%Y-%m-%d")
    )
}
