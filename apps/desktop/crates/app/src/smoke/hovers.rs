//! What shows under the pointer and under the keyboard, in both themes, for a
//! picture beside the same control of the web app.

use super::speed::{moved, press, release};
use super::*;
use crate::editor::Tab;
use crate::editor::code::Developer;
use crate::theme::Choice;

/// A place in the window, as in its picture.
type Spot = (&'static str, f32, f32);

const LIBRARY: [Spot; 7] = [
    ("nav", 110.0, 152.0),
    ("nav-on", 110.0, 116.0),
    ("settings", 110.0, 888.0),
    ("star", 1305.0, 50.0),
    ("view", 1237.0, 123.0),
    ("new", 1345.0, 123.0),
    ("contribute", 1295.0, 848.0),
];

const EDITOR: [Spot; 8] = [
    ("panel-tab", 1178.0, 93.0),
    ("section", 1140.0, 305.0),
    ("section-first", 1140.0, 140.0),
    ("eye", 1383.0, 305.0),
    ("letter", 942.0, 95.0),
    ("code", 296.0, 92.0),
    ("tab", 580.0, 95.0),
    ("order", 763.0, 884.0),
];

impl Smoke {
    pub(super) fn hover_at(&self, (_, x, y): Spot, cx: &mut AsyncApp) -> Check {
        self.update(cx, |_, window, cx| {
            window.dispatch_event(moved(gpui::point(px(x), px(y)), false), cx);
        })
    }

    pub(super) fn click_at(&self, x: f32, y: f32, cx: &mut AsyncApp) -> Check {
        let at = gpui::point(px(x), px(y));
        self.update(cx, |_, window, cx| {
            window.dispatch_event(moved(at, false), cx);
            window.dispatch_event(press(at), cx);
            window.dispatch_event(release(at), cx);
        })
    }

    /// The control while the button of the mouse is down on it. The release
    /// comes beside it, so nothing happens.
    async fn held(&self, name: &str, x: f32, y: f32, cx: &mut AsyncApp) -> Check {
        let (at, away) = (gpui::point(px(x), px(y)), gpui::point(px(700.0), px(700.0)));
        self.update(cx, |_, window, cx| {
            window.dispatch_event(moved(at, false), cx);
            window.dispatch_event(press(at), cx);
        })?;
        self.rest(cx).await?;
        self.draw(name, cx).await?;
        self.update(cx, |_, window, cx| {
            window.dispatch_event(moved(away, true), cx);
            window.dispatch_event(release(away), cx);
        })
    }

    /// The menu is there as the button of the mouse goes down. The person goes
    /// on to a row, and lets go there. A short click leaves it open.
    async fn press_and_let_go(&self, end: &str, cx: &mut AsyncApp) -> Check {
        let is_list = |smoke: &Self, cx: &mut AsyncApp| {
            smoke.update(cx, |workspace, _, cx| {
                workspace.read(cx).library.read(cx).list
            })
        };
        let to = |smoke: &Self, x: f32, y: f32, cx: &mut AsyncApp| {
            smoke.update(cx, |_, window, cx| {
                window.dispatch_event(moved(gpui::point(px(x), px(y)), true), cx);
            })
        };
        let (_, x, y) = LIBRARY[4];
        let at = gpui::point(px(x), px(y));
        for row in [199.0, 231.0, 199.0] {
            let was = is_list(self, cx)?;
            self.update(cx, |_, window, cx| {
                window.dispatch_event(moved(at, false), cx);
                window.dispatch_event(press(at), cx);
            })?;
            cx.background_executor().timer(ANIMATION).await;
            self.rest(cx).await?;
            to(self, 1200.0, 199.0, cx)?;
            self.rest(cx).await?;
            to(self, 1080.0, row, cx)?;
            self.rest(cx).await?;
            self.draw(&format!("press-menu-{end}"), cx).await?;
            ensure(
                is_list(self, cx)? == was,
                "a row acts before the button is up",
            )?;
            self.update(cx, |_, window, cx| {
                window.dispatch_event(release(gpui::point(px(1080.0), px(row))), cx);
            })?;
            self.rest(cx).await?;
            ensure(
                is_list(self, cx)? == (row > 200.0),
                "the row where the button came up did nothing",
            )?;
            self.key("escape", cx).await?;
            self.rest(cx).await?;
        }
        Ok(())
    }

    async fn under(&self, page: &str, spots: &[Spot], end: &str, cx: &mut AsyncApp) -> Check {
        // A hidden window draws the page that just came only when it is told to.
        self.settled(cx).await?;
        for spot in spots {
            self.hover_at(*spot, cx)?;
            self.rest(cx).await?;
            self.draw(&format!("hover-{page}-{}-{end}", spot.0), cx)
                .await?;
        }
        Ok(())
    }

    pub(super) async fn hovers(&self, cx: &mut AsyncApp) -> Check {
        self.update(cx, |_, _, cx| {
            let mut developer = Developer::of(cx);
            developer.enabled = true;
            cx.set_global(developer);
        })?;
        for (choice, end) in [(Choice::Light, "light"), (Choice::Dark, "dark")] {
            self.update(cx, |workspace, window, cx| {
                workspace.update(cx, |workspace, cx| workspace.set_theme(choice, window, cx));
            })?;
            cx.background_executor().timer(ANIMATION).await;
            self.under("library", &LIBRARY, end, cx).await?;
            self.press_and_let_go(end, cx).await?;
            for (name, x, y) in [LIBRARY[4], LIBRARY[5], LIBRARY[6]] {
                self.held(&format!("press-{name}-{end}"), x, y, cx).await?;
                self.key("escape", cx).await?;
            }
            self.click_at(1404.0, 50.0, cx)?;
            cx.background_executor().timer(ANIMATION).await;
            self.draw(&format!("hover-menu-profile-{end}"), cx).await?;
            self.key("escape", cx).await?;
            self.click_at(110.0, 152.0, cx)?;
            cx.background_executor().timer(ANIMATION).await;
            self.under("templates", &[("tile", 392.0, 360.0)], end, cx)
                .await?;
            self.click_at(110.0, 312.0, cx)?;
            cx.background_executor().timer(ANIMATION).await;
            self.under("feedback", &[("card", 800.0, 400.0)], end, cx)
                .await?;
            self.click_at(110.0, 116.0, cx)?;
            cx.background_executor().timer(ANIMATION).await;
            self.update(cx, |workspace, window, cx| {
                workspace.update(cx, |workspace, cx| {
                    let id = workspace.library.read(cx).resumes()[2].id.clone();
                    workspace.open(&id, window, cx);
                });
            })?;
            cx.background_executor().timer(ANIMATION).await;
            self.settled(cx).await?;
            self.under("editor", &EDITOR, end, cx).await?;
            self.under("editor", &[("add-tab", 797.0, 95.0)], end, cx)
                .await?;
            if end == "light" {
                // The cross of another tab, from the tab to the cross.
                self.hover_at(("", 752.0, 95.0), cx)?;
                self.fade_film("tab-cross", 8, cx).await?;
                self.rest(cx).await?;
                // Only a résumé with no tab is in the list of the "+".
                self.click_at(752.0, 95.0, cx)?;
                cx.background_executor().timer(ANIMATION).await;
                self.settled(cx).await?;
            }
            self.click_at(660.0, 95.0, cx)?;
            cx.background_executor().timer(ANIMATION).await;
            let rows = [("new", 700.0, 137.0), ("row", 700.0, 185.0)];
            self.under("list", &rows, end, cx).await?;
            self.key("escape", cx).await?;
            self.act(cx, |editor, _, cx| editor.show_tab(Tab::Styling, cx))?;
            self.under("editor", &[("slider", 1356.0, 710.0)], end, cx)
                .await?;
            self.act(cx, |editor, _, cx| editor.show_tab(Tab::Content, cx))?;
            self.click_at(1074.0, 93.0, cx)?;
            self.key("tab", cx).await?;
            self.rest(cx).await?;
            self.draw(&format!("focus-panel-tab-{end}"), cx).await?;
            for step in 0..4 {
                self.key("tab", cx).await?;
                self.rest(cx).await?;
                self.draw(&format!("focus-editor-{step}-{end}"), cx).await?;
            }
            self.click_at(110.0, 116.0, cx)?;
            cx.background_executor().timer(ANIMATION).await;
            self.settled(cx).await?;
        }
        Ok(())
    }
}
