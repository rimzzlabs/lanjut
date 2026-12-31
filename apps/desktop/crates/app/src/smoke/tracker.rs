//! The job tracker: a new application, its stage, the match with a posting, a
//! delete with its undo, and a change from another window.

use lanjut_core::application::{Application, FormField, Stage};
use lanjut_core::job_match::ApplicationMatch;

use super::*;
use crate::tracker::{ApplicationSheet, SheetTab};

const SAVES_ITSELF: Duration = Duration::from_millis(1700);

impl Smoke {
    fn listed(&self, cx: &mut AsyncApp) -> Check<Vec<Application>> {
        self.update(cx, |workspace, _, cx| {
            workspace.read(cx).library.read(cx).applications().to_vec()
        })
    }

    pub(super) fn stored_jobs(&self) -> Check<Vec<Application>> {
        let library = Store::open(&self.folder)
            .and_then(|store| store.load())
            .map_err(text)?;
        let profiles = library.profiles.iter();
        Ok(profiles
            .flat_map(lanjut_core::application::applications_of)
            .collect())
    }

    pub(super) async fn sheet(
        &self,
        id: Option<&str>,
        name: &str,
        cx: &mut AsyncApp,
    ) -> Check<Entity<ApplicationSheet>> {
        self.overlay(name, cx, |workspace, window, cx| {
            workspace.show_application(id, window, cx);
        })
        .await?;
        self.update(cx, |workspace, _, cx| match &workspace.read(cx).sheet {
            Some(Sheet::Application(form)) => Some(form.clone()),
            _ => None,
        })?
        .ok_or_else(|| "the sheet of an application did not open".into())
    }

    pub(super) fn fill_in(
        &self,
        form: &Entity<ApplicationSheet>,
        field: FormField,
        words: &str,
        cx: &mut AsyncApp,
    ) -> Check {
        self.update(cx, |_, window, cx| {
            let form = form.read(cx);
            let line = form.lines.iter().find(|(at, _)| *at == field).cloned();
            let long = form.long.iter().find(|(at, _)| *at == field).cloned();
            if let Some((_, state)) = line {
                state.update(cx, |state, cx| {
                    state.replace_all(words.to_owned(), window, cx);
                });
            } else if let Some((_, state)) = long {
                state.update(cx, |state, cx| {
                    state.replace_all(words.to_owned(), window, cx);
                });
            }
        })
    }

    async fn pause(&self, cx: &mut AsyncApp) {
        cx.background_executor().timer(SAVES_ITSELF).await;
    }

    fn sheet_is_open(&self, cx: &mut AsyncApp) -> Check<bool> {
        self.update(cx, |workspace, _, cx| workspace.read(cx).sheet.is_some())
    }

    pub(super) fn shut(&self, cx: &mut AsyncApp) -> Check {
        self.update(cx, |workspace, window, cx| {
            workspace.update(cx, |workspace, cx| workspace.close_sheet(window, cx));
        })
    }

