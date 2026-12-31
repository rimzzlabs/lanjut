//! Pictures of what the other parts pass by: the questions about work that can
//! get lost, the calendar of a letter, the dialogs of the profiles, a job with
//! its letter, and the lists of levels. `tongue-rest-de-900x600-dark` names the
//! language, the window, and the theme as `tongue-de-900x600-dark` does.

use std::rc::Rc;

use lanjut_core::application::Application;
use lanjut_core::backup::{Profile, ProfileBackup};
use lanjut_core::backup_write::to_backup;
use lanjut_core::letter_words::LetterField;
use lanjut_core::model::now_iso;
use lanjut_core::registry::SectionKind;
use lanjut_core::words::LANGUAGES;

use super::super::*;
use crate::conflict::{self, Choice, Kind};
use crate::copy::conflict as versions;
use crate::editor::letter::{DocumentKind, LetterAct};
use crate::leave::Leaving;
use crate::popup::Places;
use crate::profiles::ask_delete;
use crate::theme::Choice as Look;

pub const PICTURES: &str = "tongue-rest-";

impl Smoke {
    pub(in crate::smoke) async fn rest_looks(&self, part: &str, cx: &mut AsyncApp) -> Check {
        let part = part.trim_start_matches(PICTURES);
        let (part, end) = part
            .strip_suffix("-dark")
            .map_or((part, ""), |part| (part, "-dark"));
        let (language, size) = part.split_once('-').unwrap_or((part, ""));
        let known = LANGUAGES.into_iter().find(|id| *id == language);
        let language = known.ok_or("no such language")?;
        self.open_sample(cx).await?;
        self.update(cx, |workspace, window, cx| {
            workspace.update(cx, |workspace, cx| {
                workspace.pick_language(language, window, cx);
                if !end.is_empty() {
                    workspace.set_theme(Look::Dark, window, cx);
                }
            });
        })?;
        if let Some((width, height)) = size.split_once('x') {
            let (width, height) = (width.parse().map_err(text)?, height.parse().map_err(text)?);
            self.resize_both(width, height, cx).await?;
        }
        let english = self.update(cx, |workspace, _, cx| {
            let library = workspace.read(cx).library.read(cx);
            let all = library.resumes();
            all.iter()
                .find(|resume| resume.language == "en")
                .map(|resume| resume.id.clone())
        })?;
        let english = english.ok_or("no English sample")?;
        self.go_to(&english, cx)?;
        self.still(cx).await?;
        let name = |screen: &str| format!("t-{part}-{screen}{end}");
        let is_low = !size.is_empty();
        self.rest_levels(&name, is_low, cx).await?;
        self.rest_letter(&name, is_low, cx).await?;
        self.rest_asks(&english, &name, cx).await?;
        self.rest_people(&name, cx).await
    }

    async fn rest_levels(
        &self,
        name: &impl Fn(&str) -> String,
        is_low: bool,
        cx: &mut AsyncApp,
    ) -> Check {
        self.update(cx, |_, _, cx| cx.set_global(Places::default()))?;
        let editor = self.editor(cx)?;
        if is_low {
            self.act(cx, |editor, _, cx| editor.open_forms(true, cx))?;
        }
        for (screen, kind) in [
            ("levels-skills", SectionKind::Skills),
            ("levels-languages", SectionKind::Languages),
        ] {
            let found: Option<(String, String)> = self.open_resume(cx, |resume| {
                let section = resume.section_of(kind)?;
                Some((section.id.clone(), section.entries.first()?.id.clone()))
            })?;
            let (section, first) = found.ok_or("the sample has no levels")?;
            self.with_editor(&editor, &name(screen), cx, |editor, window, cx| {
                editor.change(window, cx, |resume| {
                    if let Some(section) = resume.section_mut(&section) {
                        section.show_proficiency = Some(true);
                    }
                });
                editor.show_part(Some(Part::Section(section.clone())), cx);
            })
            .await?;
            self.act(cx, |editor, _, cx| editor.scroll_to(&first, true, cx))?;
            cx.background_executor().timer(ANIMATION).await;
            self.rest(cx).await?;
            let menu = format!("levels-{first}");
            let (x, y, _) = self.place(&menu, cx)?;
            self.point(x, y, cx).await?;
            self.draw(&name(&format!("{screen}-hover")), cx).await?;
            self.hover_at((screen, 4.0, 300.0), cx)?;
            // Shut again with Escape, a list keeps the focus and its ring.
            self.open_by_key(&menu, cx).await?;
            self.rest(cx).await?;
            self.draw(&name(&format!("{screen}-open")), cx).await?;
            self.key("escape", cx).await?;
            self.rest(cx).await?;
            self.draw(&name(&format!("{screen}-focus")), cx).await?;
        }
        Ok(())
    }

