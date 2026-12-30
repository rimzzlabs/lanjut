//! Smaller changes than a page: a tab, a résumé, a view, a theme, and the steps
//! of a tour. Each one moves, stays where it is asked to be, and comes to rest.

use super::*;
use crate::editor::Tab;
use crate::theme::Choice;
use crate::tours::steps::Tour;

impl Smoke {
    async fn change(
        &self,
        name: &str,
        frames: usize,
        cx: &mut AsyncApp,
        act: impl FnOnce(&mut Workspace, &mut Window, &mut Context<Workspace>),
    ) -> Check {
        self.update(cx, |workspace, window, cx| {
            workspace.update(cx, |workspace, cx| act(workspace, window, cx));
        })?;
        let before = crate::moving::frames();
        self.film(name, frames, cx).await?;
        ensure(
            crate::moving::frames() > before,
            &format!("{name}: nothing moved"),
        )?;
        self.rest(cx).await?;
        self.picture(&format!("film-{name}-rest"), cx)
    }

    pub(super) async fn changes(&self, cx: &mut AsyncApp) -> Check {
        self.rest(cx).await?;
        self.change("list", 12, cx, |workspace, window, cx| {
            workspace.library.update(cx, |library, cx| {
                library.set_list(true, window, cx);
            });
        })
        .await?;
        self.change("theme", 16, cx, |workspace, window, cx| {
            workspace.set_theme(Choice::Dark, window, cx);
        })
        .await?;
        self.change("light", 16, cx, |workspace, window, cx| {
            workspace.set_theme(Choice::Light, window, cx);
        })
        .await?;
        let ids = self.update(cx, |workspace, _, cx| {
            let all = workspace.read(cx).library.read(cx).resumes();
            [all[0].id.clone(), all[1].id.clone()]
        })?;
        let [first, second] = ids;
        self.change("page-editor", 2, cx, move |workspace, window, cx| {
            workspace.open(&first, window, cx);
        })
        .await?;
        self.settled(cx).await?;
        self.change("other", 12, cx, move |workspace, window, cx| {
            workspace.open(&second, window, cx);
        })
        .await?;
        self.change("panel", 12, cx, |workspace, _, cx| {
            if let Some(editor) = &workspace.editor {
                editor.update(cx, |editor, cx| editor.show_tab(Tab::Styling, cx));
            }
        })
        .await?;
        self.tour_moves(cx).await
    }

    async fn tour_moves(&self, cx: &mut AsyncApp) -> Check {
        self.change("tour-start", 40, cx, |workspace, window, cx| {
            workspace.start_tour(Tour::Editor, window, cx);
        })
        .await?;
        for name in ["tour-tabs", "tour-ready", "tour-panel"] {
            self.change(name, 30, cx, |workspace, window, cx| {
                workspace.move_tour(true, window, cx);
            })
            .await?;
        }
        // Presses that come faster than the motion.
        for ahead in [false, false, true] {
            self.update(cx, |workspace, window, cx| {
                workspace.update(cx, |workspace, cx| workspace.move_tour(ahead, window, cx));
            })?;
            self.film("tour-fast", 3, cx).await?;
        }
        self.rest(cx).await?;
        let shown = self.update(cx, |workspace, _, cx| workspace.read(cx).tours.shown())?;
        ensure(
            shown == Some((Tour::Editor, 2)),
            "fast presses lost a step of the tour",
        )?;
        self.change("tour-end", 24, cx, |workspace, window, cx| {
            workspace.end_tour(window, cx);
        })
        .await
    }
}
