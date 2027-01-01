//! The code mode: what a key does, a text with an error, a switch while a text
//! is being read, and everything that takes the text away.

use gpui_component::input::TextareaState;
use lanjut_core::code_edit::CodeFormat;
use lanjut_core::readiness::Target;

use super::*;
use crate::editor::code::{Developer, SETTING, View};
use crate::editor::{Part, Tab};
use crate::leave::Leaving;

const PHOTO: &str = "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg==";

impl Smoke {
    pub(super) fn act<R>(
        &self,
        cx: &mut AsyncApp,
        act: impl FnOnce(&mut Editor, &mut Window, &mut Context<Editor>) -> R,
    ) -> Check<R> {
        let editor = self.editor(cx)?;
        self.update(cx, |_, window, cx| {
            editor.update(cx, |editor, cx| act(editor, window, cx))
        })
    }

    fn mode(&self, cx: &mut AsyncApp) -> Check<Developer> {
        self.update(cx, |_, _, cx| Developer::of(cx))
    }

    fn coding(&self, cx: &mut AsyncApp) -> Check<bool> {
        self.act(cx, |editor, _, cx| editor.is_coding(cx))
    }

    fn code(&self, cx: &mut AsyncApp) -> Check<Entity<TextareaState>> {
        self.act(cx, |editor, _, _| editor.code_state())?
            .ok_or_else(|| "the code has no field".into())
    }

    fn code_value(&self, cx: &mut AsyncApp) -> Check<String> {
        let state = self.code(cx)?;
        self.update(cx, |_, _, cx| state.read(cx).value().to_string())
    }

    fn has_code_error(&self, cx: &mut AsyncApp) -> Check<bool> {
        self.act(cx, |editor, _, _| editor.code.has_error())
    }

    pub(super) fn now(&self, cx: &mut AsyncApp) -> Check<Resume> {
        self.act(cx, |editor, _, _| editor.resume().clone())
    }

    /// Puts the caret in the code, right after the first `words`.
    fn caret_after(&self, words: &str, cx: &mut AsyncApp) -> Check {
        let state = self.code(cx)?;
        self.act(cx, |editor, window, cx| editor.focus_code(window, cx))?;
        self.update(cx, |_, _, cx| {
            state.update(cx, |state, cx| {
                let at = state.value().find(words).map(|at| at + words.len());
                at.map(|at| state.set_selected_range(at..at, cx))
            })
        })?
        .ok_or_else(|| format!("the code does not hold {words:?}"))
    }

    /// Types with no pause and no frame between the keys.
    pub(super) fn type_fast(&self, words: &str, cx: &mut AsyncApp) -> Check {
        self.update(cx, |_, window, cx| {
            for letter in words.chars() {
                let stroke = gpui::Keystroke {
                    key: letter.to_lowercase().to_string(),
                    key_char: Some(letter.to_string()),
                    ..gpui::Keystroke::default()
                };
                window.dispatch_keystroke(stroke, cx);
            }
        })
    }

    pub(super) async fn show_format(&self, format: CodeFormat, cx: &mut AsyncApp) -> Check {
        self.act(cx, |editor, window, cx| {
            editor.set_code_format(format, window, cx);
        })?;
        self.still(cx).await
    }

    /// Breaks the YAML after its first line, so that it cannot be read.
    pub(super) async fn break_code(&self, cx: &mut AsyncApp) -> Check {
        let first = self.code_value(cx)?.lines().next().map(str::to_owned);
        self.caret_after(&first.ok_or("the code is empty")?, cx)?;
        self.type_fast(": [", cx)?;
        self.settled(cx).await?;
        ensure(
            self.has_code_error(cx)?,
            "a text with an error counts as applied",
        )
    }

    pub(super) async fn code_mode(&self, cx: &mut AsyncApp) -> Check {
        self.turn_on(cx).await?;
        self.fast_keys(cx).await?;
        self.undo_in_code(cx).await?;
        self.left_out(cx).await?;
        self.indents(cx).await?;
        self.switch_while_reading(cx).await?;
        self.wrong_text(cx).await?;
        self.leave_wrong_text(cx).await?;
        self.off_with_error(cx).await?;
        self.keeps_forms_shut(cx).await?;
        self.copy_and_delete(cx).await?;
        self.changed_under_code(cx).await?;
        self.looks_of_code(cx).await
    }

