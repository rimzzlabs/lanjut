//! The block of the page that has the focus while no text is open. A letter
//! goes only where the ring is, and the ring is always in view.

use lanjut_core::edit;
use lanjut_core::page_text::{Address, write_line};
use lanjut_core::registry::SectionKind;

use super::*;
use crate::editor::page_text::Arrival;

impl Smoke {
    pub(super) async fn page_rest(&self, cx: &mut AsyncApp) -> Check {
        self.settled(cx).await?;
        self.ring_after_mouse(cx).await?;
        self.ring_in_view(cx).await?;
        self.ring_comes_back(cx).await?;
        self.ring_after_panel(cx).await?;
        self.close_stays(cx).await?;
        self.ring_over_pages(cx).await
    }

    fn ring(&self, cx: &mut AsyncApp) -> Check<Option<Address>> {
        self.act(cx, |editor, window, cx| editor.page_ring(window, cx))
    }

    /// The ring shows, and all of its line is inside the view of the pages.
    fn ring_shows(&self, after: &str, cx: &mut AsyncApp) -> Check<Address> {
        let ring = self.ring(cx)?;
        let ring = ring.ok_or_else(|| format!("no ring shows after {after}"))?;
        let lines = self.printed(&ring, cx)?;
        let line = lines.first().ok_or("the ring is on no page")?;
        let spot = &line.spot;
        let top = self.on_window(line.page, spot.x, spot.y, cx)?.y;
        let bottom = self.on_window(line.page, spot.x, spot.y + spot.height, cx)?;
        let view = self.act(cx, |editor, _, cx| {
            editor.preview().read(cx).scroll().bounds()
        })?;
        ensure(
            top >= view.top() && bottom.y <= view.bottom(),
            &format!("{ring:?} is out of view after {after}: {top} in {view:?}"),
        )?;
        Ok(ring)
    }

    /// Takes back all that the test typed.
    async fn as_before(&self, before: &Resume, cx: &mut AsyncApp) -> Check {
        self.key("escape", cx).await?;
        for _ in 0..6 {
            if self.now(cx)?.sections != before.sections || self.now(cx)?.header != before.header {
                self.key("ctrl-z", cx).await?;
            }
        }
        self.settled(cx).await?;
        ensure(
            self.now(cx)?.sections == before.sections && self.now(cx)?.header == before.header,
            "the undo steps do not lead back",
        )
    }

    /// A click, Escape, and Tab: the next block shows its ring, and a letter
    /// goes there, also when it comes before the next frame.
    async fn ring_after_mouse(&self, cx: &mut AsyncApp) -> Check {
        let before = self.now(cx)?;
        let title = self.entry(SectionKind::Experience, "title", cx)?;
        self.show_on_page(&title, cx).await?;
        self.click_text(&title, 0, cx).await?;
        self.key("escape", cx).await?;
        ensure(
            self.ring(cx)?.is_none(),
            "a ring shows where the mouse closed a text",
        )?;
        self.key("tab", cx).await?;
        let next = self.ring_shows("a click, Escape, and Tab", cx)?;
        ensure(next != title, "Tab stayed in its block")?;
        self.draw("page-ring", cx).await?;
        self.key("shift-tab", cx).await?;
        self.click_text(&title, 0, cx).await?;
        self.key_now("escape", cx)?;
        self.key_now("tab", cx)?;
        self.type_fast("x", cx)?;
        let opened = self.act(cx, |editor, _, _| editor.open_address().cloned())?;
        ensure(
            opened.as_ref() == Some(&next),
            &format!("a fast letter went to {opened:?}, and not to {next:?}"),
        )?;
        self.as_before(&before, cx).await
    }

    /// Tab through every block of all pages, and the arrows in one.
    async fn ring_in_view(&self, cx: &mut AsyncApp) -> Check {
        self.show_on_page(&Address::Name, cx).await?;
        self.click_text(&Address::Name, 0, cx).await?;
        self.key("escape", cx).await?;
        let mut seen: Vec<Address> = Vec::new();
        loop {
            self.key("tab", cx).await?;
            if self.ring(cx)?.is_none() {
                break;
            }
            let ring = self.ring_shows("Tab", cx)?;
            ensure(!seen.contains(&ring), "Tab came to a block twice")?;
            seen.push(ring);
        }
        let pages = self.printed(seen.last().ok_or("Tab came to no block")?, cx)?;
        ensure(
            seen.len() > 5 && pages.iter().any(|line| line.page > 0),
            "Tab did not come to the last page",
        )?;
        self.key("shift-tab", cx).await?;
        self.ring_shows("Shift+Tab", cx)?;
        for key in ["end", "home", "down", "up"] {
            self.key(key, cx).await?;
            self.ring_shows(key, cx)?;
        }
        Ok(())
    }

