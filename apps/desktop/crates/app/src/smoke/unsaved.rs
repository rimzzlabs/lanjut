//! Work that must not get lost: a file that another window deleted, a save that
//! fails, undo steps after a rename, and lists inside lists.

use std::os::windows::fs::OpenOptionsExt as _;

use lanjut_core::markdown::from_markdown;
use lanjut_core::registry::SectionKind;

use super::*;
use crate::editor::Input;
use crate::leave::Leaving;

impl Smoke {
    fn first_name_of(&self, editor: &Entity<Editor>, cx: &mut AsyncApp) -> Check<String> {
        self.update(cx, |_, _, cx| {
            let fields = &editor.read(cx).resume().header.fields;
            fields.plain("firstName").to_owned()
        })
    }

    pub(super) async fn unsaved_work(&self, cx: &mut AsyncApp) -> Check {
        self.renamed_behind(cx).await?;
        self.leaving(cx).await?;
        self.window_words(cx).await?;
        self.changed_elsewhere(cx).await?;
        self.deleted_elsewhere(cx).await?;
        self.lists(cx).await
    }

    pub(super) fn asks(&self, cx: &mut AsyncApp) -> Check<bool> {
        self.update(cx, |_, window, cx| window.has_active_dialog(cx))
    }

    /// Goes to a button of the open dialog with Tab, and presses it.
    pub(super) async fn press(&self, button: usize, cx: &mut AsyncApp) -> Check {
        ensure(self.asks(cx)?, "there is no dialog to answer")?;
        self.still(cx).await?;
        for _ in 0..button {
            self.key("tab", cx).await?;
        }
        self.key("enter", cx).await?;
        self.still(cx).await
    }

    pub(super) fn open_id(&self, cx: &mut AsyncApp) -> Check<String> {
        let editor = self.editor(cx)?;
        self.update(cx, |_, _, cx| editor.read(cx).resume().id.clone())
    }

    pub(super) fn go_to(&self, id: &str, cx: &mut AsyncApp) -> Check {
        self.update(cx, |workspace, window, cx| {
            workspace.update(cx, |workspace, cx| workspace.open(id, window, cx));
        })
    }

    pub(super) fn on_disk(&self, id: &str) -> Check<Option<Resume>> {
        let store = Store::open(&self.folder).map_err(text)?;
        Ok(store.read_resume(id).map_err(text)?.and_then(Result::ok))
    }

    fn name_on_disk(&self, id: &str) -> Check<String> {
        let resume = self.on_disk(id)?.ok_or("the résumé is not on disk")?;
        Ok(resume.header.fields.plain("firstName").to_owned())
    }

    /// Another program holds the file, so that no save can land.
    pub(super) fn hold(&self, id: &str) -> Check<std::fs::File> {
        const SHARE_READ: u32 = 1;
        let store = Store::open(&self.folder).map_err(text)?;
        let mut open = std::fs::OpenOptions::new();
        let open = open.read(true).share_mode(SHARE_READ);
        open.open(store.resume_path(id)).map_err(text)
    }

    pub(super) async fn write_name(&self, name: &str, cx: &mut AsyncApp) -> Check {
        let editor = self.editor(cx)?;
        self.show_personal(&editor, "editor-unsaved", cx).await?;
        self.update(cx, |_, _, cx| {
            editor.update(cx, |editor, _| editor.session.end_step());
        })?;
        self.type_text(&editor, name, cx)
    }