    async fn turn_on(&self, cx: &mut AsyncApp) -> Check {
        self.act(cx, |editor, window, cx| {
            editor.change(window, cx, |resume| {
                resume.header.photo = Some(PHOTO.into());
            });
            editor.show_code(window, cx);
        })?;
        ensure(
            !self.coding(cx)? && !self.mode(cx)?.enabled,
            "the code shows although Developer mode is off",
        )?;
        self.act(cx, |editor, window, cx| editor.show_form(window, cx))?;
        self.update(cx, |workspace, window, cx| {
            workspace.update(cx, |workspace, cx| {
                workspace.set_developer_mode(true, window, cx);
            });
        })?;
        ensure(
            !self.coding(cx)?,
            "Developer mode opened the code by itself",
        )?;
        self.draw("code-off", cx).await?;
        // The second choice of the switch, before the first tab.
        self.click(322.0, 74.0, cx).await?;
        ensure(self.coding(cx)?, "a click on Code did not show the code")?;
        self.draw("code-markdown", cx).await?;
        let forms = self.act(cx, |editor, _, _| editor.inputs.len())?;
        ensure(forms == 0, "a form is still there beside the code")
    }

    async fn fast_keys(&self, cx: &mut AsyncApp) -> Check {
        let before = self.now(cx)?;
        let ids = |resume: &Resume| -> Vec<String> {
            let sections = resume.sections.iter();
            sections
                .flat_map(|section| {
                    let entries = section.entries.iter().map(|entry| entry.id.clone());
                    std::iter::once(section.id.clone()).chain(entries)
                })
                .collect()
        };
        let first = self.code_value(cx)?.lines().next().map(str::to_owned);
        let first = first.ok_or("the code is empty")?;
        ensure(
            first.starts_with("# "),
            "the code does not start with the name",
        )?;
        self.caret_after(&first, cx)?;
        let start = std::time::Instant::now();
        self.type_fast(" abcdefghijklmnopqrstuvwxyz", cx)?;
        println!("27 keys in the code took {:?}", start.elapsed());
        let at_once = self.code_value(cx)?;
        let unread = self.now(cx)?;
        ensure(
            at_once.starts_with(&format!("{first} abcdefghijklmnopqrstuvwxyz\n"))
                && unread.header == before.header,
            "the keys did not show at once, or were read in the thread of the window",
        )?;
        self.settled(cx).await?;
        let after = self.now(cx)?;
        let name = after.header.fields.plain("lastName").to_owned();
        ensure(
            name.ends_with("abcdefghijklmnopqrstuvwxyz"),
            "the last text of a fast series was not applied",
        )?;
        ensure(
            after.header.photo.as_deref() == Some(PHOTO) && !at_once.contains("base64"),
            "the photo did not stay, or is in the text",
        )?;
        ensure(ids(&after) == ids(&before), "the ids did not stay")?;
        ensure(
            self.code_value(cx)? == at_once,
            "the text moved under the keys",
        )
    }

    async fn undo_in_code(&self, cx: &mut AsyncApp) -> Check {
        let typed = self.code_value(cx)?;
        self.key("ctrl-z", cx).await?;
        self.settled(cx).await?;
        let less = self.code_value(cx)?;
        let name = |resume: &Resume| resume.header.fields.plain("lastName").to_owned();
        ensure(
            less != typed && !name(&self.now(cx)?).ends_with('z'),
            "Ctrl+Z in the code did not go back",
        )?;
        self.key("ctrl-y", cx).await?;
        self.settled(cx).await?;
        ensure(self.code_value(cx)? == typed, "Ctrl+Y did not come back")?;
        // The button of the bar goes back in the résumé, and the code follows.
        self.act(cx, |editor, window, cx| {
            while editor.session.can_undo() {
                editor.undo(window, cx);
            }
        })?;
        self.settled(cx).await?;
        ensure(
            !self.code_value(cx)?.contains("abcdef") && !name(&self.now(cx)?).contains("abc"),
            "an undo of the résumé did not reach the code",
        )?;
        self.act(cx, |editor, window, cx| {
            while editor.session.can_redo() {
                editor.redo(window, cx);
            }
        })?;
        self.settled(cx).await
    }

    /// A block with no field is counted, and the rest of the text is applied.
    async fn left_out(&self, cx: &mut AsyncApp) -> Check {
        let whole = self.code_value(cx)?;
        // A certificate has no body.
        self.caret_after("URL: hashicorp.com/certification", cx)?;
        for _ in 0..2 {
            self.key("enter", cx).await?;
        }
        self.type_fast("Stray", cx)?;
        self.settled(cx).await?;
        self.draw("code-left-out", cx).await?;
        let noted = self.act(cx, |editor, _, _| editor.code.has_note())?;
        ensure(
            noted && !self.has_code_error(cx)?,
            "a block with no field is not counted",
        )?;
        self.act(cx, |editor, window, cx| {
            editor.set_code_format(CodeFormat::Yaml, window, cx);
            editor.set_code_format(CodeFormat::Markdown, window, cx);
        })?;
        self.still(cx).await?;
        ensure(self.code_value(cx)? == whole, "the stray block stayed")
    }

