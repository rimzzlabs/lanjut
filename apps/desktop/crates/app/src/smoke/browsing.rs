//! The template page: the gallery, one preset, and the looks it gives.

use lanjut_core::presets::{self, Field};

use super::*;
use crate::templates::{TemplatesEvent, TemplatesView};

impl Smoke {
    fn templates(&self, cx: &mut AsyncApp) -> Check<Entity<TemplatesView>> {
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
}
