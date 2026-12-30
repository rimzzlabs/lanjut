//! The values of the page that are no text: dates, levels, contacts, and the
//! address behind a name.

use lanjut_core::page_text::{Address, read_line};
use lanjut_core::registry::SectionKind;

use super::window::{size_hidden, window_number};
use super::*;
use crate::field::Field;

impl Smoke {
    /// Opens a value of the page with the pointer.
    pub(super) async fn open_page_value(&self, address: &Address, cx: &mut AsyncApp) -> Check {
        let line = self.printed(address, cx)?;
        let line = line.first().ok_or("the value is not on the page")?;
        let spot = &line.spot;
        // A value with no words shows a button at its place.
        let x = spot.x + (spot.width / 2.0).max(4.0);
        let y = spot.y + spot.height / 2.0;
        let place = self.on_window(line.page, x, y, cx)?;
        self.click(place.x.into(), super::speed::down(place.y), cx)
            .await?;
        self.settled(cx).await?;
        ensure(
            self.act(cx, |editor, _, _| editor.shows_value(address))?,
            &format!("a click did not open {address:?}"),
        )
    }

    pub(super) fn value_is_open(&self, cx: &mut AsyncApp) -> Check<bool> {
        self.act(cx, |editor, _, _| editor.has_open_value())
    }

    pub(super) async fn page_values(&self, cx: &mut AsyncApp) -> Check {
        self.settled(cx).await?;
        self.page_dates(cx).await?;
        self.page_date_keys(cx).await?;
        self.page_levels(cx).await?;
        self.page_line_link(cx).await?;
        self.page_value_keys(cx).await?;
        self.page_custom(cx).await?;
        self.page_blanked(cx).await?;
        self.page_narrow(cx).await
    }

    /// The keyboard alone opens a date, and comes back to it.
    async fn page_value_keys(&self, cx: &mut AsyncApp) -> Check {
        let start = self.entry(SectionKind::Experience, "startDate", cx)?;
        let company = self.entry(SectionKind::Experience, "company", cx)?;
        self.click_text(&company, 0, cx).await?;
        let mut found = false;
        for _ in 0..6 {
            self.key("tab", cx).await?;
            if self.field(cx)?.is_some() {
                continue;
            }
            self.key("enter", cx).await?;
            if self.act(cx, |editor, _, _| editor.shows_value(&start))? {
                found = true;
                break;
            }
            self.key("escape", cx).await?;
        }
        ensure(found, "Tab and Enter did not open a date")?;
        self.key("escape", cx).await?;
        self.draw("page-date-ring", cx).await?;
        self.key("space", cx).await?;
        ensure(
            self.act(cx, |editor, _, _| editor.shows_value(&start))?,
            "Escape did not give the focus back to the date",
        )?;
        self.key("escape", cx).await?;
        self.page_tab_after_arrow(cx).await?;
        self.page_press_closes(cx).await
    }

    /// Tab goes on text by text from a date that Tab came to. After an arrow
    /// key it leaves the block, as on the web.
    async fn page_tab_after_arrow(&self, cx: &mut AsyncApp) -> Check {
        let company = self.entry(SectionKind::Experience, "company", cx)?;
        for arrow in [false, true] {
            self.click_text(&company, 0, cx).await?;
            for _ in 0..6 {
                self.key("tab", cx).await?;
                if self.field(cx)?.is_none() {
                    break;
                }
            }
            ensure(self.field(cx)?.is_none(), "Tab did not come to a date")?;
            if arrow {
                self.key("right", cx).await?;
                self.key("left", cx).await?;
            }
            let mut opened = false;
            for _ in 0..3 {
                self.key("tab", cx).await?;
                opened |= self.field(cx)?.is_some();
            }
            ensure(
                opened != arrow,
                &format!("Tab after a date, with an arrow key {arrow}: a text open {opened}"),
            )?;
        }
        Ok(())
    }