    /// A block whose current text is gone works again when Tab comes back.
    async fn ring_comes_back(&self, cx: &mut AsyncApp) -> Check {
        let before = self.now(cx)?;
        let company = self.entry(SectionKind::Experience, "company", cx)?;
        self.show_on_page(&company, cx).await?;
        self.click_text(&company, 0, cx).await?;
        self.key("ctrl-a", cx).await?;
        self.key("backspace", cx).await?;
        self.key("escape", cx).await?;
        self.settled(cx).await?;
        ensure(self.ring(cx)?.is_none(), "a text that is gone has a ring")?;
        self.key("tab", cx).await?;
        self.key("shift-tab", cx).await?;
        let back = self.ring_shows("the way back with Shift+Tab", cx)?;
        self.key("enter", cx).await?;
        let opened = self.act(cx, |editor, _, _| editor.open_address().cloned())?;
        ensure(
            opened == Some(back) || self.act(cx, |editor, _, _| editor.has_open_value())?,
            "Enter did not open the text with the ring",
        )?;
        self.as_before(&before, cx).await
    }

    /// Tab from an open text goes on text by text only until the focus goes
    /// somewhere else.
    async fn ring_after_panel(&self, cx: &mut AsyncApp) -> Check {
        let title = self.entry(SectionKind::Experience, "title", cx)?;
        self.show_on_page(&title, cx).await?;
        self.click_text(&title, 0, cx).await?;
        for _ in 0..8 {
            self.key("tab", cx).await?;
            if self.field(cx)?.is_none() {
                break;
            }
        }
        let date = self.ring_shows("Tab from an open text", cx)?;
        self.act(cx, |editor, window, cx| {
            gpui::Focusable::focus_handle(editor, cx).focus(window, cx);
        })?;
        self.settled(cx).await?;
        ensure(self.ring(cx)?.is_none(), "the ring stayed on the page")?;
        // Back in the same block by Tab: the next Tab leaves it.
        for _ in 0..40 {
            self.key("tab", cx).await?;
            let ring = self.ring(cx)?;
            if ring.is_some_and(|ring| same_entry(&ring, &date)) {
                break;
            }
        }
        let first = self.ring_shows("Tab from the panel", cx)?;
        ensure(same_entry(&first, &date), "Tab did not come back")?;
        self.key("tab", cx).await?;
        ensure(
            self.field(cx)?.is_none()
                && !self.ring(cx)?.is_some_and(|ring| same_entry(&ring, &date)),
            "Tab went on text by text after the focus was in the panel",
        )
    }