    pub(super) async fn applications(&self, cx: &mut AsyncApp) -> Check {
        self.update(cx, |workspace, window, cx| {
            workspace.update(cx, |workspace, cx| workspace.show_tracker(window, cx));
        })?;
        self.draw("tracker-empty", cx).await?;

        // It does not save before it has a role and a company.
        let form = self.sheet(None, "tracker-new", cx).await?;
        self.fill_in(&form, FormField::Role, "Frontend Engineer", cx)?;
        self.pause(cx).await;
        ensure(self.stored_jobs()?.is_empty(), "it saved without a company")?;
        self.fill_in(&form, FormField::Company, "Acme Corp", cx)?;
        self.fill_in(
            &form,
            FormField::PostingUrl,
            "https://acme.example/jobs/1",
            cx,
        )?;
        self.pause(cx).await;
        let saved = self.stored_jobs()?;
        ensure(
            saved.len() == 1
                && saved[0].company == "Acme Corp"
                && saved[0].posting_url.as_deref() == Some("https://acme.example/jobs/1"),
            "the application did not save itself",
        )?;
        let id = saved[0].id.clone();
        self.matched(&form, cx).await?;

        // A real key moves the stage, and Escape saves and closes.
        self.update(cx, |_, window, cx| {
            let focus = form.read(cx).stage_focus.clone();
            focus.focus(window, cx);
        })?;
        self.draw("tracker-stage", cx).await?;
        self.key("right", cx).await?;
        self.draw("tracker-stage", cx).await?;
        self.key("escape", cx).await?;
        ensure(!self.sheet_is_open(cx)?, "Escape did not close the sheet")?;
        let saved = self.stored_jobs()?;
        ensure(
            saved.len() == 1 && saved[0].stage == Stage::Applied && saved[0].applied_at.is_some(),
            "the stage was not saved as the sheet closed",
        )?;

        // Without a company the edit is lost, and the note says so.
        let form = self.sheet(Some(&id), "tracker-open", cx).await?;
        self.fill_in(&form, FormField::Company, "", cx)?;
        self.shut(cx)?;
        ensure(
            self.stored_jobs()?[0].company == "Acme Corp",
            "an application lost its company",
        )?;
        // A link that is no address does not take the rest with it.
        let form = self.sheet(Some(&id), "tracker-open", cx).await?;
        self.fill_in(&form, FormField::PortalUrl, "not an address", cx)?;
        self.fill_in(&form, FormField::Notes, "Call on Monday", cx)?;
        self.shut(cx)?;
        let saved = self.stored_jobs()?;
        ensure(
            saved[0].portal_url.is_none() && saved[0].notes == "Call on Monday",
            "a wrong link took the notes with it",
        )?;

        self.letter_for_job(cx).await?;
        self.several(cx).await?;
        self.gone_and_back(&id, cx).await?;
        self.changed_there(&id, cx).await?;
        self.cards_leave(cx).await
    }

    async fn matched(&self, form: &Entity<ApplicationSheet>, cx: &mut AsyncApp) -> Check {
        let first = self.update(cx, |workspace, _, cx| {
            workspace.read(cx).library.read(cx).resumes()[0].id.clone()
        })?;
        self.update(cx, |_, window, cx| {
            form.update(cx, |form, cx| {
                form.link_resume(Some(first), window, cx);
                form.show_tab(SheetTab::Match, cx);
            });
        })?;
        self.fill_in(
            form,
            FormField::PostingText,
            "We need TypeScript, Go, PostgreSQL, and Kubernetes. Kubernetes is a must. \
             You know TypeScript well, and you lead a haberdashery.",
            cx,
        )?;
        let found = self.update(cx, |_, _, cx| form.read(cx).found.clone())?;
        let ApplicationMatch::Report(report) = found else {
            return Err("the posting was not compared".into());
        };
        let has = |terms: &[lanjut_core::job_match::Term], word: &str| {
            terms.iter().any(|term| term.label.to_lowercase() == word)
        };
        ensure(
            has(&report.matched, "typescript") && has(&report.missing, "haberdashery"),
            "the match has other words",
        )?;
        self.draw_both("tracker-match", cx).await?;
        self.update(cx, |_, _, cx| {
            form.update(cx, |form, cx| form.show_tab(SheetTab::Notes, cx));
        })?;
        self.draw("tracker-notes", cx).await?;
        self.update(cx, |_, _, cx| {
            form.update(cx, |form, cx| form.show_tab(SheetTab::Details, cx));
        })?;
        self.draw_both("tracker-details", cx).await
    }