    async fn rest_letter(
        &self,
        name: &impl Fn(&str) -> String,
        is_low: bool,
        cx: &mut AsyncApp,
    ) -> Check {
        self.act(cx, |editor, _, cx| {
            editor.show_part(None, cx);
            editor.open_forms(false, cx);
        })?;
        self.ask_letter(LetterAct::New, cx).await?;
        self.settled(cx).await?;
        self.act(cx, |editor, window, cx| {
            editor.write_letter_line(LetterField::Company, "Span & Co", window, cx)
        })?;
        self.act(cx, |editor, _, cx| editor.save(cx))?;
        if is_low {
            self.act(cx, |editor, _, cx| editor.open_forms(true, cx))?;
            self.still(cx).await?;
        }
        self.act(cx, |editor, window, cx| editor.show_days(true, window, cx))?;
        self.still(cx).await?;
        self.draw(&name("days"), cx).await?;
        self.key("escape", cx).await?;
        self.act(cx, |editor, _, cx| editor.open_forms(false, cx))?;
        let letter = self.letter_now(cx)?;
        let owner = self.update(cx, |workspace, _, cx| {
            workspace.read(cx).library.read(cx).active().cloned()
        })?;
        let owner = owner.ok_or("no profile is active")?;
        let mut job = Application::new(&owner.id);
        job.role = "Senior Bridge Engineer".into();
        job.company = "Span & Co".into();
        job.resume_id = Some(letter.resume_id.clone());
        job.letter_id = Some(letter.id.clone());
        let store = Store::open(&self.folder).map_err(text)?;
        store
            .save_application(&owner, &job, None)
            .map_err(|error| format!("{error:?}"))?;
        self.ask_letter(LetterAct::Resume, cx).await?;
        self.overlay(&name("job-list"), cx, |workspace, window, cx| {
            workspace.library.update(cx, LibraryView::reload);
            workspace.show_tracker(window, cx);
        })
        .await?;
        self.sheet(Some(&job.id), &name("job-letter"), cx).await?;
        self.shut(cx)
    }

    async fn rest_asks(
        &self,
        id: &str,
        name: &impl Fn(&str) -> String,
        cx: &mut AsyncApp,
    ) -> Check {
        self.go_to(id, cx)?;
        for (screen, kind, words) in [
            (
                "ask-changed",
                Kind::Changed,
                [versions::SAVE_COPY, versions::KEEP_OTHER],
            ),
            (
                "ask-deleted",
                Kind::Deleted,
                [versions::CLOSE, versions::RESTORE],
            ),
        ] {
            self.update(cx, |_, window, cx| {
                let choices = words.map(|label| Choice {
                    label,
                    act: Rc::new(|_, _| {}),
                });
                conflict::ask(kind, "resume", choices, window, cx);
            })?;
            self.question(&name(screen), cx).await?;
        }
        self.still(cx).await?;
        self.act(cx, |editor, window, cx| {
            let is_low = !editor.shows_forms(window, cx);
            editor.open_forms(is_low, cx);
        })?;
        self.still(cx).await?;
        let held = self.hold(id)?;
        self.write_name("Unsaved", cx).await?;
        for (screen, leaving) in [
            ("ask-close", Leaving::Close),
            ("ask-switch", Leaving::Switch),
            ("ask-window", Leaving::Window),
            ("ask-failed", Leaving::Close),
        ] {
            self.update(cx, |workspace, window, cx| {
                workspace.update(cx, |workspace, cx| {
                    let kind = DocumentKind::Resume;
                    workspace.ask_to_leave(leaving, kind, window, cx, |_, _, _| {});
                });
            })?;
            if screen == "ask-failed" {
                self.press(2, cx).await?;
            }
            self.question(&name(screen), cx).await?;
        }
        drop(held);
        let saved = self.act(cx, |editor, _, cx| editor.save(cx))?;
        ensure(saved, "the work was not saved in the end")
    }

    /// Draws the open dialog, and shuts it.
    async fn question(&self, name: &str, cx: &mut AsyncApp) -> Check {
        cx.background_executor().timer(ANIMATION).await;
        ensure(self.asks(cx)?, &format!("{name} did not open"))?;
        self.draw(name, cx).await?;
        self.update(cx, |_, window, cx| window.close_all_dialogs(cx))?;
        cx.background_executor().timer(ANIMATION).await;
        self.still(cx).await
    }

    async fn rest_people(&self, name: &impl Fn(&str) -> String, cx: &mut AsyncApp) -> Check {
        // The job is in the first profile already, so the résumés are its own.
        let store = Store::open(&self.folder).map_err(text)?;
        let mut alan = store.load().map_err(text)?.profiles[0].clone();
        let id = alan.id.clone();
        alan.header.fields.set_plain("firstName", "Alan");
        let read = alan.revision();
        let mut zoe = Profile::new("Zoe");
        zoe.header.fields.set_plain("firstName", "Zoe");
        for (profile, read) in [(&alan, Some(read)), (&zoe, None)] {
            store
                .save_profile(profile, read)
                .map_err(|error| format!("{error:?}"))?;
        }
        self.overlay(&name("library-people"), cx, Workspace::close)
            .await?;
        let library = self.update(cx, |workspace, _, cx| workspace.read(cx).library.clone())?;
        self.update(cx, |_, window, cx| {
            library.update(cx, LibraryView::reload);
            ask_delete(&library, &[id], window, cx)
        })?;
        self.question(&name("ask-profile"), cx).await?;
        let mut grace = Profile::new("Grace");
        grace.header.fields.set_plain("firstName", "Grace");
        let backup = ProfileBackup {
            profile: grace,
            resumes: vec![sample("en", "From another device")],
            letters: Vec::new(),
        };
        let file = to_backup(&[backup], &now_iso());
        self.update(cx, |_, window, cx| {
            library.update(cx, |library, cx| library.import_text(&file, window, cx))
        })?;
        self.question(&name("ask-restore"), cx).await
    }
}