    /// The question before unsaved work goes: stay, save again, and drop.
    async fn leaving(&self, cx: &mut AsyncApp) -> Check {
        let id = self.open_id(cx)?;
        let other = self.other_tab(&id, cx)?;
        self.write_name("Before", cx).await?;
        let editor = self.editor(cx)?;
        self.update(cx, |_, _, cx| {
            editor.update(cx, |editor, cx| editor.save(cx));
        })?;

        let held = self.hold(&id)?;
        self.write_name("After", cx).await?;
        self.go_to(&other, cx)?;
        self.draw("dialog-leave", cx).await?;
        self.press(0, cx).await?;
        ensure(
            !self.asks(cx)?
                && self.open_id(cx)? == id
                && self.first_name_of(&editor, cx)? == "After"
                && self.name_on_disk(&id)? == "Before",
            "Keep editing did not keep the work on screen",
        )?;

        self.go_to(&other, cx)?;
        self.press(2, cx).await?;
        self.draw("dialog-leave-failed", cx).await?;
        ensure(
            self.asks(cx)? && self.open_id(cx)? == id,
            "a save that failed let the work go",
        )?;
        drop(held);
        self.key("enter", cx).await?;
        self.still(cx).await?;
        ensure(
            !self.asks(cx)? && self.open_id(cx)? == other && self.name_on_disk(&id)? == "After",
            "Save and continue did not save and go on",
        )?;

        self.go_to(&id, cx)?;
        self.still(cx).await?;
        let held = self.hold(&id)?;
        self.write_name("Dropped", cx).await?;
        self.go_to(&other, cx)?;
        self.press(1, cx).await?;
        drop(held);
        ensure(
            self.open_id(cx)? == other && self.name_on_disk(&id)? == "After",
            "Leave without saving did not leave",
        )?;
        self.go_to(&id, cx)?;
        ensure(
            self.first_name_of(&editor, cx)? == "After",
            "the dropped work came back",
        )
    }

    /// Closing the window asks too, and staying keeps it open.
    async fn window_words(&self, cx: &mut AsyncApp) -> Check {
        let id = self.open_id(cx)?;
        let held = self.hold(&id)?;
        self.write_name("Window", cx).await?;
        self.update(cx, |workspace, window, cx| {
            workspace.update(cx, |workspace, cx| {
                workspace.leave_editor(Leaving::Window, window, cx, |_, window, _| {
                    window.remove_window();
                });
            });
        })?;
        self.draw("dialog-window", cx).await?;
        self.press(0, cx).await?;
        drop(held);
        let editor = self.editor(cx)?;
        let saved = self.update(cx, |_, _, cx| {
            editor.update(cx, |editor, cx| editor.save(cx))
        })?;
        ensure(
            saved && self.name_on_disk(&id)? == "Window",
            "the window did not stay open with its work",
        )
    }

    /// Another window saved first: keep its version. The copy is in `trouble`.
    async fn changed_elsewhere(&self, cx: &mut AsyncApp) -> Check {
        let id = self.open_id(cx)?;
        let mut theirs = self.on_disk(&id)?.ok_or("the résumé is not on disk")?;
        theirs.header.fields.set_plain("firstName", "Theirs");
        let store = Store::open(&self.folder).map_err(text)?;
        store
            .save_resume(&theirs, theirs.revision)
            .map_err(|_| "could not save")?;
        self.write_name("Lost", cx).await?;
        self.settle(cx)?;
        self.press(1, cx).await?;
        let editor = self.editor(cx)?;
        ensure(
            !self.asks(cx)?
                && self.open_id(cx)? == id
                && self.first_name_of(&editor, cx)? == "Theirs"
                && self.name_on_disk(&id)? == "Theirs",
            "the other version is not on screen and on disk",
        )
    }

    fn settle(&self, cx: &mut AsyncApp) -> Check {
        self.update(cx, |workspace, _, cx| {
            workspace.update(cx, |workspace, cx| workspace.settle(cx));
        })
    }

    /// Another window deleted the file: write it back, or close it.
    async fn deleted_elsewhere(&self, cx: &mut AsyncApp) -> Check {
        let id = self.open_id(cx)?;
        let store = Store::open(&self.folder).map_err(text)?;
        store.delete_resume(&id).map_err(|_| "could not delete")?;
        self.write_name("Still here", cx).await?;
        // Another page can show meanwhile. The work waits, and asks on return.
        self.update(cx, |workspace, window, cx| {
            workspace.update(cx, |workspace, cx| workspace.close(window, cx));
        })?;
        self.still(cx).await?;
        ensure(!self.asks(cx)?, "the library asks about the editor")?;
        self.go_to(&id, cx)?;
        self.draw("dialog-deleted", cx).await?;
        self.press(1, cx).await?;
        let editor = self.editor(cx)?;
        ensure(
            !self.asks(cx)?
                && self.first_name_of(&editor, cx)? == "Still here"
                && self.name_on_disk(&id)? == "Still here",
            "the deleted résumé did not come back with its changes",
        )?;

        store.delete_resume(&id).map_err(|_| "could not delete")?;
        self.write_name("Gone", cx).await?;
        self.settle(cx)?;
        self.press(0, cx).await?;
        let has_tab = self.update(cx, |workspace, _, cx| workspace.read(cx).tabs.contains(&id))?;
        ensure(
            !self.asks(cx)? && !has_tab && self.on_disk(&id)?.is_none() && self.open_id(cx)? != id,
            "a closed résumé that was deleted did not go away",
        )
    }