    /// A job that is still new writes its letter. The form stays while the first
    /// save gives the job its id.
    async fn letter_for_job(&self, cx: &mut AsyncApp) -> Check {
        let resume = self.update(cx, |workspace, _, cx| {
            workspace.read(cx).library.read(cx).resumes()[0].id.clone()
        })?;
        let form = self.sheet(None, "tracker-letter-none", cx).await?;
        self.fill_in(&form, FormField::Role, "Bridge Engineer", cx)?;
        self.fill_in(&form, FormField::Company, "Span & Co", cx)?;
        self.update(cx, |_, window, cx| {
            form.update(cx, |form, cx| form.link_resume(Some(resume), window, cx));
        })?;
        self.pause(cx).await;
        self.still(cx).await?;
        let same = self.update(cx, |workspace, _, cx| {
            matches!(&workspace.read(cx).sheet, Some(Sheet::Application(open)) if *open == form)
                && !form.read(cx).is_new()
        })?;
        ensure(same, "the first save replaced the form")?;
        self.fill_in(&form, FormField::Role, "Senior Bridge Engineer", cx)?;
        self.draw("tracker-letter-write", cx).await?;
        self.update(cx, |_, window, cx| {
            form.update(cx, |form, cx| form.write_letter(window, cx));
        })?;
        self.settled(cx).await?;
        self.draw("tracker-letter-opened", cx).await?;
        ensure(!self.sheet_is_open(cx)?, "the sheet stayed over the letter")?;
        let letter = self.letter_now(cx)?;
        ensure(
            letter.recipient.company == "Span & Co"
                && letter.subject_role.as_deref() == Some("Senior Bridge Engineer"),
            "the letter does not know the job",
        )?;
        let jobs = self.stored_jobs()?;
        let job = jobs.iter().find(|job| job.company == "Span & Co");
        let job = job.ok_or("the job is not on disk")?.clone();
        ensure(
            job.letter_id.as_ref() == Some(&letter.id) && job.role == "Senior Bridge Engineer",
            "the job does not link its letter",
        )?;
        let page = self.update(cx, |workspace, window, cx| {
            workspace.update(cx, |workspace, cx| {
                workspace.tour_here(window, cx).is_none() && workspace.shows_letter(cx)
            })
        })?;
        ensure(page, "a letter has a tour of the résumé")?;

        // The library counts it.
        self.update(cx, |workspace, window, cx| {
            workspace.update(cx, |workspace, cx| workspace.close(window, cx));
        })?;
        self.draw("library-letters", cx).await?;
        self.update(cx, |workspace, window, cx| {
            workspace.update(cx, |workspace, cx| workspace.show_tracker(window, cx));
        })?;
        let form = self
            .sheet(Some(&job.id), "tracker-letter-linked", cx)
            .await?;
        self.rest(cx).await?;
        for (name, letter) in [
            ("letter-off", None),
            ("letter-on", Some(job.letter_id.clone())),
        ] {
            self.update(cx, |_, window, cx| {
                form.update(cx, |form, cx| {
                    form.link_letter(letter.flatten(), window, cx)
                });
            })?;
            self.moves(name, 12, cx).await?;
        }
        // Without its résumé the job loses the letter, which stays on disk.
        self.update(cx, |_, window, cx| {
            form.update(cx, |form, cx| form.link_resume(None, window, cx));
        })?;
        self.shut(cx)?;
        let jobs = self.stored_jobs()?;
        let kept = jobs.iter().find(|item| item.id == job.id);
        ensure(
            kept.is_some_and(|item| item.letter_id.is_none()),
            "a job kept the letter of another résumé",
        )?;
        self.update(cx, |workspace, window, cx| {
            workspace.update(cx, |workspace, cx| {
                let library = workspace.library.clone();
                library.update(cx, |library, cx| {
                    library.delete_application(&job, window, cx)
                });
            });
            crate::toast::check::clear(window, cx);
        })
    }

    /// The list with a few more, one stage of it, and a stage from a newer
    /// version.
    async fn several(&self, cx: &mut AsyncApp) -> Check {
        let store = Store::open(&self.folder).map_err(text)?;
        let library = store.load().map_err(text)?;
        let profile = library.profiles.first().ok_or("no profile")?;
        for (role, company, stage) in [
            ("Platform Engineer", "Globex", Stage::Interview),
            ("Design Lead", "Initech", Stage::Rejected),
            ("Data Engineer", "Umbrella", Stage::Offer),
        ] {
            let mut item = Application::new(&profile.id);
            item.role = role.into();
            item.company = company.into();
            item.set_stage(stage, &lanjut_core::model::now_iso());
            store
                .save_application(profile, &item, None)
                .map_err(|_| "could not save")?;
        }
        let mut newer = Application::new(&profile.id).to_value();
        newer["stage"] = "ghosted".into();
        let mut files = std::fs::read_dir(self.folder.join("profiles")).map_err(text)?;
        let path = files.next().ok_or("no profile")?.map_err(text)?.path();
        let file = std::fs::read(&path).map_err(text)?;
        let mut file: serde_json::Value = serde_json::from_slice(&file).map_err(text)?;
        let all = file["applications"].as_array_mut().ok_or("no list")?;
        all.push(newer);
        std::fs::write(&path, file.to_string()).map_err(text)?;
        self.update(cx, |workspace, _, cx| {
            let library = workspace.read(cx).library.clone();
            library.update(cx, LibraryView::reload);
        })?;
        ensure(self.listed(cx)?.len() == 4, "the list misses applications")?;
        self.draw_both("tracker", cx).await?;
        self.update(cx, |workspace, _, cx| {
            if let Some(view) = &workspace.read(cx).tracker.clone() {
                view.update(cx, |view, _| view.stage = Some(Stage::Interview));
            }
        })?;
        self.draw("tracker-interview", cx).await
    }

