//! The longest text of a field: only what comes in gets shorter.

use gpui::{ClipboardItem, EntityInputHandler as _};
use gpui_component::input::TextareaState;
use lanjut_core::application::{FormField, NOTES_MAX, POSTING_MAX, TEXT_MAX};

use super::*;
use crate::field::Field;
use crate::limit;

impl Smoke {
    fn put_caret(
        &self,
        state: &Entity<TextareaState>,
        range: std::ops::Range<usize>,
        cx: &mut AsyncApp,
    ) -> Check {
        self.update(cx, |_, window, cx| {
            state.update(cx, |state, cx| {
                state.focus(window, cx);
                state.set_selected_range(range, cx);
            });
        })
    }

    fn says(
        &self,
        state: &Entity<TextareaState>,
        words: &str,
        caret: usize,
        what: &str,
        cx: &mut AsyncApp,
    ) -> Check {
        self.update(cx, |_, _, cx| {
            let state = state.read(cx);
            let (now, at) = (state.value(), state.cursor());
            if now == words && at == caret {
                return Ok(());
            }
            let end: String = now.chars().rev().take(12).collect();
            Err(format!(
                "{what}: {} bytes, the end reversed {end:?}, caret {at} and not {caret}",
                now.len()
            ))
        })?
    }

    /// Puts words in as an input method does, with no key before them.
    fn compose(&self, state: &Entity<TextareaState>, words: &str, cx: &mut AsyncApp) -> Check {
        self.update(cx, |_, window, cx| {
            state.update(cx, |state, cx| {
                state.replace_text_in_range(None, words, window, cx);
            });
        })
    }

    fn paste_in(&self, state: &Entity<TextareaState>, words: &str, cx: &mut AsyncApp) -> Check {
        self.update(cx, |_, window, cx| {
            let item = ClipboardItem::new_string(words.to_owned());
            if !limit::paste(state, &item, window, cx) {
                state.update(cx, |state, cx| state.replace(words.to_owned(), window, cx));
            }
        })
    }

    pub(super) async fn limits(&self, cx: &mut AsyncApp) -> Check {
        let full = format!("{}the end", "a".repeat(NOTES_MAX - 7));
        let long = format!("{}the end", "b".repeat(POSTING_MAX));
        let form = self.sheet(None, "limits", cx).await?;
        self.fill_in(&form, FormField::Role, "Engineer", cx)?;
        self.fill_in(&form, FormField::Company, "Acme", cx)?;
        self.shut(cx)?;
        let store = Store::open(&self.folder).map_err(text)?;
        let library = store.load().map_err(text)?;
        let owner = library.profiles.first().ok_or("no profile")?;
        let mut item = self.stored_jobs()?.pop().ok_or("no application")?;
        item.notes.clone_from(&full);
        item.posting_text.clone_from(&long);
        let read = Some(item.revision.unwrap_or(0));
        store
            .save_application(owner, &item, read)
            .map_err(|_| "could not save")?;
        self.update(cx, |workspace, _, cx| {
            let library = workspace.read(cx).library.clone();
            library.update(cx, crate::library::LibraryView::reload);
        })?;
        let form = self.sheet(Some(&item.id), "limits", cx).await?;
        let (notes, posting, role, link) = self
            .update(cx, |_, _, cx| {
                let form = form.read(cx);
                let long = |at| form.long.iter().find(|(field, _)| *field == at).cloned();
                let line = |at| form.lines.iter().find(|(field, _)| *field == at).cloned();
                Some((
                    long(FormField::Notes)?.1,
                    long(FormField::PostingText)?.1,
                    line(FormField::Role)?.1,
                    line(FormField::PostingUrl)?.1,
                ))
            })?
            .ok_or("the sheet has no fields")?;

        // Enter with nothing changed writes nothing.
        let before = self.stored_jobs()?;
        self.update(cx, |_, window, cx| {
            role.update(cx, |role, cx| role.focus(window, cx));
        })?;
        self.draw("limits", cx).await?;
        self.key("enter", cx).await?;
        let after = self.stored_jobs()?;
        let same =
            before[0].revision == after[0].revision && before[0].updated_at == after[0].updated_at;
        ensure(same, "Enter wrote an application that did not change")?;

        self.update(cx, |_, _, cx| {
            form.update(cx, |form, cx| {
                form.show_tab(crate::tracker::SheetTab::Notes, cx);
            });
        })?;
        self.full_notes(&notes, &full, cx).await?;
        self.over_the_limit(&posting, &long, cx).await?;

        // A pasted address loses its scheme, not the caret or the undo steps.
        self.update(cx, |_, window, cx| {
            link.update(cx, |link, cx| {
                link.replace_text_in_range(None, "a.example/x", window, cx);
                link.set_selected_range(0..0, cx);
                link.replace("https://", window, cx);
            });
        })?;
        self.update(cx, |_, _, cx| {
            let link = link.read(cx);
            ensure(
                link.value() == "a.example/x" && link.cursor() == 0,
                "a pasted scheme stays, or moved the caret",
            )
        })??;
        self.update(cx, |_, window, cx| {
            role.update(cx, |role, cx| {
                role.replace_all("r".repeat(TEXT_MAX + 5), window, cx);
            });
        })?;
        self.update(cx, |_, _, cx| {
            let length = role.read(cx).value().len();
            ensure(length == TEXT_MAX, "a role passed its limit")
        })??;
        self.shut(cx)
    }