    /// A click beside the texts closes the form of a link, and nothing more.
    async fn page_press_closes(&self, cx: &mut AsyncApp) -> Check {
        let company = self.entry(SectionKind::Experience, "company", cx)?;
        for form in [true, false] {
            self.click_text(&company, 0, cx).await?;
            if form {
                self.key("ctrl-k", cx).await?;
                ensure(
                    self.act(cx, |editor, _, _| editor.has_page_form())?,
                    "Ctrl+K did not open the address of a company",
                )?;
            }
            // In the margin beside that text, which is in view.
            let line = self.printed(&company, cx)?;
            let line = line.first().ok_or("the company is not on the page")?;
            let place = self.on_window(line.page, 4.0, line.spot.y, cx)?;
            self.click(place.x.into(), super::speed::down(place.y), cx)
                .await?;
            self.settled(cx).await?;
            ensure(
                self.field(cx)?.is_none() == form
                    && !self.act(cx, |editor, _, _| editor.has_page_form())?,
                &format!("a click beside the texts, with a form {form}"),
            )?;
        }
        self.key("escape", cx).await
    }

    /// The title of a custom section is a text, with its own limit.
    async fn page_custom(&self, cx: &mut AsyncApp) -> Check {
        let id = self.act(cx, |editor, window, cx| {
            let mut id = String::new();
            editor.change(window, cx, |resume| {
                id = lanjut_core::edit::add_custom_section(resume, true, "Extra");
                lanjut_core::edit::add_entry(resume, &id);
                let section = resume.sections.iter().find(|section| section.id == id);
                let entry = section.and_then(|section| section.entries.first());
                let title = entry.map(|entry| Address::Entry {
                    section: id.clone(),
                    entry: entry.id.clone(),
                    key: "title",
                });
                if let Some(title) = title {
                    lanjut_core::page_text::write_line(resume, &title, "One");
                }
            });
            id
        })?;
        self.settled(cx).await?;
        let title = Address::SectionTitle(id);
        self.show_on_page(&title, cx).await?;
        self.click_text(&title, 5, cx).await?;
        for _ in 0..3 {
            self.type_fast("abcdefghijklmnopqrstuvwxyz", cx)?;
        }
        let long = self.line_value(&title, cx)?;
        ensure(
            long.len() == 50 && long.starts_with("Extraabc"),
            "the title of a section did not stop at its limit",
        )?;
        self.key("escape", cx).await?;
        self.key("ctrl-z", cx).await?;
        self.key("ctrl-z", cx).await?;
        self.show_on_page(&Address::Name, cx).await
    }

    /// An entry that the person empties keeps its place, and its words.
    async fn page_blanked(&self, cx: &mut AsyncApp) -> Check {
        let name = self.entry(SectionKind::Languages, "name", cx)?;
        let level = self.entry(SectionKind::Languages, "level", cx)?;
        self.act(cx, |editor, window, cx| {
            editor.change(window, cx, |resume| {
                lanjut_core::page_text::write_line(resume, &level, "");
            });
        })?;
        self.settled(cx).await?;
        self.show_on_page(&name, cx).await?;
        self.click_text(&name, 0, cx).await?;
        self.key("ctrl-a", cx).await?;
        self.key("backspace", cx).await?;
        self.key("escape", cx).await?;
        self.settled(cx).await?;
        self.draw("page-blanked", cx).await?;
        ensure(
            self.line_value(&name, cx)?.is_empty() && !self.printed(&name, cx)?.is_empty(),
            "an entry that was emptied on the page lost its place",
        )?;
        for _ in 0..2 {
            self.key("ctrl-z", cx).await?;
        }
        self.show_on_page(&Address::Name, cx).await
    }

