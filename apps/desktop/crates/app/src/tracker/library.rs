//! How the library saves and deletes applications.

use gpui::{Context, Window};
use gpui_component::{WindowExt as _, button::Button, notification::Notification};
use lanjut_core::application::Application;
use lanjut_core::store::SaveError;

use crate::copy::{self, tracker as text};
use crate::library::{LibraryView, UNDO_SHOWS};
use crate::{files, problems};

/// Marks the note of a saved application, so a new one takes its place.
struct Saved;

impl LibraryView {
    /// Saves an application, and gives the stored copy. A conflict means that
    /// another window changed it, and the list shows the stored copy.
    pub fn save_application(
        &mut self,
        application: &Application,
        expected: Option<u64>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<Application, SaveError> {
        let profiles = &self.library().profiles;
        let owner = profiles
            .iter()
            .find(|profile| profile.id == application.profile_id);
        let result = owner.map_or(Err(SaveError::Conflict), |owner| {
            self.store.save_application(owner, application, expected)
        });
        self.reload(cx);
        match &result {
            Ok(_) => {
                let note = Notification::success(text::SAVED).id::<Saved>();
                window.push_notification(note, cx);
            }
            Err(SaveError::Conflict) => {
                let note = Notification::error(text::CONFLICT).id::<Saved>();
                window.push_notification(note, cx);
            }
            Err(error) => {
                files::failed(copy::save::FAILED, problems::save_error(error), window, cx);
            }
        }
        result
    }

    /// Deletes an application and offers it back for ten seconds.
    pub fn delete_application(
        &mut self,
        application: &Application,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let stored = self
            .applications()
            .iter()
            .find(|item| item.id == application.id)
            .unwrap_or(application)
            .clone();
        let result = self
            .store
            .delete_application(&stored.profile_id, &stored.id);
        if !self.after(result, window, cx) {
            return;
        }
        let view = cx.entity();
        let note = Notification::info(text::deleted(&stored.company))
            .action(move |_, _, cx| {
                let (view, stored) = (view.clone(), stored.clone());
                Button::new("undo-delete-application")
                    .label(text::UNDO)
                    .on_click(cx.listener(move |note, _, window, cx| {
                        view.update(cx, |view, cx| {
                            // The call tells the person how it went.
                            let _ = view.save_application(&stored, None, window, cx);
                        });
                        note.dismiss(window, cx);
                    }))
            })
            .timeout(Some(UNDO_SHOWS));
        window.push_notification(note, cx);
    }
}