    async fn indents(&self, cx: &mut AsyncApp) -> Check {
        self.show_format(CodeFormat::Json, cx).await?;
        self.draw("code-json", cx).await?;
        let before = self.code_value(cx)?;
        self.caret_after("{", cx)?;
        self.key("tab", cx).await?;
        ensure(
            self.code_value(cx)? == before.replacen('{', "{  ", 1),
            "Tab did not indent by two spaces",
        )?;
        self.key("ctrl-z", cx).await?;
        ensure(
            self.code_value(cx)? == before,
            "Ctrl+Z did not go back through an indent",
        )?;
        self.caret_after("{\n  ", cx)?;
        self.key("shift-tab", cx).await?;
        ensure(
            self.code_value(cx)? == before.replacen("{\n  ", "{\n", 1),
            "Shift+Tab did not take a level off",
        )?;
        self.key("ctrl-z", cx).await?;
        let state = self.code(cx)?;
        let inside = |smoke: &Self, cx: &mut AsyncApp| {
            smoke.update(cx, |_, window, cx| {
                state.focus_handle(cx).is_focused(window)
            })
        };
        ensure(inside(self, cx)?, "a Tab left the code")?;
        self.key("escape", cx).await?;
        self.key("tab", cx).await?;
        ensure(
            !inside(self, cx)? && self.code_value(cx)? == before,
            "Tab after Escape did not leave the code",
        )
    }

    /// The person presses Form before the last key is read. The key stays.
    async fn switch_while_reading(&self, cx: &mut AsyncApp) -> Check {
        self.show_format(CodeFormat::Markdown, cx).await?;
        let first = self.code_value(cx)?.lines().next().map(str::to_owned);
        self.caret_after(&first.ok_or("the code is empty")?, cx)?;
        self.type_fast("Late", cx)?;
        self.act(cx, |editor, window, cx| editor.show_form(window, cx))?;
        let name = self.now(cx)?.header.fields.plain("lastName").to_owned();
        ensure(
            !self.coding(cx)? && name.ends_with("Late"),
            "a switch while the text was read lost the last keys",
        )?;
        self.act(cx, |editor, _, cx| {
            editor.show_tab(Tab::Content, cx);
            editor.show_part(Some(Part::Personal), cx);
        })?;
        self.draw("code-form", cx).await?;
        // The same for another résumé: what was typed is saved first.
        self.act(cx, |editor, window, cx| editor.show_code(window, cx))?;
        self.still(cx).await?;
        let id = self.open_id(cx)?;
        let first = self.code_value(cx)?.lines().next().map(str::to_owned);
        self.caret_after(&first.ok_or("the code is empty")?, cx)?;
        self.type_fast("Tab", cx)?;
        let other = self.other_tab(&id, cx)?;
        self.go_to(&other, cx)?;
        let saved = self.on_disk(&id)?.ok_or("the résumé is not on disk")?;
        ensure(
            self.open_id(cx)? == other
                && saved.header.fields.plain("lastName").ends_with("LateTab")
                && saved.header.photo.as_deref() == Some(PHOTO),
            "a change of the tab while the text was read lost the last keys",
        )?;
        self.still(cx).await?;
        ensure(
            self.coding(cx)? && !self.code_value(cx)?.contains("LateTab"),
            "the code of the next tab is not its own",
        )?;
        self.go_to(&id, cx)?;
        self.still(cx).await
    }

    async fn wrong_text(&self, cx: &mut AsyncApp) -> Check {
        self.show_format(CodeFormat::Yaml, cx).await?;
        let id = self.open_id(cx)?;
        let (before, whole) = (self.now(cx)?, self.code_value(cx)?);
        self.break_code(cx).await?;
        self.draw("code-error", cx).await?;
        let broken = self.code_value(cx)?;
        self.act(cx, |editor, _, cx| editor.save(cx))?;
        let saved = self.on_disk(&id)?.ok_or("the résumé is not on disk")?;
        ensure(
            self.now(cx)? == before && saved.header == before.header,
            "a text with an error reached the résumé",
        )?;

        self.show_format(CodeFormat::Json, cx).await?;
        self.draw("dialog-code", cx).await?;
        self.press(0, cx).await?;
        ensure(
            self.mode(cx)?.format == CodeFormat::Yaml && self.code_value(cx)? == broken,
            "Keep editing did not keep the text",
        )?;
        self.act(cx, |editor, window, cx| {
            editor.jump_to_form(Target::Personal, window, cx);
        })?;
        self.press(0, cx).await?;
        ensure(
            self.coding(cx)? && self.has_code_error(cx)?,
            "a readiness jump took the text away",
        )?;
        self.act(cx, |editor, window, cx| editor.show_form(window, cx))?;
        self.press(1, cx).await?;
        ensure(
            !self.coding(cx)? && !self.has_code_error(cx)? && self.now(cx)? == before,
            "Discard did not go back to the forms with the résumé as it was",
        )?;
        self.act(cx, |editor, window, cx| editor.show_code(window, cx))?;
        self.still(cx).await?;
        ensure(
            self.code_value(cx)? == whole,
            "the discarded text came back",
        )
    }

