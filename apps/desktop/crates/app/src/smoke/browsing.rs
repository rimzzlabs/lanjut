//! The template page: the gallery, one preset, and the looks it gives.

use lanjut_core::presets::{self, Field};

use super::*;
use crate::templates::{TemplatesEvent, TemplatesView};

impl Smoke {
    pub(super) fn templates(&self, cx: &mut AsyncApp) -> Check<Entity<TemplatesView>> {
        self.update(cx, |workspace, _, cx| workspace.read(cx).templates.clone())?
            .ok_or_else(|| "the template page did not open".into())
    }

    async fn tiles(&self, view: &Entity<TemplatesView>, cx: &mut AsyncApp) -> Check {
        let start = Instant::now();
        while !self.update(cx, |_, _, cx| view.read(cx).is_drawn())? {
            ensure(start.elapsed() < TIMEOUT, "the tiles did not load")?;
            cx.background_executor()
                .timer(Duration::from_millis(30))
                .await;
        }
        Ok(())
    }

    pub(super) async fn browse(&self, cx: &mut AsyncApp) -> Check {
        self.update(cx, |workspace, window, cx| {
            workspace.update(cx, |workspace, cx| workspace.show_templates(window, cx));
        })?;
        let view = self.templates(cx)?;
        self.tiles(&view, cx).await?;
        self.draw("templates", cx).await?;
        let teal = presets::of_field(Field::Software)
            .find(|preset| preset.id() == "kode-teal")
            .ok_or("no teal preset")?;
        self.update(cx, |_, _, cx| {
            view.update(cx, |view, cx| view.pick(Some(teal), cx));
        })?;
        self.tiles(&view, cx).await?;
        self.draw("template-open", cx).await?;

        // The look goes to a new résumé.
        self.overlay("sheet-look", cx, |_, _, cx| {
            view.update(cx, |_, cx| cx.emit(TemplatesEvent::Use(teal)));
        })
        .await?;
        let made = self.update(cx, |workspace, _, cx| match &workspace.read(cx).sheet {
            Some(Sheet::Create(sheet)) => sheet.read(cx).resume(),
            _ => None,
        })?;
        let made = made.ok_or("the template page did not open the create sheet")?;
        ensure(teal.is_worn_by(&made), "a new résumé lost the look")?;
        self.update(cx, |workspace, window, cx| {
            workspace.update(cx, |workspace, cx| workspace.close_sheet(window, cx));
        })?;

        // And to a saved one, as an edit that an undo takes back.
        let saved = self.update(cx, |workspace, _, cx| {
            workspace.read(cx).library.read(cx).resumes()[0].clone()
        })?;
        self.update(cx, |_, _, cx| {
            view.update(cx, |view, cx| view.show(Some(saved.clone()), cx));
        })?;
        self.tiles(&view, cx).await?;
        self.draw("template-own", cx).await?;
        self.update(cx, |_, _, cx| {
            let event = TemplatesEvent::Apply(saved.id.clone(), teal);
            view.update(cx, |_, cx| cx.emit(event));
        })?;
        self.draw("template-applied", cx).await?;
        let editor = self.editor(cx)?;
        let worn = self.update(cx, |_, window, cx| {
            editor.update(cx, |editor, cx| {
                let worn = teal.is_worn_by(editor.resume());
                editor.undo(window, cx);
                (worn, editor.resume().template_id == saved.template_id)
            })
        })?;
        ensure(worn.0, "the look did not reach the résumé")?;
        ensure(worn.1, "an undo did not take the look back")?;
        self.update(cx, |workspace, window, cx| {
            workspace.update(cx, |workspace, cx| {
                workspace.close(window, cx);
            });
        })?;
        Ok(())
    }

    /// A damaged file, a template that this app cannot draw, and a file that
    /// another program changed.
    pub(super) async fn trouble(&self, cx: &mut AsyncApp) -> Check {
        let store = Store::open(&self.folder).map_err(text)?;
        let damaged = store.resume_path("damaged");
        std::fs::write(&damaged, "{ not json").map_err(text)?;
        let mut other = sample("en", "Another template");
        other.template_id = "not-in-this-app".into();
        store
            .save_resume(&other, None)
            .map_err(|_| "could not save")?;
        self.update(cx, |workspace, window, cx| {
            workspace.update(cx, |workspace, cx| workspace.close(window, cx));
        })?;
        cx.background_executor().timer(ANIMATION).await;
        self.draw("library-damaged", cx).await?;
        let listed = self.update(cx, |workspace, _, cx| {
            workspace
                .read(cx)
                .library
                .read(cx)
                .library()
                .bad_files
                .len()
        })?;
        ensure(listed == 1, "the damaged file is not listed")?;

        self.update(cx, |workspace, window, cx| {
            workspace.update(cx, |workspace, cx| workspace.open(&other.id, window, cx));
        })?;
        self.draw("editor-other-template", cx).await?;
        let editor = self.editor(cx)?;
        let mut theirs = store
            .read_resume(&other.id)
            .map_err(text)?
            .and_then(Result::ok)
            .ok_or("the résumé is gone")?;
        theirs.title = "Their version".into();
        store
            .save_resume(&theirs, theirs.revision)
            .map_err(|_| "could not save")?;
        self.show_personal(&editor, "editor-theirs", cx).await?;
        self.type_text(&editor, "Mine", cx)?;
        let conflict = self.update(cx, |_, _, cx| {
            editor.update(cx, |editor, cx| {
                !editor.save(cx) && editor.conflict().is_some()
            })
        })?;
        ensure(conflict, "a save replaced the work of another program")?;
        self.draw("editor-conflict", cx).await?;
        self.press(0, cx).await?;
        ensure(!self.asks(cx)?, "the question about the versions stayed")?;
        let library = store.load().map_err(text)?;
        let has =
            |test: &dyn Fn(&Resume) -> bool| library.resumes.iter().any(|resume| test(resume));
        ensure(
            has(&|resume| resume.title == "Their version")
                && has(&|resume| resume.header.fields.plain("firstName") == "Mine"),
            "one of the two versions is gone",
        )?;
        ensure(damaged.is_file(), "the damaged file is gone")?;
        Ok(())
    }
}
