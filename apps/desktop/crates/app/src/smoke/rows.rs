//! A press anywhere on a résumé of the library opens it, once. Its menu does
//! not.

use gpui::{MouseButton, MouseDownEvent, MouseUpEvent, PlatformInput};

use super::speed::at;
use super::*;
use crate::library::LibraryEvent;
use crate::workspace::Page;

impl Smoke {
    fn on_library(&self, cx: &mut AsyncApp) -> Check<bool> {
        self.update(cx, |workspace, _, cx| {
            workspace.read(cx).page == Page::Library
        })
    }

    /// Presses each place, and comes back to the library.
    async fn presses(
        &self,
        places: &[(&str, f32, f32)],
        count: &Rc<Cell<u32>>,
        cx: &mut AsyncApp,
    ) -> Check {
        for (name, x, y) in places {
            count.set(0);
            self.click(*x, *y, cx).await?;
            ensure(
                !self.on_library(cx)?,
                &format!("a press on {name} did not open the résumé"),
            )?;
            ensure(
                count.get() == 1,
                &format!("a press on {name} opened it {} times", count.get()),
            )?;
            self.update(cx, |workspace, window, cx| {
                workspace.update(cx, |workspace, cx| workspace.close(window, cx));
            })?;
            self.draw("library-back", cx).await?;
        }
        Ok(())
    }

    /// The menu of an item, a press beside its open menu, and the right button.
    async fn stays(&self, menu: (f32, f32), beside: (f32, f32), cx: &mut AsyncApp) -> Check {
        self.click(menu.0, menu.1, cx).await?;
        ensure(self.on_library(cx)?, "the menu opened the résumé")?;
        self.picture("rows-menu", cx)?;
        self.click(beside.0, beside.1, cx).await?;
        ensure(self.on_library(cx)?, "a press beside the menu opened it")?;
        self.click(menu.0, menu.1, cx).await?;
        // The first row of the menu renames.
        self.click(menu.0 - 40.0, menu.1 + 37.0, cx).await?;
        let asked = self.update(cx, |_, window, cx| {
            let asked = window.has_active_dialog(cx);
            window.close_all_dialogs(cx);
            asked
        })?;
        ensure(asked, "the row of the menu did nothing")?;
        ensure(self.on_library(cx)?, "a row of the menu opened the résumé")?;
        self.update(cx, |_, window, cx| {
            let position = at(beside.0, beside.1);
            let down = MouseDownEvent {
                button: MouseButton::Right,
                position,
                click_count: 1,
                ..MouseDownEvent::default()
            };
            let up = MouseUpEvent {
                button: MouseButton::Right,
                position,
                click_count: 1,
                ..MouseUpEvent::default()
            };
            window.dispatch_event(PlatformInput::MouseDown(down), cx);
            window.dispatch_event(PlatformInput::MouseUp(up), cx);
        })?;
        self.still(cx).await?;
        ensure(self.on_library(cx)?, "the right button opened the résumé")
    }

    pub(super) async fn rows(&self, cx: &mut AsyncApp) -> Check {
        let count = Rc::new(Cell::new(0));
        let heard = count.clone();
        let _events = self.update(cx, |workspace, _, cx| {
            let library = workspace.read(cx).library.clone();
            cx.subscribe(&library, move |_, event, _| {
                if matches!(event, LibraryEvent::Open(_)) {
                    heard.set(heard.get() + 1);
                }
            })
        })?;
        let grid = [
            ("the page", 400.0, 300.0),
            ("the title", 285.0, 552.0),
            ("the space beside the title", 480.0, 552.0),
            ("the facts", 330.0, 574.0),
            ("the readiness", 300.0, 594.0),
        ];
        self.presses(&grid, &count, cx).await?;
        self.stays((517.0, 552.0), (300.0, 594.0), cx).await?;
        self.update(cx, |workspace, window, cx| {
            let library = workspace.read(cx).library.clone();
            library.update(cx, |library, cx| library.set_list(true, window, cx));
        })?;
        self.draw_both("rows-list", cx).await?;
        let list = [
            ("the small page", 280.0, 184.0),
            ("the title of the row", 350.0, 174.0),
            ("the facts of the row", 360.0, 196.0),
            ("the empty space of the row", 900.0, 184.0),
            ("the readiness of the row", 1290.0, 184.0),
            ("the edge of the row", 254.0, 150.0),
        ];
        self.presses(&list, &count, cx).await?;
        self.stays((1386.0, 184.0), (900.0, 184.0), cx).await
    }
}
