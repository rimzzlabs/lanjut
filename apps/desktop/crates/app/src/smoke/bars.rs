//! The buttons in the bars are about as wide in each language as in English.

use std::collections::BTreeMap;

use gpui::{IntoElement as _, ParentElement as _, Styled as _, div};
use lanjut_core::application::Stage;
use lanjut_core::feedback::Account;
use lanjut_core::presets::{self, Field};
use lanjut_core::words::{LANGUAGES, Value, set_language};

use super::*;
use crate::bar::{self, Says, Seen, short, widest};
use crate::editor::code::Developer;
use crate::editor::letter::LetterAct;
use crate::feedback::Step;
use crate::library_view::card_facts::{CardFacts, width_of};
use crate::tracker::{WIDER, filter_says};
use crate::ui::Look;

/// The room for a pixel that the text or the box rounds up to.
const ROUND: f32 = 1.0;
/// Between `NARROWEST` and the width that shows the forms beside the page.
const NARROW: i32 = 1016;

/// The filter of the tracker at each stage, in the order of `Stage::ALL`.
const STAGE_SCREENS: [&str; Stage::ALL.len()] = [
    "stage-saved",
    "stage-applied",
    "stage-interview",
    "stage-offer",
    "stage-rejected",
];

/// Each word of a button that is not on a screen below, with its icon.
const WORDS: [(&str, &str); 45] = [
    ("editor.saveStatus.failed", "warning"),
    ("editor.chrome.edit", "pencil-simple"),
    ("forms.common.cancel", "x"),
    ("forms.common.save", "floppy-disk"),
    ("forms.common.back", "caret-left"),
    ("forms.common.next", "caret-right"),
    ("forms.create.submit", "plus"),
    ("platform.grid.delete", ""),
    ("platform.templates.use", "arrow-right"),
    ("platform.templates.applyTo", "arrow-right"),
    ("platform.grid.open", "arrow-right"),
    ("conflict.keepOther", ""),
    ("conflict.saveCopy", ""),
    ("conflict.restore", ""),
    ("conflict.close", ""),
    ("editor.leave.close.stay", ""),
    ("editor.leave.close.drop", ""),
    ("editor.leave.close.save", ""),
    ("editor.leave.close.leave", ""),
    ("editor.leave.switch.stay", ""),
    ("editor.leave.switch.drop", ""),
    ("editor.leave.switch.save", ""),
    ("editor.leave.switch.leave", ""),
    ("editor.code.discardCancel", ""),
    ("editor.code.discardConfirm", ""),
    ("editor.paste.import", ""),
    ("editor.paste.replace", ""),
    ("editor.paste.createNew", ""),
    ("editor.leftovers.close", ""),
    ("editor.leftovers.dismiss", ""),
    ("letter.placeholders.back", ""),
    ("letter.placeholders.download", ""),
    ("profile.sameName.change", ""),
    ("profile.sameName.save", ""),
    ("profile.create", ""),
    ("profile.deleteTitle", "trash"),
    ("profile.delete.action", ""),
    ("profile.export.download", "download-simple"),
    ("profile.restore.confirm", ""),
    // The words that the screens show too.
    ("letter.menu.add", "envelope-simple"),
    ("platform.navbar.starOnGithub", "github-mark"),
    ("platform.library.view", "sliders-horizontal"),
    ("platform.toolbar.newResume", "plus"),
    ("platform.templates.back", "arrow-left"),
    ("tracker.newApplication", "plus"),
];

type Widths = BTreeMap<String, f32>;

/// The table of the report: each word and its width.
struct Row {
    language: &'static str,
    id: String,
    width: f32,
    english: f32,
}

impl Smoke {
    fn widths(&self, screen: &str, cx: &mut AsyncApp) -> Check<Widths> {
        self.update(cx, |_, _, cx| {
            let seen = std::mem::take(&mut cx.global_mut::<Seen>().0);
            let named = seen.into_iter();
            named
                .map(|(id, place)| (format!("{screen}: {id}"), place.size.width.into()))
                .collect()
        })
    }

