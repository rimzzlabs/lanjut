//! The head of the window on a large screen: the sidebar up to its edge, the
//! strip and the bar of the page as one surface, and the grips of the sections.

use super::buttons::scale;
use super::speed::{at, moved};
use super::window::window_number;
use super::*;
use crate::theme::Choice;
use crate::workspace::Sheet;

impl Smoke {
    /// The pointer over the second section, so that its grip shows.
    async fn over_a_section(&self, beside: f32, cx: &mut AsyncApp) -> Check {
        let left = self.act(cx, |editor, window, _| {
            f32::from(window.viewport_size().width) - editor.panel_width(window)
        })?;
        for _ in 0..2 {
            self.update(cx, |_, window, cx| {
                window.dispatch_event(moved(at(left + beside, 230.0), false), cx);
            })?;
            self.rest(cx).await?;
        }
        Ok(())
    }

    /// The pointer rests for 300 ms, and the icon is gone.
    async fn grip_is_there(&self, cx: &mut AsyncApp) -> Check {
        for _ in 0..2 {
            cx.background_executor()
                .timer(Duration::from_millis(300))
                .await;
            self.update(cx, |_, window, cx| {
                window.refresh();
                window.draw(cx).clear(cx);
            })?;
        }
        let share = self.act(cx, |editor, _, _| editor.grip_share)?;
        ensure(share == 1.0, &format!("only {share} of the grip shows"))
    }

    async fn looks_of(&self, name: &str, cx: &mut AsyncApp) -> Check {
        self.go(cx, |workspace, window, cx| workspace.close(window, cx))?;
        self.rest(cx).await?;
        self.draw(&format!("head-{name}-library"), cx).await?;
        self.go(cx, |workspace, window, cx| {
            let all = workspace.library.read(cx).resumes();
            workspace.open(&all[0].id.clone(), window, cx);
        })?;
        self.rest(cx).await?;
        self.draw(&format!("head-{name}-editor"), cx).await?;
        self.over_a_section(200.0, cx).await?;
        self.grip_is_there(cx).await?;
        self.picture(&format!("head-{name}-row"), cx)?;
        self.over_a_section(24.0, cx).await?;
        self.grip_is_there(cx).await?;
        self.picture(&format!("head-{name}-grip"), cx)
    }

    pub(super) async fn heads(&self, cx: &mut AsyncApp) -> Check {
        let number = self.update(cx, |_, window, _| window_number(window))??;
        for (choice, theme) in [(Choice::Light, "light"), (Choice::Dark, "dark")] {
            self.resize_both(2576, 1448, cx).await?;
            self.go(cx, |workspace, window, cx| {
                workspace.set_theme(choice, window, cx);
            })?;
            self.looks_of(theme, cx).await?;
            self.go(cx, |workspace, window, cx| {
                workspace.show_sheet(Sheet::Preferences, window, cx);
            })?;
            self.rest(cx).await?;
            self.picture(&format!("head-{theme}-sheet"), cx)?;
            self.go(cx, Workspace::close_sheet)?;
            self.rest(cx).await?;
            self.go(cx, |workspace, window, cx| {
                workspace.close(window, cx);
                workspace.folded = true;
                workspace.library.update(cx, |library, cx| {
                    let resume = library.resumes()[0].clone();
                    library.ask_delete(&resume, window, cx);
                });
            })?;
            self.settled(cx).await?;
            self.rest(cx).await?;
            self.picture(&format!("head-{theme}-ask"), cx)?;
            self.update(cx, |_, window, cx| window.close_dialog(cx))?;
            self.settled(cx).await?;
            self.rest(cx).await?;
            self.picture(&format!("head-{theme}-folded"), cx)?;
            self.go(cx, |workspace, _, _| workspace.folded = false)?;
            scale(number, 128, (2016, 1132));
            self.settled(cx).await?;
            self.looks_of(&format!("{theme}-128"), cx).await?;
            scale(number, 100, (2576, 1448));
            self.settled(cx).await?;
        }
        // The sidebar goes up to the edge, and the page starts under its bar.
        #[cfg(feature = "screenshots")]
        {
            let image = self.update(cx, |_, window, _| window.render_to_image())?;
            let image = image.map_err(text)?;
            ensure(
                image.get_pixel(100, 2) == image.get_pixel(100, 60),
                "the sidebar does not go up to the edge of the window",
            )?;
            ensure(
                image.get_pixel(1200, 2) == image.get_pixel(1200, 60),
                "the strip and the bar are not one surface",
            )?;
        }
        self.resize_both(WIDTH, HEIGHT, cx).await
    }
}
