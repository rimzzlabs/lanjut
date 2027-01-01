//! How the library saves and deletes applications.

use gpui::{Context, Window};
use lanjut_core::application::Application;
use lanjut_core::store::SaveError;

use crate::copy::{self, tracker as text};
use crate::leaving::Leaving;
use crate::library::{LibraryView, UNDO_SHOWS};
use crate::toast;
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
                let note = toast::success(text::SAVED).id::<Saved>();
                toast::show(note, window, cx);
            }
            Err(SaveError::Conflict) => {
                let note = toast::error(text::CONFLICT).id::<Saved>();
                toast::show(note, window, cx);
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
        // The page of the tracker knows where its card is.
        self.leaving_job = (!cx.reduce_motion()).then(|| Leaving::new(stored.clone(), 0));
        if !self.after(result, window, cx) {
            self.leaving_job = None;
            return;
        }
        Self::let_go(cx, |this| {
            if let Some(leaving) = &mut this.leaving_job {
                leaving.goes = true;
            }
        });
        let view = cx.entity();
        let note = toast::plain(text::deleted(&stored.company))
            .action(text::UNDO, move |window, cx| {
                view.update(cx, |view, cx| {
                    // The call tells the person how it went.
                    let _ = view.save_application(&stored, None, window, cx);
                });
            })
            .timeout(Some(UNDO_SHOWS));
        toast::show(note, window, cx);
    }
}