    async fn look(
        &self,
        (screen, language): (&str, &str),
        all: &mut Widths,
        cx: &mut AsyncApp,
    ) -> Check {
        self.point(700.0, 400.0, cx).await?;
        self.still(cx).await?;
        self.update(cx, |_, window, cx| {
            cx.set_global(Seen::default());
            window.refresh();
        })?;
        self.draw(&format!("bar-{screen}-{language}"), cx).await?;
        all.extend(self.widths(screen, cx)?);
        Ok(())
    }

    fn page(
        &self,
        show: fn(&mut Workspace, &mut Window, &mut Context<Workspace>),
        cx: &mut AsyncApp,
    ) -> Check {
        self.update(cx, |workspace, window, cx| {
            workspace.update(cx, |workspace, cx| show(workspace, window, cx));
        })
    }

    /// Every word of a dialog in one, because most of them need work that is
    /// not saved, or another window.
    fn board(&self, cx: &mut AsyncApp) -> Check {
        self.update(cx, |_, window, cx| {
            window.open_dialog(cx, |dialog, _, cx| {
                let buttons = WORDS.iter().map(|&(key, icon)| {
                    let values: [Value; 3] =
                        [("name", &"Ketat"), ("title", &"Mine"), ("count", &2)];
                    let says = Says::fill(key, &values);
                    match icon {
                        "" => bar::plain(key, Look::Outline, says, cx).into_any_element(),
                        icon => bar::labeled(key, Look::Outline, icon, says, cx).into_any_element(),
                    }
                });
                let buttons: Vec<_> = buttons.collect();
                let rows = div().flex().flex_wrap().gap(px(8.0)).children(buttons);
                dialog.w(px(900.0)).child(rows)
            });
        })
    }

    async fn screens(&self, language: &str, cx: &mut AsyncApp) -> Check<Widths> {
        let mut all = Widths::new();
        self.page(Workspace::close, cx)?;
        self.look(("library", language), &mut all, cx).await?;
        self.page(Workspace::show_tracker, cx)?;
        self.look(("tracker", language), &mut all, cx).await?;
        for (stage, screen) in Stage::ALL.into_iter().zip(STAGE_SCREENS) {
            self.filter(Some(stage), cx)?;
            self.look((screen, language), &mut all, cx).await?;
        }
        self.filter(None, cx)?;
        self.page(Workspace::show_templates, cx)?;
        let view = self.templates(cx)?;
        let preset = presets::of_field(Field::Software).next();
        self.update(cx, |_, _, cx| {
            view.update(cx, |view, cx| view.pick(preset, cx));
        })?;
        self.look(("template", language), &mut all, cx).await?;
        self.update(cx, |_, _, cx| {
            view.update(cx, |view, cx| view.pick(None, cx));
        })?;
        self.page(Workspace::close, cx)?;
        self.reports_foot(language, &mut all, cx).await?;
        self.board(cx)?;
        cx.background_executor().timer(ANIMATION).await;
        self.look(("dialogs", language), &mut all, cx).await?;
        self.update(cx, |_, window, cx| window.close_all_dialogs(cx))?;
        cx.background_executor().timer(ANIMATION).await;

        let resumes = self.update(cx, |workspace, _, cx| {
            workspace.read(cx).library.read(cx).resumes()
        })?;
        self.go_to(&resumes[0].id, cx)?;
        self.look(("editor", language), &mut all, cx).await?;
        self.go_to(&resumes[1].id, cx)?;
        self.look(("resume", language), &mut all, cx).await?;
        let letters = self.letters_now()?;
        let letter = letters.first().ok_or("there is no letter")?.id.clone();
        self.ask_letter(LetterAct::Show(letter), cx).await?;
        self.look(("letter", language), &mut all, cx).await?;
        self.ask_letter(LetterAct::Resume, cx).await?;
        self.go_to(&resumes[0].id, cx)?;
        self.resize(NARROW, cx).await?;
        self.look(("narrow", language), &mut all, cx).await?;
        self.resize(WIDTH, cx).await?;
        Ok(all)
    }

