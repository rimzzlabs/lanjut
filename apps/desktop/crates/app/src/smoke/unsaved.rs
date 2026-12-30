//! Work that must not get lost: a file that another window deleted, a save that
//! fails, undo steps after a rename, and lists inside lists.

use lanjut_core::markdown::from_markdown;
use lanjut_core::registry::SectionKind;

use super::*;
use crate::conflict::Kind;
use crate::editor::Input;

impl Smoke {
    fn first_name_of(&self, editor: &Entity<Editor>, cx: &mut AsyncApp) -> Check<String> {
        self.update(cx, |_, _, cx| {
            let fields = &editor.read(cx).resume().header.fields;
            fields.plain("firstName").to_owned()
        })
    }

    pub(super) async fn unsaved_work(&self, cx: &mut AsyncApp) -> Check {
        self.deleted_elsewhere(cx).await?;
        self.renamed_behind(cx).await?;
        self.lists(cx).await
    }

    async fn deleted_elsewhere(&self, cx: &mut AsyncApp) -> Check {
        let editor = self.editor(cx)?;
        let id = self.update(cx, |_, _, cx| editor.read(cx).resume().id.clone())?;
        let store = Store::open(&self.folder).map_err(text)?;
        store.delete_resume(&id).map_err(|_| "could not delete")?;
        self.show_personal(&editor, "editor-deleted", cx).await?;
        self.type_text(&editor, "Still here", cx)?;
        let kind = self.update(cx, |workspace, window, cx| {
            workspace.update(cx, |workspace, cx| workspace.close(window, cx));
            editor.read(cx).conflict()
        })?;
        ensure(kind == Some(Kind::Deleted), "a deleted file is not noticed")?;
        // Another page can show meanwhile. The work waits, and asks on return.
        self.update(cx, |workspace, window, cx| {
            workspace.update(cx, |workspace, cx| workspace.open(&id, window, cx));
        })?;
        self.draw("dialog-deleted", cx).await?;
        self.update(cx, |workspace, window, cx| {
            window.close_all_dialogs(cx);
            workspace.update(cx, |workspace, _| workspace.asks_which = false);
            editor.update(cx, |editor, cx| editor.restore(window, cx));
        })?;
        let back = store.read_resume(&id).map_err(text)?;
        ensure(
            matches!(back, Some(Ok(resume)) if resume.header.fields.plain("firstName") == "Still here"),
            "the deleted résumé did not come back with its changes",
        )
    }

    /// A rename from the library of a résumé whose tab is behind another one.
    async fn renamed_behind(&self, cx: &mut AsyncApp) -> Check {
        let editor = self.editor(cx)?;
        let (id, other) = self.update(cx, |workspace, _, cx| {
            let id = editor.read(cx).resume().id.clone();
            let tabs = &workspace.read(cx).tabs;
            (id.clone(), tabs.iter().find(|tab| **tab != id).cloned())
        })?;
        let other = other.ok_or("there is only one tab")?;
        self.show_personal(&editor, "editor-undo", cx).await?;
        self.type_text(&editor, "Undone", cx)?;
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
                && self.first_name_of(&editor, cx)? == "Still here",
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
