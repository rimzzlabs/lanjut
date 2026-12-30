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

    /// The fades of the component library ask Windows for their next frame,
    /// and a hidden window gets none.
    pub(super) async fn fade_film(&self, name: &str, frames: usize, cx: &mut AsyncApp) -> Check {
        for frame in 0..frames {
            self.update(cx, |_, window, cx| {
                window.refresh();
                window.draw(cx).clear(cx);
            })?;
            self.picture(&format!("film-{name}-{frame:02}"), cx)?;
        }
        Ok(())
    }

    /// The pointer goes over the button of a new résumé, presses it, and
    /// leaves with the press.
    async fn hover(&self, cx: &mut AsyncApp) -> Check {
        for (theme, name) in [(Choice::Light, "light"), (Choice::Dark, "dark")] {
            self.go(cx, |workspace, window, cx| {
                workspace.set_theme(theme, window, cx);
            })?;
            self.rest(cx).await?;
            for (control, x) in [("view", 1260.0), ("new", 1360.0)] {
                let place = at(x, 97.0);
                self.update(cx, |_, window, cx| {
                    window.dispatch_event(moved(place, false), cx);
                })?;
                self.fade_film(&format!("over-{control}-{name}"), 8, cx)
                    .await?;
                self.rest(cx).await?;
            }
            self.update(cx, |_, window, cx| {
                window.dispatch_event(press(at(1360.0, 97.0)), cx);
            })?;
            self.fade_film(&format!("press-{name}"), 2, cx).await?;
            let away = at(700.0, 700.0);
            self.update(cx, |_, window, cx| {
                window.dispatch_event(moved(away, true), cx);
                window.dispatch_event(release(away), cx);
            })?;
            self.fade_film(&format!("leave-{name}"), 8, cx).await?;
            self.rest(cx).await?;
        }
        self.go(cx, |workspace, window, cx| {
            workspace.set_theme(Choice::Light, window, cx);
        })?;
        self.rest(cx).await
    }

    /// A menu, a select, and a tooltip show their way in and out.
    async fn pops(&self, cx: &mut AsyncApp) -> Check {
        self.update(cx, |_, _, cx| {
            cx.set_global(crate::popup::Places::default());
        })?;
        self.still(cx).await?;
        self.film_pop("view-menu", cx).await?;
        self.message(cx).await?;
        self.open_sample(cx).await?;
        let id = self.open_id(cx)?;
        self.go(cx, |workspace, window, cx| {
            workspace.rename(&id, "Another name", window, cx);
        })?;
        self.film("save", 60, cx).await?;
        self.act(cx, |editor, _, cx| {
            editor.show_tab(crate::editor::Tab::Styling, cx);
        })?;
        self.still(cx).await?;
        self.film_pop("fonts", cx).await?;
        // The name of the button that folds the sidebar.
        self.update(cx, |_, window, cx| {
            window.dispatch_event(moved(at(260.0, 26.0), false), cx);
            window.draw(cx).clear(cx);
        })?;
        cx.background_executor()
            .timer(Duration::from_millis(700))
            .await;
        self.fade_film("tip-in", 12, cx).await?;
        self.point(700.0, 700.0, cx).await
    }

    /// The line under a field opens with what is wrong, and closes when it is
    /// right again.
    async fn message(&self, cx: &mut AsyncApp) -> Check {
        self.go(cx, |workspace, window, cx| {
            workspace.library.update(cx, |library, cx| {
                let resume = library.resumes()[0].clone();
                library.ask_rename(&resume, window, cx);
            });
        })?;
        self.still(cx).await?;
        self.press_all(&["ctrl-a", "backspace", "enter"], cx)
            .await?;
        self.picture("wrong-open", cx)?;
        let open = self.update(cx, |_, window, cx| window.has_active_dialog(cx))?;
        ensure(open, "an empty name closed the question")?;
        let press = |key: &'static str, cx: &mut AsyncApp| {
            let key = Keystroke::parse(key).map_err(text)?;
            self.update(cx, |_, window, cx| window.dispatch_keystroke(key, cx))
        };
        for key in ["a", "b", "c"] {
            press(key, cx)?;
        }
        self.film("wrong-out", 20, cx).await?;
        self.rest(cx).await?;
        self.picture("wrong-closed", cx)?;
        press("backspace", cx)?;
        self.film("wrong-in", 20, cx).await?;
        self.rest(cx).await?;
        self.update(cx, |_, window, cx| window.close_all_dialogs(cx))?;
        self.still(cx).await
    }

    async fn film_pop(&self, id: &str, cx: &mut AsyncApp) -> Check {
        let (x, y, _) = self.place(id, cx)?;
        self.point(x, y, cx).await?;
        self.update(cx, |_, window, cx| {
            window.dispatch_event(press(at(x, y)), cx);
            window.dispatch_event(release(at(x, y)), cx);
        })?;
        self.fade_film(&format!("{id}-in"), 8, cx).await?;
        self.still(cx).await?;
        ensure(self.is_open(id, cx)?, "the menu is not open")?;
        let escape = Keystroke::parse("escape").map_err(text)?;
        self.update(cx, |_, window, cx| {
            window.dispatch_keystroke(escape, cx);
        })?;
        self.fade_film(&format!("{id}-out"), 8, cx).await?;
        self.still(cx).await?;
        ensure(!self.is_open(id, cx)?, "the menu did not go")
    }

    /// The question goes first, then the card, and then the others glide.
    async fn delete_card(&self, cx: &mut AsyncApp) -> Check {
        let resume = self.update(cx, |workspace, _, cx| {
            workspace.read(cx).library.read(cx).resumes()[1].clone()
        })?;
        self.go(cx, |workspace, window, cx| {
            let resume = resume.clone();
            workspace.library.update(cx, |library, cx| {
                library.ask_delete(&resume, window, cx);
            });
        })?;
        self.film("ask-delete", 10, cx).await?;
        self.settled(cx).await?;
        self.update(cx, |workspace, window, cx| {
            window.close_dialog(cx);
            workspace.update(cx, |workspace, cx| {
                workspace.library.update(cx, |library, cx| {
                    library.delete(&resume, window, cx);
                });
            });
        })?;
        self.film("card-gone", 34, cx).await?;
        self.rest(cx).await?;
        self.picture("card-gone-rest", cx)?;
        self.update(cx, |workspace, _, cx| {
            let library = workspace.read(cx).library.read(cx);
            ensure(
                library.leaving.is_none(),
                "the card of a deleted résumé stays",
            )
        })?
    }

    pub(super) async fn slides(&self, cx: &mut AsyncApp) -> Check {
        self.hover(cx).await?;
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

        self.go(cx, |workspace, window, cx| workspace.close(window, cx))?;
        self.rest(cx).await?;
        self.go(cx, |workspace, window, cx| {
            workspace.library.update(cx, |library, cx| {
                let resume = library.resumes()[0].clone();
                library.ask_delete(&resume, window, cx);
            });
        })?;
        self.film("dialog-in", 14, cx).await?;
        self.rest(cx).await?;
        self.update(cx, |_, window, cx| window.close_dialog(cx))?;
        self.film("dialog-out", 14, cx).await?;
        self.rest(cx).await?;
        let open = self.update(cx, |_, window, cx| window.has_active_dialog(cx))?;
        ensure(!open, "the dialog did not go")?;
        self.delete_card(cx).await?;
        self.pops(cx).await?;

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