    /// Below the width of the web app the page only shows.
    async fn page_narrow(&self, cx: &mut AsyncApp) -> Check {
        let title = self.entry(SectionKind::Experience, "title", cx)?;
        self.click_text(&title, 0, cx).await?;
        let number = self.update(cx, |_, window, _| window_number(window))??;
        for (width, on) in [(WIDTH - 240, false), (WIDTH, true)] {
            size_hidden(number, width, HEIGHT)?;
            cx.background_executor()
                .timer(Duration::from_millis(100))
                .await;
            self.settled(cx).await?;
            ensure(
                self.act(cx, |editor, _, _| editor.edits_page())? == on
                    && self.field(cx)?.is_none(),
                "the width of the window did not turn the page on or off",
            )?;
        }
        Ok(())
    }

    /// The keys of a date list: the present item, the months, and the years.
    async fn page_date_keys(&self, cx: &mut AsyncApp) -> Check {
        let end = self.entry(SectionKind::Experience, "endDate", cx)?;
        let before = self.now(cx)?;
        let present = read_line(&before, &end).unwrap_or_default();
        let oldest = "Jan 1970";
        let steps: [(&[&'static str], &str); 7] = [
            (&["enter"], ""),
            (&["space"], &present),
            (&["down", "enter"], "Jan"),
            (&["up", "enter"], &present),
            (&["up", "enter"], "1970"),
            (&["down", "down", "enter"], oldest),
            (&["home", "enter"], &present),
        ];
        self.open_page_value(&end, cx).await?;
        for (keys, wanted) in steps {
            for key in keys {
                self.key(key, cx).await?;
            }
            let now = self.line_value(&end, cx)?;
            ensure(
                now == wanted && self.value_is_open(cx)?,
                &format!("{keys:?} in a date list gave {now}, and not {wanted}"),
            )?;
        }
        self.draw("page-date-keys", cx).await?;
        self.key("escape", cx).await?;
        for _ in 0..12 {
            if self.now(cx)?.sections != before.sections {
                self.key("ctrl-z", cx).await?;
            }
        }
        ensure(
            self.now(cx)?.sections == before.sections,
            "the undo steps of a date list do not lead back",
        )?;
        self.settled(cx).await
    }

    async fn page_dates(&self, cx: &mut AsyncApp) -> Check {
        let end = self.entry(SectionKind::Experience, "endDate", cx)?;
        let start = self.entry(SectionKind::Experience, "startDate", cx)?;
        let before = self.now(cx)?;
        self.open_page_value(&end, cx).await?;
        self.draw("page-date", cx).await?;
        // The first item says that the work goes on. A click takes that back.
        let place = self.act(cx, |editor, _, _| editor.value_place())?;
        let place = place.ok_or("the list has no place")?;
        let (x, y) = (
            f32::from(place.x) - 60.0,
            super::speed::down(place.y) + 20.0,
        );
        self.click(x, y, cx).await?;
        self.settled(cx).await?;
        ensure(
            self.line_value(&end, cx)?.is_empty() && self.value_is_open(cx)?,
            "the present item did not change the date, or closed the list",
        )?;
        self.draw("page-date-empty", cx).await?;
        self.click(x, y, cx).await?;
        ensure(
            self.line_value(&end, cx)? == read_line(&before, &end).unwrap_or_default(),
            "the present item did not come back",
        )?;
        self.key("escape", cx).await?;
        ensure(!self.value_is_open(cx)?, "Escape did not close the list")?;
        self.open_page_value(&start, cx).await?;
        // A click on the page only closes the list.
        let title = self.entry(SectionKind::Experience, "title", cx)?;
        self.click_text(&title, 0, cx).await?;
        ensure(
            !self.value_is_open(cx)? && self.field(cx)?.is_none(),
            "a click beside a list did more than close it",
        )?;
        while self.now(cx)?.sections != before.sections {
            self.key("ctrl-z", cx).await?;
        }
        // An entry with no dates offers one control, and then one for the end.
        self.act(cx, |editor, window, cx| {
            editor.change(window, cx, |resume| {
                lanjut_core::page_text::write_line(resume, &start, "");
                lanjut_core::page_text::write_line(resume, &end, "");
            });
        })?;
        self.settled(cx).await?;
        self.click_text(&title, 0, cx).await?;
        self.draw("page-add-date", cx).await?;
        self.key("escape", cx).await?;
        let offers = |smoke: &Self, address: &Address, cx: &mut AsyncApp| {
            let lines = smoke.printed(address, cx)?;
            smoke.act(cx, |editor, _, _| {
                lines.iter().any(|line| editor.is_offered(line))
            })
        };
        ensure(
            offers(self, &start, cx)? && !offers(self, &end, cx)?,
            "an entry with no dates does not offer exactly one",
        )?;
        self.key("ctrl-z", cx).await?;
        self.settled(cx).await
    }

    async fn page_levels(&self, cx: &mut AsyncApp) -> Check {
        let level = self.entry(SectionKind::Languages, "level", cx);
        let level = level.or_else(|_| self.entry(SectionKind::Skills, "level", cx))?;
        // A template that prints the levels.
        let before = self.line_value(&level, cx)?;
        let shows = !self.printed(&level, cx)?.is_empty();
        ensure(shows, "no level is on the page")?;
        self.show_on_page(&level, cx).await?;
        self.open_page_value(&level, cx).await?;
        self.draw("page-level", cx).await?;
        self.key("down", cx).await?;
        self.draw("page-level-down", cx).await?;
        self.key("enter", cx).await?;
        self.settled(cx).await?;
        ensure(
            self.line_value(&level, cx)? != before && !self.value_is_open(cx)?,
            "the arrow keys and Enter did not choose another level",
        )?;
        self.key("ctrl-z", cx).await?;
        ensure(
            self.line_value(&level, cx)? == before,
            "one undo did not take the level back",
        )?;
        self.show_on_page(&Address::Name, cx).await
    }

    /// Scrolls the pages until a text is in the middle.
    pub(super) async fn show_on_page(&self, address: &Address, cx: &mut AsyncApp) -> Check {
        let line = self.printed(address, cx)?;
        let line = line
            .first()
            .ok_or_else(|| format!("{address:?} is not on the page"))?;
        let place = self.on_window(line.page, line.spot.x, line.spot.y, cx)?;
        self.act(cx, |editor, _, cx| {
            editor.preview().update(cx, |preview, cx| {
                let scroll = preview.scroll();
                let mut offset = scroll.offset();
                offset.y = (offset.y + px(400.0) - place.y).min(px(0.0));
                scroll.set_offset(offset);
                cx.notify();
            });
        })?;
        self.settled(cx).await
    }

    async fn page_line_link(&self, cx: &mut AsyncApp) -> Check {
        let company = self.entry(SectionKind::Experience, "company", cx)?;
        let website = self.entry(SectionKind::Experience, "website", cx)?;
        let before = self.line_value(&website, cx)?;
        self.click_text(&company, 2, cx).await?;
        self.draw("page-line-link", cx).await?;
        self.key("ctrl-k", cx).await?;
        self.settled(cx).await?;
        self.draw("page-line-link-form", cx).await?;
        self.key("end", cx).await?;
        self.type_fast("x", cx)?;
        let after = self.line_value(&website, cx)?;
        ensure(
            after == format!("{before}x"),
            &format!("Ctrl+K did not open the address behind a name: {after}"),
        )?;
        let shown = self.act(cx, |editor, _, cx| {
            editor.inputs.iter().any(|(field, (input, _))| {
                matches!((field, input), (Field::Entry { key: "website", .. }, Input::Line(state))
                    if state.read(cx).value().ends_with('x'))
            })
        })?;
        ensure(
            shown
                || !matches!(
                    self.act(cx, |editor, _, _| editor.part.clone())?,
                    Some(Part::Section(_))
                ),
            "the side panel did not follow the address",
        )?;
        self.key("enter", cx).await?;
        self.type_fast("Q", cx)?;
        ensure(
            self.line_value(&company, cx)?.contains('Q'),
            "Enter did not give the focus back to the name",
        )?;
        self.key("escape", cx).await
    }
}
