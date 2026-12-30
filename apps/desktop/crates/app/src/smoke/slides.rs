//! The sheets from the right and the drawers from below: in, out, around in
//! the middle, by a drag, and a press on the page while one still goes.

use super::speed::{at, moved, press, release};
use super::*;
use crate::workspace::Page;

impl Smoke {
    fn preferences_open(&self, cx: &mut AsyncApp) -> Check<bool> {
        self.update(cx, |workspace, _, cx| workspace.read(cx).sheet.is_some())
    }

    fn show_preferences(&self, cx: &mut AsyncApp) -> Check {
        self.go(cx, |workspace, window, cx| {
            workspace.show_sheet(Sheet::Preferences, window, cx);
        })
    }

    /// Pulls the drawer down at its handle, in steps of a frame.
    async fn pull(&self, way: f32, steps: usize, cx: &mut AsyncApp) -> Check {
        let top = 64.0;
        self.update(cx, |_, window, cx| {
            window.dispatch_event(press(at(500.0, top)), cx);
        })?;
        for step in 1..=steps {
            let y = way.mul_add(step as f32 / steps as f32, top);
            self.update(cx, |_, window, cx| {
                window.dispatch_event(moved(at(500.0, y), true), cx);
                window.draw(cx).clear(cx);
            })?;
            if step == steps / 2 {
                self.picture("drawer-pulled", cx)?;
            }
            cx.background_executor()
                .timer(Duration::from_millis(16))
                .await;
        }
        self.update(cx, |_, window, cx| {
            window.dispatch_event(release(at(500.0, top + way)), cx);
        })
    }

    pub(super) async fn slides(&self, cx: &mut AsyncApp) -> Check {
        self.show_preferences(cx)?;
        self.film("sheet-in", 26, cx).await?;
        self.rest(cx).await?;
        self.go(cx, Workspace::close_sheet)?;
        self.film("sheet-out", 6, cx).await?;
        // The person wants it back before it is away.
        self.show_preferences(cx)?;
        self.film("sheet-back", 20, cx).await?;
        self.rest(cx).await?;
        ensure(self.preferences_open(cx)?, "the sheet did not come back")?;
        // While it goes, a press on the page behind it counts.
        self.go(cx, Workspace::close_sheet)?;
        self.film("sheet-gone", 3, cx).await?;
        self.click(1000.0, 97.0, cx).await?;
        self.click(100.0, 152.0, cx).await?;
        let page = self.update(cx, |workspace, _, cx| workspace.read(cx).page)?;
        ensure(page == Page::Templates, "a sheet that goes catches a press")?;
        self.rest(cx).await?;

        self.resize(1000, cx).await?;
        self.show_preferences(cx)?;
        self.film("drawer-in", 26, cx).await?;
        self.rest(cx).await?;
        self.pull(120.0, 30, cx).await?;
        self.rest(cx).await?;
        ensure(self.preferences_open(cx)?, "a short pull closed the drawer")?;
        self.pull(420.0, 30, cx).await?;
        self.film("drawer-out", 20, cx).await?;
        self.rest(cx).await?;
        ensure(
            !self.preferences_open(cx)?,
            "a long pull left the drawer open",
        )?;
        self.resize(1440, cx).await
    }
}
