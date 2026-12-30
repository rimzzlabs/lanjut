//! The mark of the page in the sidebar is exactly its row: from edge to edge,
//! on each page, with the sidebar open and folded.

use gpui::Bounds;

use super::*;
use crate::mark::Drawn;
use crate::workspace::Page;

const PAGES: [Page; 4] = [
    Page::Library,
    Page::Templates,
    Page::Tracker,
    Page::Feedback,
];

impl Smoke {
    fn walk_to(&self, page: Page, cx: &mut AsyncApp) -> Check {
        self.update(cx, |workspace, window, cx| {
            workspace.update(cx, |workspace, cx| match page {
                Page::Templates => workspace.show_templates(window, cx),
                Page::Tracker => workspace.show_tracker(window, cx),
                Page::Feedback => workspace.show_feedback(window, cx),
                _ => workspace.close(window, cx),
            });
        })
    }

    fn page_mark(&self, cx: &mut AsyncApp) -> Check<(f32, f32, f32, f32)> {
        let mark = self.update(cx, |_, _, cx| {
            let marks = &cx.global::<Drawn>().0;
            marks.get("page-mark").copied()
        })?;
        let Bounds { origin, size } = mark.ok_or("the sidebar has no mark")?;
        Ok((
            origin.x.into(),
            super::speed::down(origin.y),
            size.width.into(),
            size.height.into(),
        ))
    }

    /// A press in the first and in the last corner of the mark goes to its
    /// page, so the mark is not larger than the row either.
    async fn mark_is_the_row(&self, page: Page, space: f32, cx: &mut AsyncApp) -> Check {
        self.walk_to(page, cx)?;
        self.rest(cx).await?;
        let (left, top, width, height) = self.page_mark(cx)?;
        let name = page.name();
        let snap = self.snap(cx)?;
        ensure(
            (left - 8.0).abs() < 0.1 + snap && (width - (space - 16.0)).abs() < 0.6 + snap,
            &format!("the mark of {name} is at {left} and {width} wide, in {space}"),
        )?;
        ensure(
            (height - 32.0).abs() < 0.1 + snap,
            &format!("the mark of {name} is {height} high"),
        )?;
        let away = if page == Page::Library {
            Page::Tracker
        } else {
            Page::Library
        };
        for (x, y) in [
            (left + 3.0, top + 3.0),
            (left + width - 3.0, top + height - 3.0),
        ] {
            self.walk_to(away, cx)?;
            self.rest(cx).await?;
            self.click(x, y, cx).await?;
            let now = self.update(cx, |workspace, _, cx| workspace.read(cx).page)?;
            ensure(now == page, &format!("a corner of the mark misses {name}"))?;
        }
        Ok(())
    }

    pub(super) async fn marks(&self, cx: &mut AsyncApp) -> Check {
        self.update(cx, |_, _, cx| cx.set_global(Drawn::default()))?;
        for folded in [true, false] {
            self.go(cx, |workspace, _, cx| {
                workspace.folded = folded;
                cx.notify();
            })?;
            self.film(&format!("sidebar-{folded}"), 24, cx).await?;
            self.rest(cx).await?;
            let space = self.update(cx, |workspace, window, cx| {
                workspace.read(cx).sidebar_space(window)
            })?;
            for page in PAGES {
                self.mark_is_the_row(page, space, cx).await?;
                let name = format!("mark-{}-{folded}", page as usize);
                self.picture(&name, cx)?;
            }
        }
        Ok(())
    }
}