    fn filter(&self, stage: Option<Stage>, cx: &mut AsyncApp) -> Check {
        self.update(cx, |workspace, _, cx| {
            let view = workspace.read(cx).tracker.clone()?;
            view.update(cx, |view, cx| {
                view.stage = stage;
                cx.notify();
            });
            Some(())
        })?
        .ok_or_else(|| "there is no tracker".into())
    }

    /// The foot of the feedback form at each step.
    async fn reports_foot(&self, language: &str, all: &mut Widths, cx: &mut AsyncApp) -> Check {
        self.update(cx, |workspace, window, cx| {
            workspace.update(cx, |workspace, cx| workspace.show_feedback(window, cx));
        })?;
        let steps = [
            ("report-kind", Step::Kind, Account::None),
            ("report-details", Step::Details, Account::None),
            ("report-send", Step::Review, Account::None),
            ("report-github", Step::Review, Account::Github),
        ];
        for (screen, step, account) in steps {
            self.update(cx, |workspace, _, cx| {
                let view = workspace.read(cx).feedback.clone()?;
                view.update(cx, |view, cx| {
                    view.step = step;
                    view.pick_account(account, cx);
                });
                Some(())
            })?
            .ok_or("no form is open")?;
            self.look((screen, language), all, cx).await?;
        }
        self.update(cx, |workspace, window, cx| {
            workspace.update(cx, |workspace, cx| workspace.close_feedback(window, cx));
        })?;
        self.still(cx).await
    }

    pub(super) async fn bar_widths(&self, cx: &mut AsyncApp) -> Check {
        for (key, ..) in short::all() {
            let on_board = WORDS.iter().any(|(known, _)| *known == key);
            let on_screen = ["platform.sidebar.", "editor.code.mode", "feedback."];
            let on_screen = on_screen.iter().any(|start| key.starts_with(start));
            let on_screen = on_screen
                || [
                    "letter.title",
                    "letter.menu.resume",
                    "editor.chrome.tabLayout",
                ]
                .contains(&key);
            ensure(on_board || on_screen, &format!("nothing measures {key}"))?;
        }
        self.update(cx, |_, _, cx| {
            cx.set_global(Seen::default());
            let mut developer = Developer::of(cx);
            developer.enabled = true;
            cx.set_global(developer);
        })?;
        // One résumé keeps none, and the other has a letter without a name.
        let resumes = self.update(cx, |workspace, _, cx| {
            workspace.read(cx).library.read(cx).resumes()
        })?;
        self.go_to(&resumes[1].id, cx)?;
        self.still(cx).await?;
        self.ask_letter(LetterAct::New, cx).await?;

        let mut english = Widths::new();
        let mut rows = Vec::new();
        for language in LANGUAGES {
            self.update(cx, |workspace, window, cx| {
                workspace.update(cx, |workspace, cx| {
                    workspace.pick_language(language, window, cx);
                });
            })?;
            let widths = self.screens(language, cx).await?;
            if language == LANGUAGES[0] {
                english = widths;
                continue;
            }
            ensure(
                widths.keys().eq(english.keys()),
                &format!("{language}: the bars hold other buttons than in English"),
            )?;
            rows.extend(widths.into_iter().map(|(id, width)| Row {
                language,
                english: english[&id],
                id,
                width,
            }));
        }
        set_language(LANGUAGES[0]);
        ensure(
            english.len() > WORDS.len() + 12,
            "too few buttons were seen",
        )?;
        // The filter goes by its widest choice, and has a little more room.
        let filter = self.update(cx, |_, window, _| {
            filter_says(None).english(14.0, window) + 40.0
        })?;
        let mut wide = Vec::new();
        for row in &mut rows {
            let mut limit = widest(row.english);
            if row.id.ends_with(": stage") {
                row.english = filter;
                limit = widest(filter) + WIDER;
            }
            let line = format!(
                "{} {}: {:.0} px, in English {:.0}, at most {limit:.0}",
                row.language, row.id, row.width, row.english
            );
            println!("{line}");
            let key = match row.id.as_str() {
                "report-kind: cancel" => Some("feedback.cancel"),
                "narrow: edit-forms" => Some("editor.chrome.edit"),
                id => id.strip_prefix("dialogs: "),
            };
            if key.is_some_and(|key| bar::is_whole(key, row.language)) {
                continue;
            }
            if row.width > limit + ROUND {
                wide.push(line);
            }
        }
        self.whole_words(cx)?;
        self.card_lines(cx)?;
        ensure(wide.is_empty(), &format!("too wide:\n{}", wide.join("\n")))
    }