    /// A tab, a window, and a rename while the text has an error.
    async fn leave_wrong_text(&self, cx: &mut AsyncApp) -> Check {
        let id = self.open_id(cx)?;
        let other = self.other_tab(&id, cx)?;
        self.break_code(cx).await?;
        let broken = self.code_value(cx)?;
        self.go_to(&other, cx)?;
        self.draw("dialog-leave-code", cx).await?;
        self.press(0, cx).await?;
        ensure(
            self.open_id(cx)? == id && self.code_value(cx)? == broken,
            "a change of the tab took the text away",
        )?;
        self.update(cx, |workspace, window, cx| {
            workspace.update(cx, |workspace, cx| {
                workspace.leave_editor(Leaving::Window, window, cx, |_, window, _| {
                    window.remove_window();
                });
            });
        })?;
        self.press(0, cx).await?;
        self.update(cx, |workspace, window, cx| {
            workspace.update(cx, |workspace, cx| {
                workspace.rename(&id, "Named in code", window, cx);
            });
        })?;
        self.still(cx).await?;
        ensure(
            self.code_value(cx)? == broken
                && self.has_code_error(cx)?
                && self.now(cx)?.title == "Named in code",
            "a rename took the text away",
        )?;
        // The library and back.
        self.update(cx, |workspace, window, cx| {
            workspace.update(cx, |workspace, cx| {
                workspace.close(window, cx);
                workspace.open(&id, window, cx);
            });
        })?;
        self.still(cx).await?;
        ensure(self.code_value(cx)? == broken, "the way back lost the text")?;
        self.go_to(&other, cx)?;
        self.press(1, cx).await?;
        ensure(
            self.open_id(cx)? == other,
            "Leave without saving did not leave",
        )?;
        self.go_to(&id, cx)?;
        self.still(cx).await?;
        ensure(!self.has_code_error(cx)?, "the dropped text came back")
    }

    /// Developer mode goes off over a text with an error. The person cannot see
    /// that text any more, so nothing asks about it.
    /// "Keep editing" after a check of the readiness leaves the forms closed,
    /// also at the next switch to them.
    async fn keeps_forms_shut(&self, cx: &mut AsyncApp) -> Check {
        self.resize(1000, cx).await?;
        self.act(cx, |editor, window, cx| editor.show_code(window, cx))?;
        self.show_format(CodeFormat::Yaml, cx).await?;
        self.break_code(cx).await?;
        self.act(cx, |editor, window, cx| {
            editor.jump_to_form(lanjut_core::readiness::Target::Personal, window, cx);
        })?;
        let asks = self.update(cx, |_, window, cx| {
            let asks = window.has_active_dialog(cx);
            window.close_all_dialogs(cx);
            asks
        })?;
        ensure(asks, "a check does not ask about the code")?;
        self.act(cx, |editor, window, cx| {
            editor.code.outdated();
            editor.show_form(window, cx);
        })?;
        self.still(cx).await?;
        let (coding, forms) = self.act(cx, |editor, window, cx| {
            (editor.is_coding(cx), editor.shows_forms(window, cx))
        })?;
        ensure(!coding && !forms, "the forms open later by themselves")?;
        self.act(cx, |editor, window, cx| editor.show_code(window, cx))?;
        self.resize(WIDTH, cx).await
    }

    async fn off_with_error(&self, cx: &mut AsyncApp) -> Check {
        let id = self.open_id(cx)?;
        let other = self.other_tab(&id, cx)?;
        self.show_format(CodeFormat::Yaml, cx).await?;
        self.break_code(cx).await?;
        let turn = |smoke: &Self, on, cx: &mut AsyncApp| {
            smoke.update(cx, |workspace, window, cx| {
                workspace.update(cx, |workspace, cx| {
                    workspace.set_developer_mode(on, window, cx);
                });
            })
        };
        turn(self, false, cx)?;
        self.go_to(&other, cx)?;
        self.still(cx).await?;
        ensure(
            !self.asks(cx)? && self.open_id(cx)? == other,
            "a text that nobody sees asked before the tab changed",
        )?;
        turn(self, true, cx)?;
        self.go_to(&id, cx)?;
        self.still(cx).await
    }