    async fn full_notes(
        &self,
        notes: &Entity<TextareaState>,
        full: &str,
        cx: &mut AsyncApp,
    ) -> Check {
        let end = full.len();
        for (at, place) in [(0, "start"), (end / 2, "middle"), (end, "end")] {
            self.put_caret(notes, at..at, cx)?;
            self.draw("limits-notes", cx).await?;
            self.key("x", cx).await?;
            self.says(notes, full, at, &format!("a letter at the {place}"), cx)?;
            self.key("enter", cx).await?;
            self.says(notes, full, at, &format!("Enter at the {place}"), cx)?;
            self.paste_in(notes, "pasted", cx)?;
            self.says(notes, full, at, &format!("a paste at the {place}"), cx)?;
            self.compose(notes, "é", cx)?;
            self.says(
                notes,
                full,
                at,
                &format!("a composed letter at the {place}"),
                cx,
            )?;
        }

        // A paste over chosen words fills the room that they leave.
        self.put_caret(notes, 100..103, cx)?;
        self.paste_in(notes, "12345", cx)?;
        let filled = format!("{}123{}", &full[..100], &full[103..]);
        self.says(notes, &filled, 103, "a paste over three letters", cx)?;
        self.key("ctrl-z", cx).await?;
        self.update(cx, |_, _, cx| {
            ensure(notes.read(cx).value() == full, "undo after a paste")
        })??;

        // A letter that fits is typed, and one undo takes it back.
        self.put_caret(notes, 10..10, cx)?;
        self.key("backspace", cx).await?;
        self.key("x", cx).await?;
        self.key("y", cx).await?;
        let typed = format!("{}x{}", &full[..9], &full[10..]);
        self.says(notes, &typed, 10, "a letter that fits", cx)?;

        // A composed text gets shorter, and undo leads back past it.
        self.put_caret(notes, 20..22, cx)?;
        self.compose(notes, "wxyz", cx)?;
        let shorter = format!("{}wx{}", &typed[..20], &typed[22..]);
        self.says(notes, &shorter, 22, "a composed text over two letters", cx)?;
        self.key("ctrl-z", cx).await?;
        self.still(cx).await?;
        self.update(cx, |_, _, cx| {
            ensure(
                notes.read(cx).value() == typed,
                "undo after a composed text",
            )
        })??;
        for _ in 0..3 {
            self.key("ctrl-z", cx).await?;
        }
        self.update(cx, |_, _, cx| {
            ensure(
                notes.read(cx).value() == full,
                "the older undo steps are gone",
            )
        })?
    }

    async fn over_the_limit(
        &self,
        posting: &Entity<TextareaState>,
        long: &str,
        cx: &mut AsyncApp,
    ) -> Check {
        self.update(cx, |workspace, _, cx| {
            if let Some(Sheet::Application(form)) = &workspace.read(cx).sheet.clone() {
                form.update(cx, |form, cx| {
                    form.show_tab(crate::tracker::SheetTab::Match, cx);
                });
            }
        })?;
        self.put_caret(posting, 5..5, cx)?;
        self.draw("limits-posting", cx).await?;
        self.key("x", cx).await?;
        self.says(posting, long, 5, "a letter in a text that is too long", cx)?;
        self.compose(posting, "é", cx)?;
        self.says(posting, long, 5, "a composed letter in a long text", cx)?;
        self.key("backspace", cx).await?;
        let shorter = &long[1..];
        self.says(posting, shorter, 4, "a letter less", cx)?;
        self.key("x", cx).await?;
        self.says(posting, shorter, 4, "a letter after it got shorter", cx)
    }

    /// Letters in the phone number go, and the caret stays at its digit.
    pub(super) fn digits_only(&self, cx: &mut AsyncApp) -> Check {
        let editor = self.editor(cx)?;
        self.update(cx, |_, window, cx| {
            let state = editor.update(cx, |editor, cx| {
                editor.line(Field::Header("phone"), "", window, cx)
            });
            state.update(cx, |state, cx| {
                state.replace_all("+81 234 5", window, cx);
                state.set_selected_range(5..5, cx);
                state.replace_text_in_range(None, "x", window, cx);
            });
            state
        })
        .and_then(|state| {
            self.update(cx, |_, _, cx| {
                let state = state.read(cx);
                if state.value() == "+81 234 5" && state.cursor() == 5 {
                    return Ok(());
                }
                Err(format!(
                    "a letter in the phone number gave {} with the caret at {}",
                    state.value(),
                    state.cursor()
                ))
            })?
        })
    }
}
