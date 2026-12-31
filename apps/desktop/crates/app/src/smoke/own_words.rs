//! The texts that the web app does not have, in each language: the note about a
//! save that failed, damaged files, the notes in the corner, the troubles of the
//! feedback form, and a start that fails.

use gpui::{Pixels, SharedString};
use lanjut_core::feedback::{Kind, Outcome};
use lanjut_core::words::{LANGUAGES, set_language};

use super::*;
use crate::copy;
use crate::feedback::{Step, Trouble};
use crate::toast::check::{clear, count};
use crate::toast::{self, Toast};
use crate::ui;

mod codes;

fn troubles() -> [(&'static str, Trouble); 6] {
    let wait = Some(Duration::from_secs(600));
    [
        ("too-large", Trouble::TooLarge),
        ("on-its-way", Trouble::Answer(Outcome::InProgress { wait })),
        ("limit", Trouble::Answer(Outcome::RateLimited { wait })),
        ("unconfirmed", Trouble::Answer(Outcome::Unconfirmed)),
        ("no-answer", Trouble::Answer(Outcome::NoAnswer)),
        ("refused", Trouble::Answer(Outcome::Refused { status: 400 })),
    ]
}

fn notes() -> [(&'static str, Toast); 4] {
    let error = || "Access is denied. (os error 5)".to_owned();
    [
        (
            "done",
            toast::success(copy::export::done("Ada Lovelace – Product Engineer.pdf"))
                .action(copy::export::SHOW, |_, _| {}),
        ),
        ("failed", toast::error(error()).title(copy::export::FAILED)),
        ("one", toast::warning(copy::profiles::refused(1))),
        ("several", toast::warning(copy::profiles::refused(3))),
    ]
}

impl Smoke {
    /// Draws what is on the screen once in each language.
    async fn in_each(&self, name: &str, cx: &mut AsyncApp) -> Check {
        for language in LANGUAGES {
            set_language(language);
            self.draw(&format!("own-{name}-{language}"), cx).await?;
        }
        set_language(LANGUAGES[0]);
        Ok(())
    }

    pub(super) async fn own_words(&self, cx: &mut AsyncApp) -> Check {
        self.whole_emails(cx)?;
        self.damaged_words(cx).await?;
        self.open_sample(cx).await?;
        self.language_codes(cx).await?;
        self.failed_words(cx).await?;
        self.note_words(cx).await?;
        self.trouble_words(cx).await?;
        self.start_words(cx).await
    }

    /// "E-Mail" never breaks at its hyphen, at any width, and what holds it has
    /// no width of its own.
    fn whole_emails(&self, cx: &mut AsyncApp) -> Check {
        for language in LANGUAGES {
            set_language(language);
            let texts = [
                copy::editor::readiness::check(lanjut_core::readiness::Check::Email),
                copy::editor::styling::LABELS_EMPTY.to_string(),
                copy::editor::styling::LABELS_EMAIL_WARNING.to_string(),
                copy::export::PDF_HINT.to_string(),
            ];
            for text in texts {
                let held = ui::email::whole(text.clone());
                let (plain, _) = self.lines_of(text.clone().into(), None, cx)?;
                let (wide, _) = self.lines_of(held.clone(), None, cx)?;
                ensure(
                    f32::from(plain - wide).abs() < 0.01,
                    &format!("{text:?} is {plain} wide, and {wide} as whole words"),
                )?;
                let (mut could, mut does) = (false, false);
                for width in 36..400 {
                    let breaks_in = |text: SharedString, cx: &mut AsyncApp| {
                        let (_, breaks) = self.lines_of(text.clone(), Some(width), cx)?;
                        // What comes after the break, with no joiner before it.
                        let mut rests = breaks.iter().map(|at| text.split_at(*at));
                        Check::Ok(rests.any(|(line, rest)| {
                            let line = line.trim_end_matches('\u{2060}').to_lowercase();
                            let rest = rest.trim_start_matches('\u{2060}').to_lowercase();
                            line.ends_with("e-") && rest.starts_with("mail")
                        }))
                    };
                    could |= breaks_in(text.clone().into(), cx)?;
                    does |= breaks_in(held.clone(), cx)?;
                }
                let hyphen = text.to_lowercase().contains("e-mail");
                ensure(
                    could == hyphen && !does,
                    &format!("{language}, {text:?}: breaks {could}, and held {does}"),
                )?;
            }
        }
        set_language(LANGUAGES[0]);
        Ok(())
    }

    /// The width of a text, and the places where its lines break.
    fn lines_of(
        &self,
        text: SharedString,
        width: Option<u16>,
        cx: &mut AsyncApp,
    ) -> Check<(Pixels, Vec<usize>)> {
        let lines = self.update(cx, |_, window, _| {
            let run = window.text_style().to_run(text.len());
            let system = window.text_system();
            system.shape_text(
                text,
                px(14.0),
                &[run],
                width.map(|width| px(width.into())),
                None,
            )
        })?;
        let lines = lines.map_err(super::text)?;
        let line = lines.first().ok_or("a text has no line")?;
        let breaks = line.wrap_boundaries().iter();
        let breaks = breaks.map(|at| line.runs()[at.run_ix].glyphs[at.glyph_ix].index);
        Ok((line.width(), breaks.collect()))
    }

    async fn damaged_words(&self, cx: &mut AsyncApp) -> Check {
        let store = Store::open(&self.folder).map_err(text)?;
        let damaged = store.resume_path("damaged");
        std::fs::write(&damaged, "{ not json").map_err(text)?;
        let library = self.update(cx, |workspace, _, cx| workspace.read(cx).library.clone())?;
        // The reason is a text of the moment it was read.
        for language in LANGUAGES {
            set_language(language);
            self.update(cx, |_, _, cx| library.update(cx, LibraryView::reload))?;
            self.draw(&format!("own-damaged-{language}"), cx).await?;
        }
        set_language(LANGUAGES[0]);
        std::fs::remove_file(damaged).map_err(text)?;
        self.update(cx, |_, _, cx| library.update(cx, LibraryView::reload))
    }

    async fn failed_words(&self, cx: &mut AsyncApp) -> Check {
        let id = self.open_id(cx)?;
        let held = self.hold(&id)?;
        self.write_name("Unsaved", cx).await?;
        let saved = self.act(cx, |editor, _, cx| editor.save(cx))?;
        ensure(!saved, "a save landed in a file that is held")?;
        let show = |open: bool, cx: &mut AsyncApp| {
            self.update(cx, |workspace, _, cx| {
                workspace.update(cx, |workspace, cx| {
                    workspace.unsaved_open = open;
                    cx.notify();
                });
            })
        };
        show(true, cx)?;
        cx.background_executor().timer(ANIMATION).await;
        self.in_each("not-saved", cx).await?;
        show(false, cx)?;
        drop(held);
        let saved = self.act(cx, |editor, _, cx| editor.save(cx))?;
        ensure(saved, "the work was not saved in the end")
    }

    async fn note_words(&self, cx: &mut AsyncApp) -> Check {
        for language in LANGUAGES {
            set_language(language);
            for (name, note) in notes() {
                self.update(cx, |_, window, cx| {
                    clear(window, cx);
                    toast::show(note, window, cx);
                })?;
                cx.background_executor().timer(ANIMATION).await;
                self.draw(&format!("own-note-{name}-{language}"), cx)
                    .await?;
                ensure(
                    self.update(cx, |_, _, cx| count(cx))? == 1,
                    &format!("the note {name} did not show"),
                )?;
            }
        }
        set_language(LANGUAGES[0]);
        self.update(cx, |_, window, cx| clear(window, cx))
    }

    async fn trouble_words(&self, cx: &mut AsyncApp) -> Check {
        self.update(cx, |workspace, window, cx| {
            workspace.update(cx, |workspace, cx| workspace.show_feedback(window, cx));
        })?;
        self.draw("own-form", cx).await?;
        let view = self
            .update(cx, |workspace, _, cx| workspace.read(cx).feedback.clone())?
            .ok_or("the feedback form did not open")?;
        self.update(cx, |_, window, cx| {
            view.update(cx, |view, cx| {
                view.pick_kind(Kind::Bug, window, cx);
                view.include_details(false, cx);
                view.step = Step::Review;
                cx.notify();
            });
        })?;
        for (name, trouble) in troubles() {
            self.update(cx, |_, _, cx| {
                view.update(cx, |view, cx| {
                    view.trouble = Some(trouble);
                    cx.notify();
                });
            })?;
            self.in_each(name, cx).await?;
        }
        self.update(cx, |workspace, window, cx| {
            workspace.update(cx, |workspace, cx| workspace.close_feedback(window, cx));
        })?;
        self.settled(cx).await
    }

    /// Last, because it takes the place of the whole window.
    async fn start_words(&self, cx: &mut AsyncApp) -> Check {
        let file = self.folder.join("a-file");
        std::fs::write(&file, "").map_err(text)?;
        self.update(cx, |_, window, cx| {
            splash::start_in(file.join("data"), window, cx)
        })?;
        self.rest(cx).await?;
        for language in LANGUAGES {
            set_language(language);
            self.update(cx, |_, window, cx| {
                window.refresh();
                window.draw(cx).clear(cx);
            })?;
            self.picture(&format!("own-start-{language}"), cx)?;
        }
        set_language(LANGUAGES[0]);
        Ok(())
    }
}
