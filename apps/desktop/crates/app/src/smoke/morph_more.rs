//! The way of a page where it is less common: in the dark, for a new résumé, in
//! a narrow window, and for a person who wants no motion.

use super::*;
use crate::create::Start;
use crate::theme::Choice;
use crate::workspace::Page;

impl Smoke {
    pub(super) fn go(
        &self,
        cx: &mut AsyncApp,
        act: impl FnOnce(&mut Workspace, &mut Window, &mut Context<Workspace>),
    ) -> Check {
        self.update(cx, |workspace, window, cx| {
            workspace.update(cx, |workspace, cx| act(workspace, window, cx));
        })
    }

    async fn there_and_back(&self, name: &str, cx: &mut AsyncApp) -> Check {
        self.rest(cx).await?;
        self.go(cx, |workspace, window, cx| {
            let id = workspace.library.read(cx).resumes()[0].id.clone();
            workspace.open(&id, window, cx);
        })?;
        self.film(name, 34, cx).await?;
        self.rest(cx).await?;
        self.picture(&format!("film-{name}-rest"), cx)?;
        self.go(cx, |workspace, window, cx| {
            workspace.close(window, cx);
        })?;
        self.film(&format!("{name}-back"), 34, cx).await?;
        self.rest(cx).await?;
        self.picture(&format!("film-{name}-back-rest"), cx)
    }

    pub(super) async fn morph_more(&self, cx: &mut AsyncApp) -> Check {
        self.go(cx, |workspace, window, cx| {
            workspace.set_theme(Choice::Dark, window, cx);
        })?;
        self.there_and_back("dark", cx).await?;
        self.go(cx, |workspace, window, cx| {
            workspace.create(Start::Sample, None, None, window, cx);
        })?;
        self.settled(cx).await?;
        self.update(cx, |workspace, _, cx| {
            if let Some(Sheet::Create(sheet)) = &workspace.read(cx).sheet {
                sheet.clone().update(cx, |sheet, cx| sheet.submit(cx));
            }
        })?;
        self.film("new", 34, cx).await?;
        self.rest(cx).await?;
        let page = self.update(cx, |workspace, _, cx| workspace.read(cx).page)?;
        ensure(page == Page::Editor, "the new résumé did not open")?;
        self.picture("film-new-rest", cx)?;
        self.go(cx, |workspace, window, cx| {
            workspace.set_theme(Choice::Light, window, cx);
            workspace.close(window, cx);
        })?;
        self.resize(1000, cx).await?;
        self.there_and_back("slim", cx).await?;
        self.resize(1440, cx).await?;
        self.update(cx, |_, _, cx| cx.set_reduce_motion(true))?;
        let result = self.there_and_back("calm", cx).await;
        self.update(cx, |_, _, cx| cx.set_reduce_motion(false))?;
        result
    }
}
