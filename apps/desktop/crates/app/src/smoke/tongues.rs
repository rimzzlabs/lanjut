//! Pictures of the main screens in one language, for a look at its long words.
//! `tongue-de` is the wide window, `tongue-de-1000` one of that width, and
//! `tongue-de-900x600` one of that size. `-dark` at the end takes the dark
//! theme.

mod cards;
mod code_line;
mod rest;
mod typed;

use lanjut_core::feedback::Account;
use lanjut_core::presets::{self, Field};
use lanjut_core::words::LANGUAGES;

use super::tours::looks;
use super::*;
use crate::create::Start;
use crate::editor::Tab;
use crate::editor::letter::LetterAct;
use crate::feedback::Step;
use crate::profiles::Mode;
use crate::theme::Choice;
use crate::tracker::SheetTab as FormTab;

pub const PICTURES: &str = "tongue-";

impl Smoke {
    pub(super) async fn tongue(&self, part: &str, cx: &mut AsyncApp) -> Check {
        if part.starts_with(looks::PICTURES) {
            return self.tour_looks(part, cx).await;
        }
        if part.starts_with(cards::PICTURES) {
            return self.card_looks(part, cx).await;
        }
        if part.starts_with(rest::PICTURES) {
            return self.rest_looks(part, cx).await;
        }
        if part.starts_with(code_line::PICTURES) {
            return self.line_looks(part, cx).await;
        }
        if part.starts_with(typed::PICTURES) {
            return self.typed_looks(part, cx).await;
        }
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
                    workspace.set_theme(Choice::Dark, window, cx);
                }
            });
        })?;
        if !size.is_empty() {
            let (width, height) = size.split_once('x').unwrap_or((size, ""));
            let width = width.parse().map_err(text)?;
            self.resize_both(width, height.parse().unwrap_or(HEIGHT), cx)
                .await?;
        }
        let name = |screen: &str| format!("t-{part}-{screen}{end}");
        self.tongue_editor(&name, !size.is_empty(), cx).await?;
        self.tongue_pages(&name, cx).await?;
        self.tongue_sheets(&name, cx).await
    }

    async fn tongue_editor(
        &self,
        name: &impl Fn(&str) -> String,
        is_low: bool,
        cx: &mut AsyncApp,
    ) -> Check {
        let editor = self.editor(cx)?;
        let sections = self.update(cx, |_, _, cx| editor.read(cx).resume().sections.clone())?;
        let part_of = |kind: &str| {
            let found = sections.iter().find(|section| section.type_id == kind);
            found.map(|section| Part::Section(section.id.clone()))
        };
        self.draw(&name("editor"), cx).await?;
        if is_low {
            self.act(cx, |editor, _, cx| editor.open_forms(true, cx))?;
        }
        for (screen, tab) in [
            ("layout", Tab::Layout),
            ("styling", Tab::Styling),
            ("document", Tab::Document),
        ] {
            self.with_editor(&editor, &name(screen), cx, |editor, _, cx| {
                editor.show_tab(tab, cx);
            })
            .await?;
            if screen != "layout" {
                self.act(cx, |editor, _, cx| editor.scroll_panel_to_end(cx))?;
                self.draw(&name(&format!("{screen}-end")), cx).await?;
            }
        }
        self.act(cx, |editor, _, cx| editor.show_tab(Tab::Content, cx))?;
        for (screen, part) in [
            ("personal", Some(Part::Personal)),
            ("experience", part_of("experience")),
            ("skills", part_of("skills")),
        ] {
            self.with_editor(&editor, &name(screen), cx, |editor, _, cx| {
                editor.show_part(part, cx);
            })
            .await?;
        }
        self.with_editor(&editor, &name("readiness"), cx, |editor, _, cx| {
            editor.show_part(None, cx);
            editor.open_forms(false, cx);
            editor.show_readiness(true, cx);
        })
        .await?;
        self.act(cx, |editor, _, cx| editor.show_readiness(false, cx))?;
        self.ask_letter(LetterAct::New, cx).await?;
        self.settled(cx).await?;
        if is_low {
            self.act(cx, |editor, _, cx| editor.open_forms(true, cx))?;
        }
        self.draw(&name("letter"), cx).await?;
        self.act(cx, |editor, _, cx| editor.scroll_panel_to_end(cx))?;
        self.draw(&name("letter-end"), cx).await?;
        self.with_editor(&editor, &name("letter-document"), cx, |editor, _, cx| {
            editor.show_tab(Tab::Document, cx);
        })
        .await?;
        self.act(cx, |editor, _, cx| {
            editor.show_tab(Tab::Content, cx);
            editor.open_forms(false, cx);
        })
    }

    async fn tongue_pages(&self, name: &impl Fn(&str) -> String, cx: &mut AsyncApp) -> Check {
        self.overlay(&name("library"), cx, Workspace::close).await?;
        for list in [true, false] {
            self.update(cx, |workspace, window, cx| {
                let library = workspace.read(cx).library.clone();
                library.update(cx, |library, cx| library.set_list(list, window, cx));
            })?;
            if list {
                self.draw(&name("list"), cx).await?;
            }
        }
        type Ask = fn(&mut LibraryView, &Resume, &mut Window, &mut Context<LibraryView>);
        let asks: [(&str, Ask); 3] = [
            ("rename", LibraryView::ask_rename),
            ("download", LibraryView::download),
            ("delete", LibraryView::ask_delete),
        ];
        for (screen, ask) in asks {
            self.overlay(&name(screen), cx, |workspace, window, cx| {
                workspace.library.update(cx, |library, cx| {
                    let resume = library.resumes()[0].clone();
                    ask(library, &resume, window, cx);
                });
            })
            .await?;
            self.update(cx, |_, window, cx| window.close_all_dialogs(cx))?;
        }
        self.overlay(&name("settings"), cx, |workspace, window, cx| {
            workspace.show_settings(true, window, cx);
        })
        .await?;
        self.overlay(&name("people"), cx, |workspace, window, cx| {
            workspace.show_settings(false, window, cx);
            workspace.profile_open = true;
            cx.notify();
        })
        .await?;
        self.overlay(&name("templates"), cx, |workspace, window, cx| {
            workspace.profile_open = false;
            workspace.show_templates(window, cx);
        })
        .await?;
        // Kode and Ketik, with their dashed and dotted rules.
        let looks = presets::of_field(Field::Software);
        for (look, screen) in looks.zip(["template", "template-ketik"]) {
            self.overlay(&name(screen), cx, |workspace, _, cx| {
                workspace.update_templates(cx, |view, cx| view.pick(Some(look), cx));
            })
            .await?;
        }
        self.overlay(&name("tracker"), cx, |workspace, window, cx| {
            workspace.update_templates(cx, |view, cx| view.pick(None, cx));
            workspace.show_tracker(window, cx);
        })
        .await
    }

    async fn tongue_sheets(&self, name: &impl Fn(&str) -> String, cx: &mut AsyncApp) -> Check {
        let form = self.sheet(None, &name("job"), cx).await?;
        for (screen, tab) in [("job-match", FormTab::Match), ("job-notes", FormTab::Notes)] {
            self.update(cx, |_, _, cx| {
                form.update(cx, |form, cx| form.show_tab(tab, cx));
            })?;
            self.draw(&name(screen), cx).await?;
        }
        self.shut(cx)?;
        self.overlay(&name("preferences"), cx, |workspace, window, cx| {
            workspace.close(window, cx);
            workspace.show_sheet(Sheet::Preferences, window, cx);
        })
        .await?;
        self.overlay(&name("profile"), cx, |workspace, window, cx| {
            workspace.show_profile(Mode::New, window, cx);
        })
        .await?;
        self.shut(cx)?;
        for (screen, start) in [("create", Start::Sample), ("import", Start::Import)] {
            self.overlay(&name(screen), cx, |workspace, window, cx| {
                workspace.create(start, None, None, window, cx);
            })
            .await?;
            let sheet = self.create_sheet(cx)?;
            self.update(cx, |_, _, cx| {
                sheet.update(cx, |sheet, cx| sheet.go(true, cx))
            })?;
            self.settled(cx).await?;
            self.draw(&name(&format!("{screen}-content")), cx).await?;
            self.shut(cx)?;
        }
        self.overlay(&name("report-kind"), cx, Workspace::show_feedback)
            .await?;
        for (screen, step) in [("details", Step::Details), ("send", Step::Review)] {
            self.update(cx, |workspace, _, cx| {
                let view = workspace.read(cx).feedback.clone()?;
                view.update(cx, |view, cx| {
                    view.step = step;
                    view.pick_account(Account::Github, cx);
                });
                Some(())
            })?
            .ok_or("no form is open")?;
            self.settled(cx).await?;
            self.draw(&name(&format!("report-{screen}")), cx).await?;
        }
        Ok(())
    }
}
