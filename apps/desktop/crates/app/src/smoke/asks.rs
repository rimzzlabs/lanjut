//! The dialogs about work that can get lost show the whole words of the web in
//! each language, and all of their buttons stay inside, also in the smallest
//! window. The rows with "Save" in the forms are here too.

use std::collections::HashMap;
use std::rc::Rc;

use gpui::Bounds;
use lanjut_core::backup::Profile;
use lanjut_core::backup_write::to_backup;
use lanjut_core::code_edit::CodeFormat;
use lanjut_core::model::now_iso;
use lanjut_core::words::{LANGUAGES, set_language};

use super::*;
use crate::bar::{self, Says, Seen};
use crate::conflict::{self, Choice, Kind};
use crate::copy::{conflict as versions, leave};
use crate::editor::code::Developer;
use crate::editor::letter::{DocumentKind, LetterAct};
use crate::leave::Leaving;
use crate::profiles::{Mode, ask_delete, ask_export};
use crate::word::Word::{self, Key};

/// The usual window, and the smallest one with its frame.
const SIZES: [(&str, i32, i32); 2] = [("wide", WIDTH, HEIGHT), ("small", 916, 608)];
/// The room for a pixel that the text or the box rounds up to.
const ROUND: f32 = 1.0;

/// The id of a button and its word.
type Button = (&'static str, Word);

const DELETE: [Button; 2] = [
    ("cancel", Key("forms.common.cancel")),
    ("delete", Key("platform.grid.delete")),
];
const NAME: [Button; 2] = [
    ("cancel", Key("forms.common.cancel")),
    ("confirm", Key("forms.common.save")),
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Foot {
    /// Every button shows the whole word.
    Question,
    /// A form, where each button has an icon.
    Form,
    /// The button that goes on can show a shorter word.
    Short,
}

fn edge(place: &Bounds<gpui::Pixels>) -> [f32; 4] {
    let (from, to) = (place.origin, place.bottom_right());
    [from.x, from.y, to.x, to.y].map(f32::from)
}

impl Smoke {
    /// Goes through the open dialog in each language and both windows, and then
    /// closes it.
    async fn in_all(&self, name: &str, kind: Foot, buttons: &[Button], cx: &mut AsyncApp) -> Check {
        cx.background_executor().timer(ANIMATION).await;
        ensure(self.asks(cx)?, &format!("{name} did not open"))?;
        for (size, width, height) in SIZES {
            self.resize_both(width, height, cx).await?;
            for language in LANGUAGES {
                set_language(language);
                self.update(cx, |_, _, cx| cx.set_global(Seen::default()))?;
                let shown = format!("ask-{name}-{size}-{language}");
                self.draw(&shown, cx).await?;
                let buttons = buttons.iter().map(|&(id, word)| {
                    let says = match word {
                        Key(key) => Says::fill(key, &[("count", &1)]),
                        own => own.into(),
                    };
                    (id, says)
                });
                self.foot_fits(&shown, kind, buttons, cx)?;
            }
        }
        set_language(LANGUAGES[0]);
        self.resize_both(WIDTH, HEIGHT, cx).await?;
        self.update(cx, |_, window, cx| window.close_all_dialogs(cx))?;
        cx.background_executor().timer(ANIMATION).await;
        self.still(cx).await
    }

    fn foot_fits(
        &self,
        name: &str,
        kind: Foot,
        buttons: impl IntoIterator<Item = (&'static str, Says)>,
        cx: &mut AsyncApp,
    ) -> Check {
        let (seen, high) = self.update(cx, |_, window, cx| {
            let seen = std::mem::take(&mut cx.global_mut::<Seen>().0);
            (seen, f32::from(window.viewport_size().height))
        })?;
        let seen: HashMap<_, _> = seen
            .iter()
            .map(|(id, at)| (id.as_str(), edge(at)))
            .collect();
        let foot = seen.get("foot").ok_or(format!("{name} has no foot"))?;
        ensure(
            foot[1] >= 0.0 && foot[3] <= high + ROUND,
            &format!("{name}: the foot is not in the window"),
        )?;
        let mut places: Vec<[f32; 4]> = Vec::new();
        for (id, says) in buttons {
            let at = *seen.get(id).ok_or(format!("{name}: there is no {id}"))?;
            ensure(
                kind == Foot::Short || says.shown == says.full,
                &format!("{name}: {:?} is not the whole word", says.shown),
            )?;
            let beside = match kind {
                Foot::Form => bar::LABELED,
                _ => bar::PLAIN,
            };
            let (needs, is_cut) = self.update(cx, |_, window, _| {
                let (_, is_cut) = says.room(beside, 14.0, window);
                (says.width(14.0, window) + beside, is_cut)
            })?;
            ensure(
                !is_cut && at[2] - at[0] + ROUND >= needs,
                &format!("{name}: {:?} is cut", says.shown),
            )?;
            let is_inside = at[0] + ROUND >= foot[0]
                && at[1] + ROUND >= foot[1]
                && at[2] <= foot[2] + ROUND
                && at[3] <= foot[3] + ROUND;
            ensure(is_inside, &format!("{name}: {:?} is outside", says.shown))?;
            let is_free = places.iter().all(|other| {
                at[0] >= other[2] || other[0] >= at[2] || at[1] >= other[3] || other[1] >= at[3]
            });
            ensure(is_free, &format!("{name}: {:?} covers another", says.shown))?;
            places.push(at);
        }
        if places.iter().any(|at| (at[1] - places[0][1]).abs() > 1.0) {
            println!("WRAPS {name}");
        }
        Ok(())
    }

    pub(super) async fn whole_asks(&self, cx: &mut AsyncApp) -> Check {
        self.open_sample(cx).await?;
        self.conflicts_in_all(cx).await?;
        self.leaves_in_all(cx).await?;
        self.code_in_all(cx).await
    }

    pub(super) async fn more_asks(&self, cx: &mut AsyncApp) -> Check {
        self.open_sample(cx).await?;
        self.names_in_all(cx).await?;
        self.letters_in_all(cx).await?;
        self.report_in_all(cx).await?;
        self.profiles_in_all(cx).await
    }

    async fn conflicts_in_all(&self, cx: &mut AsyncApp) -> Check {
        let changed = [versions::SAVE_COPY, versions::KEEP_OTHER];
        let deleted = [versions::CLOSE, versions::RESTORE];
        for (name, kind, words) in [
            ("conflict", Kind::Changed, changed),
            ("conflict-deleted", Kind::Deleted, deleted),
        ] {
            self.update(cx, |_, window, cx| {
                let choices = words.map(|label| Choice {
                    label,
                    act: Rc::new(|_, _| {}),
                });
                conflict::ask(kind, "resume", choices, window, cx);
            })?;
            let buttons = words.map(|word| match word {
                Key(id) | Word::Own(id) | Word::Ours([id, ..]) => (id, word),
            });
            self.in_all(name, Foot::Question, &buttons, cx).await?;
        }
        Ok(())
    }

    fn leaves(&self, leaving: Leaving, cx: &mut AsyncApp) -> Check {
        self.update(cx, |workspace, window, cx| {
            workspace.update(cx, |workspace, cx| {
                workspace.ask_to_leave(leaving, DocumentKind::Resume, window, cx, |_, _, _| {});
            });
        })
    }

    async fn leaves_in_all(&self, cx: &mut AsyncApp) -> Check {
        // Nothing waits any more, so the dialog only offers to go on.
        self.leaves(Leaving::Close, cx)?;
        let saved = [
            ("stay", Key("editor.leave.close.stay")),
            ("save", Key("editor.leave.close.leave")),
        ];
        self.in_all("leave-saved", Foot::Question, &saved, cx)
            .await?;

        let id = self.open_id(cx)?;
        let held = self.hold(&id)?;
        self.write_name("Unsaved", cx).await?;
        self.leaves(Leaving::Close, cx)?;
        let close = [
            ("stay", Key("editor.leave.close.stay")),
            ("drop", Key("editor.leave.close.drop")),
            ("save", Key("editor.leave.close.save")),
        ];
        self.in_all("leave", Foot::Question, &close, cx).await?;
        self.leaves(Leaving::Switch, cx)?;
        let switch = [
            ("stay", Key("editor.leave.switch.stay")),
            ("drop", Key("editor.leave.switch.drop")),
            ("save", Key("editor.leave.switch.save")),
        ];
        self.in_all("leave-switch", Foot::Question, &switch, cx)
            .await?;
        self.leaves(Leaving::Window, cx)?;
        let words = leave::words(Leaving::Window);
        let window = [
            ("stay", words.stay),
            ("drop", words.drop),
            ("save", words.save),
        ];
        self.in_all("leave-window", Foot::Question, &window, cx)
            .await?;
        drop(held);
        let saved = self.act(cx, |editor, _, cx| editor.save(cx))?;
        ensure(saved, "the work was not saved in the end")
    }

    async fn names_in_all(&self, cx: &mut AsyncApp) -> Check {
        let resume = self.act(cx, |editor, _, _| editor.resume().clone())?;
        let library = self.update(cx, |workspace, _, cx| workspace.read(cx).library.clone())?;
        self.update(cx, |_, window, cx| {
            library.update(cx, |library, cx| library.ask_delete(&resume, window, cx));
        })?;
        self.in_all("delete", Foot::Question, &DELETE, cx).await?;
        self.update(cx, |_, window, cx| {
            library.update(cx, |library, cx| library.ask_rename(&resume, window, cx));
        })?;
        self.in_all("rename", Foot::Form, &NAME, cx).await?;
        self.act(cx, |editor, window, cx| {
            editor.ask_section_name(None, window, cx);
        })?;
        self.in_all("section", Foot::Form, &NAME, cx).await?;
        self.act(cx, |editor, window, cx| {
            editor.ask_paste(window, cx);
        })?;
        let paste = [
            ("replace", Key("editor.paste.replace")),
            ("create", Key("editor.paste.createNew")),
        ];
        self.in_all("paste", Foot::Question, &paste, cx).await?;
        self.act(cx, |editor, window, cx| editor.show_leftovers(window, cx))?;
        let leftovers = [
            ("close-leftovers", Key("editor.leftovers.close")),
            ("dismiss-leftovers", Key("editor.leftovers.dismiss")),
        ];
        self.in_all("leftovers", Foot::Question, &leftovers, cx)
            .await
    }

    async fn letters_in_all(&self, cx: &mut AsyncApp) -> Check {
        self.ask_letter(LetterAct::New, cx).await?;
        let id = self.letter_now(cx)?.id;
        self.act(cx, |editor, window, cx| editor.download_letter(window, cx))?;
        let placeholders = [
            ("back", Key("letter.placeholders.back")),
            ("anyway", Key("letter.placeholders.download")),
        ];
        self.in_all("placeholders", Foot::Question, &placeholders, cx)
            .await?;
        self.ask_letter(LetterAct::Delete(id.clone()), cx).await?;
        self.in_all("delete-letter", Foot::Question, &DELETE, cx)
            .await?;
        self.ask_letter(LetterAct::Rename(id), cx).await?;
        let name = [
            ("cancel", Key("forms.common.cancel")),
            ("save-name", Key("forms.common.save")),
        ];
        self.in_all("rename-letter", Foot::Form, &name, cx).await?;
        self.ask_letter(LetterAct::Resume, cx).await
    }

    async fn profiles_in_all(&self, cx: &mut AsyncApp) -> Check {
        // A saved profile takes the place of the guest, and a delete needs
        // another one to give the résumés to.
        let store = Store::open(&self.folder).map_err(text)?;
        let [_, zoe] = ["Alan", "Zoe"].map(|name| {
            let mut profile = Profile::new(name);
            profile.header.fields.set_plain("firstName", name);
            let saved = store.save_profile(&profile, None);
            saved.map(|_| profile).map_err(|error| format!("{error:?}"))
        });
        let zoe = zoe?;
        let library = self.update(cx, |workspace, _, cx| workspace.read(cx).library.clone())?;
        self.update(cx, |_, window, cx| {
            library.update(cx, LibraryView::reload);
            ask_delete(&library, std::slice::from_ref(&zoe.id), window, cx)
        })?;
        let delete = [
            ("cancel", Key("forms.common.cancel")),
            ("delete", Key("profile.delete.action")),
        ];
        self.in_all("delete-profile", Foot::Question, &delete, cx)
            .await?;

        let mut grace = Profile::new("Grace");
        grace.header.fields.set_plain("firstName", "Grace");
        let backup = lanjut_core::backup::ProfileBackup {
            profile: grace,
            resumes: vec![sample("en", "From another device")],
            letters: Vec::new(),
        };
        let file = to_backup(&[backup], &now_iso());
        self.update(cx, |_, window, cx| {
            library.update(cx, |library, cx| library.import_text(&file, window, cx))
        })?;
        let restore = [
            ("cancel", Key("forms.common.cancel")),
            ("restore", Key("profile.restore.confirm")),
        ];
        self.in_all("restore", Foot::Question, &restore, cx).await?;

        let form = self.profile_form(Mode::New, "ask-profile", cx).await?;
        let fields = self.update(cx, |_, _, cx| form.read(cx).fields.clone())?;
        self.type_text(&fields, "Zoe", cx)?;
        self.still(cx).await?;
        self.update(cx, |_, window, cx| {
            form.update(cx, |form, cx| form.submit(window, cx));
        })?;
        let same = [
            ("change-name", Key("profile.sameName.change")),
            ("save-anyway", Key("profile.sameName.save")),
        ];
        self.in_all("same-name", Foot::Question, &same, cx).await?;
        self.close_all(cx)?;
        self.still(cx).await?;

        self.update(cx, |_, window, cx| {
            ask_export(&library, vec![zoe.id.clone()], window, cx);
        })?;
        let export = [
            ("cancel", Key("forms.common.cancel")),
            ("export", Key("profile.export.download")),
        ];
        self.in_all("export", Foot::Short, &export, cx).await
    }

    /// The feedback form is no dialog, and starts with "Cancel".
    async fn report_in_all(&self, cx: &mut AsyncApp) -> Check {
        self.update(cx, |workspace, window, cx| {
            workspace.update(cx, |workspace, cx| workspace.show_feedback(window, cx));
        })?;
        for (size, width, height) in SIZES {
            self.resize_both(width, height, cx).await?;
            for language in LANGUAGES {
                set_language(language);
                self.update(cx, |_, _, cx| cx.set_global(Seen::default()))?;
                let shown = format!("ask-report-{size}-{language}");
                self.draw(&shown, cx).await?;
                let first = [
                    ("cancel", Says::report("feedback.cancel")),
                    ("next", Says::report("feedback.next")),
                ];
                self.foot_fits(&shown, Foot::Short, first, cx)?;
            }
        }
        set_language(LANGUAGES[0]);
        self.resize_both(WIDTH, HEIGHT, cx).await?;
        self.update(cx, |workspace, window, cx| {
            workspace.update(cx, |workspace, cx| workspace.close_feedback(window, cx));
        })?;
        self.settled(cx).await
    }

    async fn code_in_all(&self, cx: &mut AsyncApp) -> Check {
        self.update(cx, |_, _, cx| {
            let mut developer = Developer::of(cx);
            developer.enabled = true;
            cx.set_global(developer);
        })?;
        self.act(cx, |editor, window, cx| editor.show_code(window, cx))?;
        self.show_format(CodeFormat::Yaml, cx).await?;
        self.break_code(cx).await?;
        self.act(cx, |editor, window, cx| editor.show_form(window, cx))?;
        let discard = [
            ("keep", Key("editor.code.discardCancel")),
            ("discard", Key("editor.code.discardConfirm")),
        ];
        self.in_all("discard", Foot::Question, &discard, cx).await
    }
}