    /// A deleted card fades in its place, and the others take that place. After
    /// the last one, the words of an empty tracker come in.
    async fn cards_leave(&self, cx: &mut AsyncApp) -> Check {
        self.update(cx, |workspace, _, cx| {
            if let Some(view) = &workspace.read(cx).tracker.clone() {
                view.update(cx, |view, cx| {
                    view.stage = None;
                    cx.notify();
                });
            }
        })?;
        self.settled(cx).await?;
        let delete = |job: Application, cx: &mut AsyncApp| {
            self.update(cx, |workspace, window, cx| {
                let library = workspace.read(cx).library.clone();
                library.update(cx, |library, cx| {
                    library.delete_application(&job, window, cx)
                });
            })
        };
        let left = |cx: &mut AsyncApp| {
            self.update(cx, |workspace, _, cx| {
                let library = workspace.read(cx).library.read(cx);
                (library.applications().len(), library.leaving_job.is_some())
            })
        };
        let all = self.listed(cx)?;
        delete(all[1].clone(), cx)?;
        ensure(left(cx)?.1, "a deleted card is gone at once")?;
        self.film("job-gone", 34, cx).await?;
        self.rest(cx).await?;
        ensure(left(cx)? == (all.len() - 1, false), "a deleted card stays")?;
        for job in self.listed(cx)? {
            delete(job, cx)?;
        }
        self.film("jobs-empty", 40, cx).await?;
        self.rest(cx).await?;
        ensure(left(cx)? == (0, false), "the last card stays")?;
        self.update(cx, |_, window, cx| crate::toast::check::clear(window, cx))
    }

    async fn gone_and_back(&self, id: &str, cx: &mut AsyncApp) -> Check {
        self.sheet(Some(id), "tracker-open", cx).await?;
        self.click(930.0, 868.0, cx).await?;
        ensure(!self.sheet_is_open(cx)?, "Delete did not close the sheet")?;
        let has = move |all: Vec<Application>| all.iter().any(|item| item.id == id);
        ensure(!has(self.stored_jobs()?), "the application is still there")?;
        self.still(cx).await?;
        self.draw("tracker-deleted", cx).await?;
        self.click(1376.0, 847.0, cx).await?;
        ensure(has(self.stored_jobs()?), "Undo did not bring it back")?;
        self.update(cx, |_, window, cx| crate::toast::check::clear(window, cx))
    }

    /// Another window writes first. The other version stays, and the sheet
    /// closes with a note.
    async fn changed_there(&self, _: &str, cx: &mut AsyncApp) -> Check {
        let id = self.listed(cx)?.first().ok_or("no application")?.id.clone();
        let form = self.sheet(Some(&id), "tracker-open", cx).await?;
        let store = Store::open(&self.folder).map_err(text)?;
        let library = store.load().map_err(text)?;
        let owner = library.profiles.first().ok_or("no profile")?;
        let theirs = self.stored_jobs()?.into_iter().find(|item| item.id == id);
        let mut theirs = theirs.ok_or("the application is gone")?;
        let read = Some(theirs.revision.unwrap_or(0));
        theirs.notes = "Theirs".into();
        store
            .save_application(owner, &theirs, read)
            .map_err(|_| "could not save")?;
        self.fill_in(&form, FormField::Notes, "Mine", cx)?;
        self.pause(cx).await;
        ensure(!self.sheet_is_open(cx)?, "a conflict kept the sheet open")?;
        let stored = self.stored_jobs()?;
        let stored = stored.iter().find(|item| item.id == id);
        ensure(
            stored.is_some_and(|item| item.notes == "Theirs"),
            "a save replaced what another window wrote",
        )?;
        self.draw("tracker-conflict", cx).await?;
        self.update(cx, |_, window, cx| crate::toast::check::clear(window, cx))?;
        self.stage_keys(cx).await
    }
}
