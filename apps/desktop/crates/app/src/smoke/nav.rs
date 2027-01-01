//! The keyboard after a click in the sidebar: it is on the row that was
//! clicked, as on the web, and never left behind on the row before.

use gpui::FocusHandle;

use super::*;
use crate::workspace::Page;

const WORKSPACE: (f32, f32) = (110.0, 116.0);
const TEMPLATES: (f32, f32) = (110.0, 152.0);
const TRACKER: (f32, f32) = (110.0, 188.0);

impl Smoke {
    pub(super) fn focused(&self, cx: &mut AsyncApp) -> Check<Option<FocusHandle>> {
        self.update(cx, |_, window, cx| window.focused(cx))
    }

    /// The rows of the pages from the first to the last, by the keyboard: back
    /// from the row for feedback, over the one of the guide.
    async fn nav_rows(&self, cx: &mut AsyncApp) -> Check<Vec<FocusHandle>> {
        self.go(cx, |workspace, window, cx| {
            workspace.show_tracker(window, cx);
            workspace.feedback_sheet.button.focus(window, cx);
        })?;
        self.settled(cx).await?;
        self.key("shift-tab", cx).await?;
        let mut rows = Vec::new();
        for _ in 0..3 {
            self.key("shift-tab", cx).await?;
            rows.push(self.focused(cx)?.ok_or("Shift+Tab left the sidebar")?);
        }
        rows.reverse();
        self.key("enter", cx).await?;
        self.settled(cx).await?;
        ensure(
            self.page_now(cx)? == Page::Library,
            "the first row of the sidebar does not open the library",
        )?;
        Ok(rows)
    }

    pub(super) async fn nav(&self, cx: &mut AsyncApp) -> Check {
        let rows = self.nav_rows(cx).await?;
        let clicks = [
            (TEMPLATES, 1, Page::Templates),
            (TRACKER, 2, Page::Tracker),
            (WORKSPACE, 0, Page::Library),
            (TEMPLATES, 1, Page::Templates),
        ];
        for ((x, y), at, page) in clicks {
            self.click(x, y, cx).await?;
            self.settled(cx).await?;
            ensure(
                !self.update(cx, |_, window, _| window.last_input_was_keyboard())?,
                "a click alone shows the ring",
            )?;
            // The ring shows with the next key.
            self.key("shift", cx).await?;
            self.draw(&format!("nav-{page:?}"), cx).await?;
            ensure(
                self.page_now(cx)? == page,
                &format!("a click did not open {page:?}"),
            )?;
            let now = self.focused(cx)?;
            let left = rows.iter().position(|row| Some(row) == now.as_ref());
            ensure(
                left == Some(at),
                &format!("after a click that opened {page:?} the focus is on row {left:?}"),
            )?;
        }
        self.tabs_on_from(&rows, cx).await
    }

    /// After a click on Templates, Tab goes to the row below, then over the
    /// rest of the sidebar and its edge to the page.
    async fn tabs_on_from(&self, rows: &[FocusHandle], cx: &mut AsyncApp) -> Check {
        self.key("tab", cx).await?;
        ensure(
            self.focused(cx)?.as_ref() == rows.get(2),
            "Tab after a click does not go to the next row",
        )?;
        let width =
            |cx: &mut AsyncApp| self.update(cx, |workspace, _, cx| workspace.read(cx).sidebar);
        let before = width(cx)?;
        let mut stops = 0;
        // Only the edge does something with an arrow.
        while width(cx)? == before {
            stops += 1;
            ensure(stops < 9, "Tab does not come to the edge of the sidebar")?;
            self.key("tab", cx).await?;
            self.key("right", cx).await?;
        }
        self.draw("nav-edge", cx).await?;
        self.key("left", cx).await?;
        let edge = self.focused(cx)?;
        self.key("tab", cx).await?;
        let page = self.focused(cx)?;
        ensure(
            page.is_some() && page != edge && !rows.iter().any(|row| Some(row) == page.as_ref()),
            "Tab does not go from the edge to the page",
        )?;
        self.key("shift-tab", cx).await?;
        ensure(
            self.focused(cx)? == edge,
            "Shift+Tab does not go back to the edge",
        )
    }
}
