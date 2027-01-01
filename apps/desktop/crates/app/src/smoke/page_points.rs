//! Sub-points on the page: a click in each printed line, the caret at its
//! letter, Tab and Shift+Tab, and a sub-point after a page break.

use lanjut_core::page_text::{Address, read_rich, write_rich};
use lanjut_core::registry::SectionKind;
use lanjut_core::rich_edit::RichText;

use super::points::shape;
use super::*;

/// The second item has no text over its list, so the page prints no line there.
const LISTS: &str = "<p>Led the team</p><ol start=\"9\"><li>Plan<ul><li>Café 👩‍💻 \
    计划<ul><li>Deep<ul><li>Deeper still</li></ul></li></ul></li><li>Second</li></ul></li>\
    <li><p></p><ul><li>Alone</li></ul></li><li>Build<p>One more text</p></li></ol>";

impl Smoke {
    async fn set_body(&self, body: &Address, html: &str, cx: &mut AsyncApp) -> Check {
        let text = RichText::from_html(html).ok_or("no text")?;
        self.act(cx, |editor, window, cx| {
            editor.change(window, cx, |resume| {
                write_rich(resume, body, &text);
            });
        })?;
        self.settled(cx).await
    }

    fn body_shape(&self, body: &Address, cx: &mut AsyncApp) -> Check<String> {
        let resume = self.now(cx)?;
        Ok(shape(&RichText::from_doc(read_rich(&resume, body))))
    }

    /// Clicks before the last letter of a printed line, and gives its words.
    async fn click_line(&self, body: &Address, index: usize, cx: &mut AsyncApp) -> Check<String> {
        let lines = self.printed(body, cx)?;
        let line = lines.get(index).ok_or_else(|| {
            let rows: Vec<_> = lines
                .iter()
                .map(|line| (line.page, line.spot.row))
                .collect();
            let text = self.body_shape(body, cx);
            format!("line {index} is not on the page: {rows:?} of {text:?}")
        })?;
        let spot = &line.spot;
        let stop = spot.stops.iter().rev().nth(1).ok_or("the line is empty")?;
        let (x, y) = (spot.x + stop.1, spot.y + spot.height / 2.0);
        let (row, col) = (spot.row, stop.0);
        self.act(cx, |editor, _, cx| {
            let preview = editor.preview().read(cx);
            let page = preview.boxes().borrow()[line.page];
            let scroll = preview.scroll();
            let scale = page.size.width / px(lanjut_core::layout::PAGE_WIDTH);
            let mut offset = scroll.offset();
            offset.y -= page.top() + px(y * scale) - scroll.bounds().center().y;
            offset.y = offset.y.min(px(0.0));
            scroll.set_offset(offset);
        })?;
        self.settled(cx).await?;
        let place = self.on_window(line.page, x, y, cx)?;
        self.click(place.x.into(), super::speed::down(place), cx)
            .await?;
        self.settled(cx).await?;
        let (text, caret) = self.page_value(cx)?;
        let start = text[..caret].rfind('\n').map_or(0, |at| at + 1);
        let now = (text[..caret].matches('\n').count(), caret - start);
        ensure(
            now == (row, col),
            &format!("a click in line {row} before byte {col} gave {now:?}"),
        )?;
        self.caret_fits(body, cx)?;
        Ok(text[start..].lines().next().unwrap_or_default().into())
    }

    pub(super) async fn page_points(&self, cx: &mut AsyncApp) -> Check {
        self.settled(cx).await?;
        let body = self.entry(SectionKind::Experience, "description", cx)?;
        self.set_body(&body, LISTS, cx).await?;
        let words = [
            "Led the team",
            "Plan",
            "Café 👩‍💻 计划",
            "Deep",
            "Deeper still",
            "Second",
            "Alone",
            "Build",
            "One more text",
        ];
        for (index, want) in words.into_iter().enumerate() {
            let line = self.click_line(&body, index, cx).await?;
            ensure(line == want, &format!("{line:?} opened, not {want:?}"))?;
            if index == 4 {
                self.draw_both("page-points", cx).await?;
            }
            self.key("escape", cx).await?;
            self.settled(cx).await?;
        }
        self.points_move(&body, cx).await?;
        self.points_over_pages(&body, cx).await
    }

    async fn points_move(&self, body: &Address, cx: &mut AsyncApp) -> Check {
        let is = |want: &str, after: &str, cx: &mut AsyncApp| {
            let now = self.body_shape(body, cx)?;
            ensure(now == want, &format!("{after} on the page gave {now:?}"))
        };
        self.set_body(body, "<ul><li>one</li><li>two</li><li>three</li></ul>", cx)
            .await?;
        self.click_line(body, 1, cx).await?;
        self.key("tab", cx).await?;
        is("- one\n  - two\n- three", "Tab", cx)?;
        self.settled(cx).await?;
        self.caret_fits(body, cx)?;
        // A letter goes where the caret is, also before the page is new.
        self.key("enter", cx).await?;
        self.type_fast("x", cx)?;
        is("- one\n  - tw\n  - xo\n- three", "Enter and a letter", cx)?;
        self.key("shift-tab", cx).await?;
        is("- one\n  - tw\n- xo\n- three", "Shift+Tab", cx)?;
        self.settled(cx).await?;
        self.caret_fits(body, cx)?;

        // At the first level it goes to the text before, and the item stays.
        self.key("shift-tab", cx).await?;
        is("- one\n  - tw\n- xo\n- three", "Shift+Tab at level 1", cx)?;
        self.leaves_list("Shift+Tab at the first level", cx)?;
        self.settled(cx).await?;
        self.click_line(body, 0, cx).await?;
        self.key("tab", cx).await?;
        is("- one\n  - tw\n- xo\n- three", "Tab in the first item", cx)?;
        self.leaves_list("Tab in the first item", cx)
    }

    /// The open text is not the list any more.
    fn leaves_list(&self, after: &str, cx: &mut AsyncApp) -> Check {
        let open = match self.field(cx)? {
            Some(field) => self.update(cx, |_, _, cx| {
                field.read(cx).text().text().contains("three")
            })?,
            None => false,
        };
        ensure(!open, &format!("{after} did not leave the text"))
    }

    async fn points_over_pages(&self, body: &Address, cx: &mut AsyncApp) -> Check {
        let points: String = (1..70).map(|at| format!("<li>Point {at}</li>")).collect();
        self.set_body(body, &format!("<ul><li>Top<ul>{points}</ul></li></ul>"), cx)
            .await?;
        let lines = self.printed(body, cx)?;
        // A long entry can start on a page of its own.
        let next = lines.iter().position(|line| line.page > lines[0].page);
        let next = next.ok_or("the sub-points are all on one page")?;
        for index in [next - 1, next, next + 1] {
            let line = self.click_line(body, index, cx).await?;
            ensure(
                line == format!("Point {index}"),
                &format!("a click in point {index} opened {line:?}"),
            )?;
        }
        self.draw("page-points-next", cx).await?;
        self.key("up", cx).await?;
        self.key("up", cx).await?;
        self.type_fast("!", cx)?;
        self.settled(cx).await?;
        self.caret_fits(body, cx)?;
        let now = self.body_shape(body, cx)?;
        let typed = now.lines().nth(next - 1).unwrap_or_default();
        ensure(
            typed.contains('!') && now.matches('!').count() == 1,
            &format!("a letter over the page break went to another line: {typed:?}"),
        )
    }
}