    pub(super) fn other_tab(&self, id: &str, cx: &mut AsyncApp) -> Check<String> {
        self.update(cx, |workspace, _, cx| {
            let tabs = &workspace.read(cx).tabs;
            tabs.iter().find(|tab| *tab != id).cloned()
        })?
        .ok_or_else(|| "there is only one tab".into())
    }

    /// A rename from the library of a résumé whose tab is behind another one.
    async fn renamed_behind(&self, cx: &mut AsyncApp) -> Check {
        let id = self.open_id(cx)?;
        let other = self.other_tab(&id, cx)?;
        let editor = self.editor(cx)?;
        self.write_name("Kept", cx).await?;
        self.write_name("Undone", cx).await?;
        self.update(cx, |workspace, window, cx| {
            workspace.update(cx, |workspace, cx| {
                workspace.open(&other, window, cx);
                workspace.rename(&id, "Renamed behind", window, cx);
                workspace.open(&id, window, cx);
            });
        })?;
        let named = self.first_name_of(&editor, cx)?;
        let title = self.update(cx, |_, window, cx| {
            let title = editor.read(cx).resume().title.clone();
            editor.update(cx, |editor, cx| {
                editor.undo(window, cx);
                editor.undo(window, cx);
            });
            title
        })?;
        ensure(
            title == "Renamed behind"
                && named == "Undone"
                && self.first_name_of(&editor, cx)? == "Kept",
            "a rename from the library lost the undo steps",
        )
    }

    /// Tab nests an item, and Ctrl+Z in a field stays in that field.
    async fn lists(&self, cx: &mut AsyncApp) -> Check {
        let editor = self.editor(cx)?;
        let doc = from_markdown("- one\n- two");
        let section = self.update(cx, |_, window, cx| {
            editor.update(cx, |editor, cx| {
                let summary = editor.resume().section_of(SectionKind::Summary)?;
                let (section, entry) = (summary.id.clone(), summary.entries.first()?.id.clone());
                editor.change(window, cx, |resume| {
                    lanjut_core::edit::set_rich(resume, (&section, &entry), "body", doc);
                });
                editor.part = Some(Part::Section(section.clone()));
                Some(section)
            })
        })?;
        section.ok_or("there is no summary")?;
        self.draw("editor-list", cx).await?;
        let field = self.update(cx, |_, window, cx| {
            let inputs = editor.read(cx).inputs.values();
            let mut fields = inputs.filter_map(|(input, _)| match input {
                Input::Rich(field) => Some(field.clone()),
                Input::Line(_) => None,
            });
            let field = fields.next()?;
            field.focus_handle(cx).focus(window, cx);
            Some(field)
        })?;
        let field = field.ok_or("the summary has no field")?;
        let nested = |cx: &mut AsyncApp| {
            self.update(cx, |_, _, cx| {
                let doc = field.read(cx).doc(None);
                doc.pointer("/content/0/content/0/content/1").is_some()
            })
        };
        self.key("ctrl-end", cx).await?;
        self.key("tab", cx).await?;
        self.picture("editor-list-nested", cx)?;
        ensure(nested(cx)?, "Tab did not nest the item")?;
        self.key("ctrl-z", cx).await?;
        ensure(!nested(cx)?, "Ctrl+Z did not undo in the field")?;
        self.key("ctrl-z", cx).await?;
        let kept = self.update(cx, |_, _, cx| field.read(cx).text.text().to_owned())?;
        ensure(
            kept == "one\ntwo",
            "Ctrl+Z went past the first step of the field",
        )
    }
}