    /// The line under a card at the widths of the German pictures, in the font
    /// of the app: it stays inside its card, and says everything.
    fn card_lines(&self, cx: &mut AsyncApp) -> Check {
        let whens = [600.0, 86_400.0 * 45.0];
        for language in LANGUAGES {
            set_language(language);
            for (room, when) in [240.0, 190.0]
                .into_iter()
                .flat_map(|room| whens.map(|seconds| (room, lanjut_core::moments::ago(seconds))))
            {
                let whole = crate::copy::library::facts("Klasik", 1, &when);
                let (lines, widest) = self.update(cx, |_, window, _| {
                    let lines = CardFacts::default().lines("a", whole.clone(), room, window);
                    let widths = lines.iter().map(|line| width_of(line, window));
                    (lines.clone(), widths.fold(0.0, f32::max))
                })?;
                println!("card {language} {room}: {}", lines.join(" | "));
                ensure(
                    lines.join(" ").replace('\u{a0}', " ") == whole.replace('\u{a0}', " ")
                        && widest <= room,
                    &format!("{language}: the line of a card is {widest} wide in {room}"),
                )?;
                let is_long = language == "de" && lines.len() < 2;
                ensure(!is_long, "the German line has to wrap")?;
            }
        }
        set_language(LANGUAGES[0]);
        Ok(())
    }

    /// Every button shows a whole word. Prints the shorter ones for a check by
    /// a native speaker.
    fn whole_words(&self, cx: &mut AsyncApp) -> Check {
        let board = WORDS.iter().map(|&(key, icon)| {
            let beside = if icon.is_empty() {
                bar::PLAIN
            } else {
                bar::LABELED
            };
            (key, beside, 14.0)
        });
        let others = [
            ("platform.sidebar.workspace", 0.0, 14.0),
            ("editor.code.modeForm", 20.0, 12.0),
            ("editor.code.modeCode", 20.0, 12.0),
            ("feedback.cancel", 20.0, 14.0),
            ("feedback.back", 40.0, 14.0),
            ("feedback.next", bar::ICON, 14.0),
            ("feedback.send", bar::ICON, 14.0),
            ("feedback.openGitHub", bar::ICON, 14.0),
        ];
        let words: Vec<_> = board.chain(others).collect();
        let mut cut = Vec::new();
        for language in LANGUAGES {
            set_language(language);
            for &(key, beside, size) in &words {
                let values: [Value; 3] = [("name", &"Ketat"), ("title", &"Mine"), ("count", &2)];
                let says = Says::fill(key, &values);
                let is_cut = self.update(cx, |_, window, _| says.room(beside, size, window).1)?;
                if is_cut {
                    cut.push(format!("{language} {key}: {}", says.shown));
                }
                if says.shown != says.full {
                    println!("SHORT {language} {key}: {} -> {}", says.full, says.shown);
                }
            }
            for stage in std::iter::once(None).chain(Stage::ALL.map(Some)) {
                let says = filter_says(stage);
                if self.update(cx, |_, window, _| says.room(40.0, 14.0, window).1)? {
                    cut.push(format!("{language} filter: {}", says.shown));
                }
            }
        }
        set_language(LANGUAGES[0]);
        ensure(cut.is_empty(), &format!("cut:\n{}", cut.join("\n")))
    }
}