    /// The pages do not move when a text or a list closes, also when its start
    /// is above the view.
    async fn close_stays(&self, cx: &mut AsyncApp) -> Check {
        let body = self.entry(SectionKind::Experience, "description", cx)?;
        let date = self.entry(SectionKind::Experience, "startDate", cx)?;
        let offset = |cx: &mut AsyncApp| {
            self.act(cx, |editor, _, cx| {
                editor.preview().read(cx).scroll().offset().y
            })
        };
        for (address, from_top, by_key) in [
            (&body, 60.0, false),
            (&body, 60.0, true),
            (&date, 750.0, false),
            (&date, 20.0, true),
        ] {
            self.show_on_page(address, cx).await?;
            if by_key {
                // The ring of the keyboard, and Enter opens it.
                self.act(cx, |editor, window, cx| {
                    let texts = editor.preview().read(cx).drawn().texts.clone();
                    if let Some(text) = texts.iter().find(|text| text.address == *address) {
                        if text.spot.place.part.is_typed() {
                            let end = Arrival::End;
                            editor.open_text(text, end, false, window, cx);
                        } else {
                            editor.open_value(text, false, window, cx);
                        }
                    }
                })?;
            } else {
                let lines = self.printed(address, cx)?;
                let last = lines.last().ok_or("the text is not on the page")?;
                self.click_text(address, last.spot.start(), cx).await?;
            }
            self.settled(cx).await?;
            // The first line goes to its place, above the view for the text.
            let line = self.printed(address, cx)?;
            let line = line.first().ok_or("the text is not on the page")?;
            let y = self.on_window(line.page, 0.0, line.spot.y, cx)?.y;
            self.act(cx, |editor, _, cx| {
                editor.preview().update(cx, |preview, cx| {
                    let scroll = preview.scroll();
                    let mut offset = scroll.offset();
                    offset.y = (offset.y + px(from_top) - y).min(px(0.0));
                    scroll.set_offset(offset);
                    cx.notify();
                });
            })?;
            self.settled(cx).await?;
            let before = offset(cx)?;
            self.key("escape", cx).await?;
            self.settled(cx).await?;
            ensure(
                self.field(cx)?.is_none() && !self.act(cx, |e, _, _| e.has_open_value())?,
                "Escape did not close it",
            )?;
            ensure(
                offset(cx)? == before,
                &format!("the pages moved from {before} as {address:?} closed"),
            )?;
        }
        Ok(())
    }

    /// A list of skills over two pages is one stop with one ring.
    async fn ring_over_pages(&self, cx: &mut AsyncApp) -> Check {
        let last = self.act(cx, |editor, window, cx| {
            let mut last = None;
            editor.change(window, cx, |resume| {
                let mut all = resume.sections.iter();
                let skills = all.find(|section| section.kind() == Some(SectionKind::Skills));
                let Some(section) = skills.map(|section| section.id.clone()) else {
                    return;
                };
                for number in 0..120 {
                    let Some(entry) = edit::add_entry(resume, &section) else {
                        return;
                    };
                    let address = Address::Entry {
                        section: section.clone(),
                        entry,
                        key: "name",
                    };
                    write_line(resume, &address, &format!("A long skill, number {number}"));
                }
                // A new skill goes to the top of its list.
                let section = resume.section_of(SectionKind::Skills);
                last = section.and_then(|section| {
                    Some(Address::Entry {
                        section: section.id.clone(),
                        entry: section.entries.last()?.id.clone(),
                        key: "name",
                    })
                });
            });
            last
        })?;
        let last = last.ok_or("no skill was added")?;
        self.settled(cx).await?;
        let skill = self.entry(SectionKind::Skills, "name", cx)?;
        let pages = [&skill, &last].map(|text| {
            let lines = self.printed(text, cx);
            lines.map(|lines| lines.first().map(|line| line.page))
        });
        let [first_page, last_page] = pages;
        let (first_page, last_page) = (first_page?, last_page?);
        ensure(
            first_page.is_some() && first_page < last_page,
            &format!("the skills are on the pages {first_page:?} to {last_page:?}"),
        )?;
        self.show_on_page(&skill, cx).await?;
        self.click_text(&skill, 0, cx).await?;
        self.key("escape", cx).await?;
        self.key("end", cx).await?;
        let end = self.ring_shows("End in a list over two pages", cx)?;
        let line = self.printed(&end, cx)?;
        ensure(
            line.first().map(|line| line.page) > self.printed(&skill, cx)?.first().map(|l| l.page),
            "End did not go to the last page of the list",
        )?;
        self.draw("page-ring-two-pages", cx).await?;
        self.key("shift-tab", cx).await?;
        self.key("tab", cx).await?;
        let first = self.ring_shows("the way back into the list", cx)?;
        self.key("tab", cx).await?;
        let next = self.ring(cx)?;
        let in_list = |text: &Address| matches!((text, &skill), (Address::Entry { section: a, .. }, Address::Entry { section: b, .. }) if a == b);
        ensure(
            in_list(&first) && !next.as_ref().is_some_and(in_list),
            "the list has more than one Tab stop",
        )
    }
}

fn same_entry(one: &Address, other: &Address) -> bool {
    let of = |address: &Address| match address {
        Address::Entry { entry, .. } => Some(entry.clone()),
        _ => None,
    };
    of(one).is_some() && of(one) == of(other)
}