    /// A copy and a delete from the tab menu, right after a key in the code.
    async fn copy_and_delete(&self, cx: &mut AsyncApp) -> Check {
        self.show_format(CodeFormat::Markdown, cx).await?;
        let id = self.open_id(cx)?;
        let first = self.code_value(cx)?.lines().next().map(str::to_owned);
        self.caret_after(&first.ok_or("the code is empty")?, cx)?;
        self.type_fast("Copied", cx)?;
        self.act(cx, |_, _, cx| cx.emit(EditorEvent::Duplicate(id.clone())))?;
        self.still(cx).await?;
        let copy = self.open_id(cx)?;
        let last = |resume: &Resume| resume.header.fields.plain("lastName").to_owned();
        ensure(
            copy != id
                && last(&self.now(cx)?).ends_with("Copied")
                && self
                    .code_value(cx)?
                    .lines()
                    .next()
                    .is_some_and(|line| line.ends_with("Copied")),
            "a copy while the code was read lost the last keys",
        )?;
        self.type_fast("Gone", cx)?;
        let resume = self.now(cx)?;
        self.update(cx, |workspace, window, cx| {
            let library = workspace.read(cx).library.clone();
            library.update(cx, |library, cx| library.delete(&resume, window, cx));
        })?;
        self.still(cx).await?;
        ensure(
            self.on_disk(&copy)?.is_none() && self.open_id(cx)? != copy && !self.asks(cx)?,
            "a delete while the code is open left the résumé",
        )?;
        self.go_to(&id, cx)?;
        self.still(cx).await
    }

    /// Another window writes the file while the code is open.
    async fn changed_under_code(&self, cx: &mut AsyncApp) -> Check {
        self.show_format(CodeFormat::Markdown, cx).await?;
        let id = self.open_id(cx)?;
        let store = Store::open(&self.folder).map_err(text)?;
        let mut theirs = self.on_disk(&id)?.ok_or("the résumé is not on disk")?;
        theirs.header.fields.set_plain("lastName", "Theirs");
        store
            .save_resume(&theirs, theirs.revision)
            .map_err(|error| crate::problems::save_error(&error))?;
        let first = self.code_value(cx)?.lines().next().map(str::to_owned);
        self.caret_after(&first.ok_or("the code is empty")?, cx)?;
        self.type_fast("Mine", cx)?;
        self.act(cx, |editor, _, cx| editor.save(cx))?;
        ensure(self.asks(cx)?, "nobody asks which version to keep")?;
        // The version of the other window.
        self.press(1, cx).await?;
        ensure(
            self.code_value(cx)?
                .lines()
                .next()
                .is_some_and(|line| line.ends_with("Theirs"))
                && self.coding(cx)?,
            "the code does not show the version that the person kept",
        )
    }

    async fn looks_of_code(&self, cx: &mut AsyncApp) -> Check {
        for (view, name) in [(View::Code, "code-alone"), (View::Preview, "code-preview")] {
            self.act(cx, |editor, window, cx| {
                editor.set_code_view(view, window, cx)
            })?;
            self.draw(name, cx).await?;
        }
        self.act(cx, |editor, window, cx| {
            editor.set_code_view(View::Split, window, cx);
        })?;
        self.show_format(CodeFormat::Yaml, cx).await?;
        self.set_dark(cx)?;
        self.draw("code-dark", cx).await?;
        self.overlay("sheet-developer", cx, |workspace, window, cx| {
            workspace.show_sheet(crate::workspace::Sheet::Preferences, window, cx);
        })
        .await?;
        let store = Store::open(&self.folder).map_err(text)?;
        let kept = store.settings().get(SETTING).cloned().unwrap_or_default();
        ensure(
            kept == serde_json::json!({"enabled": true, "format": "yaml", "view": "split"}),
            "the settings do not hold the switch, the format, and the view alone",
        )?;
        self.update(cx, |workspace, window, cx| {
            workspace.update(cx, |workspace, cx| {
                workspace.close_sheet(window, cx);
                workspace.set_developer_mode(false, window, cx);
            });
        })?;
        self.still(cx).await?;
        ensure(!self.coding(cx)?, "the code shows with Developer mode off")
    }
}
