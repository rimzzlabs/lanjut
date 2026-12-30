//! The cover letter that went with an application, from those of its résumé:
//! link one, open it, or write it.

use gpui::{Context, IntoElement, ParentElement as _, Styled as _, Window, div, px};
use gpui_component::{WindowExt as _, h_flex, notification::Notification};
use lanjut_core::letter::{Letter, today};
use lanjut_core::model::now_iso;

use super::form::{ApplicationSheet, OpenLetter};
use crate::copy::{letter::SAVE_FAILED, tracker as text};
use crate::menu::{self, Menu};
use crate::moving;
use crate::ui::{self, Look};

impl ApplicationSheet {
    pub fn link_letter(&mut self, id: Option<String>, window: &mut Window, cx: &mut Context<Self>) {
        if self.values.letter_id != id {
            self.values.letter_id = id;
            self.edited(window, cx);
        }
    }

    /// The letters of the chosen résumé, with their names.
    fn letters(&self, cx: &Context<Self>) -> Vec<(String, String)> {
        let library = self.library.read(cx).library();
        let id = self.values.resume_id.as_deref();
        let letters = id.map_or_else(Vec::new, |id| library.letters_of(id));
        let letters = letters.into_iter();
        letters
            .map(|letter| (letter.id.clone(), library.letter_name(letter)))
            .collect()
    }

    /// Makes a letter for this job, links it, and opens it. It starts from what
    /// the form says now, saved or not.
    pub fn write_letter(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.is_right(cx) {
            return;
        }
        let mut job = self.stored_or_draft().clone();
        self.values.apply(&mut job, &now_iso());
        let Some(resume) = job.resume_id.clone() else {
            return;
        };
        let letter = Letter::new(&resume, &today(), Some(&job));
        let landed = self.library.update(cx, |library, cx| {
            let landed = library.store.save_letter(&letter, None).is_ok();
            library.reload(cx);
            landed
        });
        if !landed {
            window.push_notification(Notification::error(SAVE_FAILED), cx);
            return;
        }
        self.link_letter(Some(letter.id.clone()), window, cx);
        self.save(window, cx);
        // Without the save the sheet stays, with what the person typed.
        if self.stored_or_draft().letter_id.as_ref() == Some(&letter.id) {
            cx.emit(OpenLetter {
                resume,
                letter: letter.id,
            });
        }
    }

    pub(super) fn letter_field(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let choices = self.letters(cx);
        let resume = self.values.resume_id.clone();
        // A letter that was deleted leaves its id behind.
        let chosen = self.values.letter_id.as_ref();
        let linked = choices.iter().find(|(id, _)| Some(id) == chosen).cloned();
        let name = linked
            .as_ref()
            .map_or_else(|| text::NO_LETTER.into(), |(_, name)| name.clone());
        let button = ui::select(
            "letter",
            text::LETTER,
            div().min_w_0().truncate().child(name),
            cx,
        )
        .w_full();
        let (view, on) = (cx.entity(), linked.as_ref().map(|(id, _)| id.clone()));
        let menu = Menu::new("letter-menu", ui::enabled(button, resume.is_some()), {
            move |_| {
                std::iter::once((None, text::NO_LETTER.into()))
                    .chain(
                        choices
                            .iter()
                            .map(|(id, name)| (Some(id.clone()), name.clone())),
                    )
                    .map(|(id, name)| {
                        let (view, is_on) = (view.clone(), id == on);
                        menu::item(name, move |window, cx| {
                            let id = id.clone();
                            view.update(cx, |this, cx| this.link_letter(id, window, cx));
                        })
                        .checked(is_on)
                        .into()
                    })
                    .collect()
            }
        })
        .wide()
        .least(300.0);
        let field = ui::form_field(text::LETTER, menu).children(
            resume
                .is_none()
                .then(|| ui::muted(text::LETTER_NEEDS_RESUME, 14.0, cx)),
        );
        let shown = moving::entrance("letter-act", &linked.is_some(), false, window, cx);
        let act = match (linked, resume) {
            (Some((letter, _)), Some(resume)) => {
                ui::plain("letter-open", Look::Outline, text::LETTER_OPEN, cx).on_click(
                    cx.listener(move |_, _, _, cx| {
                        cx.emit(OpenLetter {
                            resume: resume.clone(),
                            letter: letter.clone(),
                        });
                    }),
                )
            }
            (_, resume) => ui::labeled(
                "letter-write",
                Look::Outline,
                "pencil-simple-line",
                text::LETTER_WRITE,
                cx,
            )
            .on_click(cx.listener(move |this, _, window, cx| {
                // A letter belongs to a résumé, so the person picks that first.
                if resume.is_some() {
                    this.write_letter(window, cx);
                } else {
                    this.sent_focus.focus(window, cx);
                }
            })),
        };
        h_flex()
            .w_full()
            .items_start()
            .gap(px(8.0))
            .child(field.flex_1())
            // The label over the list is one line of 19 px and a gap.
            .child(
                div()
                    .flex_none()
                    .mt(px(31.0))
                    .opacity(shown.opacity())
                    .child(act),
            )
    }
}
