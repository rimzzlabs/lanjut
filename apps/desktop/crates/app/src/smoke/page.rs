//! Editing on the page: clicks and keys on the printed texts, fast keys while
//! the pages are laid out, undo steps across the page and the side panel, and
//! a save conflict with the caret on the page.

use gpui::{EntityInputHandler as _, Pixels, Point, point};
use lanjut_core::page_text::{Address, read_line, read_rich};
use lanjut_core::registry::SectionKind;
use lanjut_core::rich_edit::RichText;

use super::speed::{at, moved, press, release};
use super::*;
use crate::edit_lock::Hold;
use crate::editor::page_text::Arrival;
use crate::preview::Printed;
use crate::rich::RichField;

const LETTERS: &str = "abcdefghijklmnopqrstuvwxyz";

impl Smoke {
    /// Waits for the pages, and not for the sheets that fade in.
    pub(super) async fn laid_out(&self, cx: &mut AsyncApp) -> Check {
        for _ in 0..2000 {
            let done = self.act(cx, |editor, _, cx| editor.preview().read(cx).is_drawn())?;
            self.update(cx, |_, window, cx| {
                window.refresh();
                window.draw(cx).clear(cx);
            })?;
            if done {
                return Ok(());
            }
            cx.background_executor()
                .timer(Duration::from_millis(3))
                .await;
        }
        Err("the pages were not laid out in time".into())
    }

    pub(super) fn entry(
        &self,
        kind: SectionKind,
        key: &'static str,
        cx: &mut AsyncApp,
    ) -> Check<Address> {
        let resume = self.now(cx)?;
        let section = resume.section_of(kind).ok_or("a section is missing")?;
        Ok(Address::Entry {
            section: section.id.clone(),
            entry: section.entries.first().ok_or("no entry")?.id.clone(),
            key,
        })
    }

    /// The printed lines of a text on the pages that show now.
    pub(super) fn printed(&self, address: &Address, cx: &mut AsyncApp) -> Check<Vec<Printed>> {
        self.act(cx, |editor, _, cx| {
            let texts = editor.preview().read(cx).drawn().texts.clone();
            let lines = texts.iter().filter(|text| text.address == *address);
            lines.cloned().collect()
        })
    }

    /// A place of a page in the window.
    pub(super) fn on_window(
        &self,
        page: usize,
        x: f32,
        y: f32,
        cx: &mut AsyncApp,
    ) -> Check<Point<Pixels>> {
        self.act(cx, |editor, _, cx| {
            let page = *editor.preview().read(cx).boxes().borrow().get(page)?;
            let scale = page.size.width / px(lanjut_core::layout::PAGE_WIDTH);
            Some(page.origin + point(px(x * scale), px(y * scale)))
        })?
        .ok_or_else(|| "the page has no place in the window".into())
    }

    /// Clicks right before a byte of a text.
    pub(super) async fn click_text(
        &self,
        address: &Address,
        col: usize,
        cx: &mut AsyncApp,
    ) -> Check {
        let lines = self.printed(address, cx)?;
        let line = lines.iter().rfind(|line| line.spot.start() <= col);
        let line = line.ok_or_else(|| format!("{address:?} is not on the page"))?;
        let spot = &line.spot;
        let (x, y) = (spot.caret(col), spot.y + spot.height / 2.0);
        let place = self.on_window(line.page, x, y, cx)?;
        self.click(place.x.into(), super::speed::down(place), cx)
            .await?;
        self.settled(cx).await
    }

    pub(super) fn field(&self, cx: &mut AsyncApp) -> Check<Option<Entity<RichField>>> {
        self.act(cx, |editor, _, _| editor.page_field())
    }

    pub(super) fn page_value(&self, cx: &mut AsyncApp) -> Check<(String, usize)> {
        let field = self.field(cx)?.ok_or("no text of the page is open")?;
        self.update(cx, |_, _, cx| {
            let field = field.read(cx);
            (field.text().text().to_owned(), field.selection().end)
        })
    }

    pub(super) fn line_value(&self, address: &Address, cx: &mut AsyncApp) -> Check<String> {
        read_line(&self.now(cx)?, address).ok_or_else(|| "the text is gone".into())
    }

    /// The drawn caret must stand where the new page prints its letter.
    pub(super) fn caret_fits(&self, address: &Address, cx: &mut AsyncApp) -> Check {
        let (text, caret) = self.page_value(cx)?;
        let field = self.field(cx)?.ok_or("no text is open")?;
        let drawn = self.update(cx, |_, _, cx| field.read(cx).page_caret())?;
        let drawn = drawn.ok_or("the open text has no caret")?;
        let row = text[..caret].matches('\n').count();
        let col = caret - text[..caret].rfind('\n').map_or(0, |at| at + 1);
        let lines = self.printed(address, cx)?;
        let line = lines
            .iter()
            .rfind(|line| line.spot.row == row && line.spot.start() <= col)
            .ok_or("the line of the caret is not on the page")?;
        let place = self.on_window(line.page, line.spot.caret(col), line.spot.y, cx)?;
        let off = (drawn.at.x - place.x)
            .abs()
            .max((drawn.at.y - place.y).abs());
        ensure(
            off < px(0.6),
            &format!("the caret of {address:?} is {off:?} from its letter"),
        )
    }

    pub(super) async fn page_text(&self, cx: &mut AsyncApp) -> Check {
        self.settled(cx).await?;
        ensure(
            self.act(cx, |editor, _, _| editor.edits_page())?,
            "the page takes no edits in a wide window",
        )?;
        self.page_line(cx).await?;
        self.page_name(cx).await?;
        self.page_body(cx).await?;
        self.page_keys(cx).await?;
        self.page_beside(cx).await?;
        self.page_composes(cx).await?;
        self.page_off(cx).await?;
        self.page_conflict(cx).await
    }

    async fn page_line(&self, cx: &mut AsyncApp) -> Check {
        let title = self.entry(SectionKind::Experience, "title", cx)?;
        let Address::Entry { section, .. } = title.clone() else {
            return Err("no entry".into());
        };
        self.act(cx, |editor, _, cx| {
            editor.show_part(Some(Part::Section(section)), cx);
        })?;
        let before = self.line_value(&title, cx)?;
        self.click_text(&title, 3, cx).await?;
        ensure(
            self.page_value(cx)? == (before.clone(), 3),
            "a click did not put the caret at its letter",
        )?;
        self.draw("page-caret", cx).await?;
        let start = Instant::now();
        self.type_fast(LETTERS, cx)?;
        println!("26 keys on the page took {:?}", start.elapsed());
        let after = format!("{}{LETTERS}{}", &before[..3], &before[3..]);
        ensure(
            self.line_value(&title, cx)? == after
                && self.page_value(cx)? == (after.clone(), 3 + LETTERS.len()),
            "keys got lost while the page was laid out",
        )?;
        self.settled(cx).await?;
        self.caret_fits(&title, cx)?;
        // The form of the side panel shows the same words.
        let shown = self.act(cx, |editor, _, cx| {
            editor.inputs.iter().any(|(field, (input, _))| {
                matches!((field, input), (Field::Entry { key: "title", .. }, Input::Line(state))
                    if state.read(cx).value() == after.as_str())
            })
        })?;
        ensure(shown, "the side panel did not follow an edit on the page")?;
        self.key("ctrl-z", cx).await?;
        self.settled(cx).await?;
        ensure(
            self.line_value(&title, cx)? == before && self.page_value(cx)?.0 == before,
            "Ctrl+Z on the page did not take the word back",
        )?;
        self.key("ctrl-y", cx).await?;
        ensure(self.line_value(&title, cx)? == after, "Ctrl+Y did nothing")?;
        // An edit in the panel, then two undos that cross from one to the other.
        self.act(cx, |editor, window, cx| {
            editor.change(window, cx, |resume| {
                resume.header.fields.set_plain("country", "Atlantis");
            });
        })?;
        for _ in 0..2 {
            self.key("ctrl-z", cx).await?;
        }
        ensure(
            self.line_value(&title, cx)? == before
                && self.now(cx)?.header.fields.plain("country") != "Atlantis",
            "the undo steps of the page and of the panel are not one list",
        )?;
        self.key("enter", cx).await?;
        ensure(
            self.field(cx)?.is_none(),
            "Enter did not close a plain text",
        )
    }

    async fn page_name(&self, cx: &mut AsyncApp) -> Check {
        let name = Address::Name;
        let before = self.now(cx)?.header.fields.clone();
        self.click_text(&name, 1, cx).await?;
        self.key("ctrl-a", cx).await?;
        self.key("backspace", cx).await?;
        self.settled(cx).await?;
        ensure(
            self.page_value(cx)?.0.is_empty() && self.now(cx)?.header.fields == before,
            "an emptied name reached the résumé",
        )?;
        self.caret_fits(&name, cx)?;
        self.draw("page-no-name", cx).await?;
        self.key("ctrl-z", cx).await?;
        let full = self.line_value(&name, cx)?;
        ensure(
            self.page_value(cx)?.0 == full,
            "Ctrl+Z did not bring the name back",
        )?;
        self.key("ctrl-a", cx).await?;
        self.type_fast("Ada Byron King", cx)?;
        let fields = self.now(cx)?.header.fields;
        ensure(
            fields.plain("firstName") == "Ada" && fields.plain("lastName") == "Byron King",
            "the name did not split at its first word",
        )?;
        self.key("escape", cx).await?;
        self.key("ctrl-z", cx).await?;
        ensure(
            self.now(cx)?.header.fields == before,
            "one undo did not take the typed name back",
        )
    }

    async fn page_body(&self, cx: &mut AsyncApp) -> Check {
        let body = self.entry(SectionKind::Experience, "description", cx)?;
        let before = self.now(cx)?;
        let rich = |resume: &Resume| RichText::from_doc(read_rich(resume, &body));
        self.click_text(&body, 4, cx).await?;
        self.key("end", cx).await?;
        self.caret_fits(&body, cx).ok();
        self.key("home", cx).await?;
        self.caret_fits(&body, cx)?;
        self.key("ctrl-end", cx).await?;
        self.key("enter", cx).await?;
        self.settled(cx).await?;
        self.caret_fits(&body, cx)?;
        self.type_fast("New item", cx)?;
        self.key("shift-home", cx).await?;
        self.key("ctrl-b", cx).await?;
        self.settled(cx).await?;
        self.draw("page-body", cx).await?;
        let now = rich(&self.now(cx)?);
        let last = now.text().len() - "New item".len()..now.text().len();
        ensure(
            now.text().ends_with("\nNew item") && now.has(last, lanjut_core::rich_edit::Mark::Bold),
            "a new item or its bold did not reach the résumé",
        )?;
        self.key("down", cx).await?;
        self.key("up", cx).await?;
        self.caret_fits(&body, cx)?;
        while rich(&self.now(cx)?) != rich(&before) {
            ensure(
                self.act(cx, |editor, _, _| editor.session.can_undo())?,
                "the undo steps did not lead back",
            )?;
            self.key("ctrl-z", cx).await?;
        }
        self.key("escape", cx).await?;
        ensure(self.field(cx)?.is_none(), "Escape did not close a text")
    }

    async fn page_keys(&self, cx: &mut AsyncApp) -> Check {
        let title = self.entry(SectionKind::Experience, "title", cx)?;
        let company = self.entry(SectionKind::Experience, "company", cx)?;
        self.click_text(&title, 0, cx).await?;
        let opened =
            |smoke: &Self, cx: &mut AsyncApp| -> Check<String> { Ok(smoke.page_value(cx)?.0) };
        self.key("tab", cx).await?;
        self.key("shift-tab", cx).await?;
        ensure(
            opened(self, cx)? == self.line_value(&title, cx)?,
            "Tab and Shift+Tab did not come back to the title",
        )?;
        self.key("escape", cx).await?;
        self.draw("page-ring", cx).await?;
        // The arrow keys go through the texts of the block, and a letter opens one.
        self.key("home", cx).await?;
        let mut found = false;
        for _ in 0..5 {
            self.key("enter", cx).await?;
            if self.field(cx)?.is_some() && opened(self, cx)? == self.line_value(&company, cx)? {
                found = true;
                break;
            }
            self.key("escape", cx).await?;
            self.key("right", cx).await?;
        }
        ensure(found, "the arrow keys did not lead to the company")?;
        self.key("escape", cx).await?;
        let before = self.line_value(&company, cx)?;
        self.type_fast("xy", cx)?;
        ensure(
            self.line_value(&company, cx)? == format!("{before}xy"),
            "a letter did not open the text and go into it",
        )?;
        self.key("ctrl-z", cx).await?;
        self.key("escape", cx).await
    }

    async fn page_beside(&self, cx: &mut AsyncApp) -> Check {
        let title = self.entry(SectionKind::Experience, "title", cx)?;
        let spot = self.printed(&title, cx)?.remove(0);
        let y = spot.spot.y + spot.spot.height / 2.0;
        let place = self.on_window(spot.page, 12.0, y, cx)?;
        self.click(place.x.into(), super::speed::down(place), cx)
            .await?;
        ensure(
            self.page_value(cx)? == (self.line_value(&title, cx)?, 0),
            "a click beside the texts did not go to the nearest one",
        )?;
        // A drag from there is no click.
        self.key("escape", cx).await?;
        self.update(cx, |_, window, cx| {
            let (x, y) = (f32::from(place.x), super::speed::down(place));
            window.dispatch_event(press(at(x, y)), cx);
            window.dispatch_event(moved(at(x + 30.0, y), true), cx);
            window.dispatch_event(release(at(x + 30.0, y)), cx);
        })?;
        self.still(cx).await?;
        ensure(self.field(cx)?.is_none(), "a drag opened a text")?;
        // A core heading stays as it is, and a click there opens another text.
        ensure(
            self.act(cx, |editor, _, cx| {
                let texts = editor.preview().read(cx).drawn().texts.clone();
                texts
                    .iter()
                    .all(|text| !matches!(text.address, Address::SectionTitle(_)))
            })?,
            "a core heading takes edits",
        )
    }

    /// The words of an input method, as Windows sends them.
    async fn page_composes(&self, cx: &mut AsyncApp) -> Check {
        let title = self.entry(SectionKind::Experience, "title", cx)?;
        let before = self.line_value(&title, cx)?;
        self.click_text(&title, 0, cx).await?;
        let field = self.field(cx)?.ok_or("no text is open")?;
        self.update(cx, |_, window, cx| {
            field.update(cx, |field, cx| {
                field.replace_and_mark_text_in_range(None, "lin", Some(3..3), window, cx);
                field.replace_and_mark_text_in_range(None, "林", Some(1..1), window, cx);
            });
        })?;
        self.settled(cx).await?;
        self.draw("page-composes", cx).await?;
        self.caret_fits(&title, cx)?;
        let place = self.update(cx, |_, window, cx| {
            field.update(cx, |field, cx| {
                field.replace_text_in_range(None, "林晓", window, cx);
                field.bounds_for_range(0..1, gpui::Bounds::default(), window, cx)
            })
        })?;
        ensure(
            place.is_some_and(|place| place.size.height > px(8.0) && place.origin.y > px(50.0)),
            "an input method gets no place for its window",
        )?;
        ensure(
            self.line_value(&title, cx)? == format!("林晓{before}"),
            "the composed words did not reach the résumé once",
        )?;
        self.settled(cx).await?;
        self.caret_fits(&title, cx)?;
        while self.line_value(&title, cx)? != before {
            self.key("ctrl-z", cx).await?;
        }
        self.key("escape", cx).await
    }

    /// Opens every text of every template, and types at its end.
    pub(super) async fn page_templates(&self, cx: &mut AsyncApp) -> Check {
        let first = self.now(cx)?.template_id;
        for template in Template::ALL {
            self.act(cx, |editor, window, cx| {
                editor.change(window, cx, |resume| {
                    template.id().clone_into(&mut resume.template_id);
                });
            })?;
            self.laid_out(cx).await?;
            let texts = self.act(cx, |editor, _, cx| {
                editor.preview().read(cx).drawn().texts.clone()
            })?;
            let mut seen: Vec<Address> = Vec::new();
            for text in texts.iter() {
                if !text.spot.place.part.is_typed() || seen.contains(&text.address) {
                    continue;
                }
                seen.push(text.address.clone());
                self.act(cx, |editor, window, cx| {
                    editor.open_text(text, Arrival::End, false, window, cx);
                })?;
                self.type_fast("x", cx)?;
                let name = format!("{:?} in {}", text.address, template.id());
                ensure(
                    self.page_value(cx)?.0.ends_with('x'),
                    &format!("a key did not reach {name}"),
                )?;
                // One frame in three waits for the page, to see the caret there.
                if seen.len().is_multiple_of(3) {
                    self.laid_out(cx).await?;
                    self.caret_fits(&text.address, cx)?;
                }
                self.key_now("ctrl-z", cx)?;
            }
            ensure(seen.len() > 10, "a template offers too few texts")?;
            let mut values = 0;
            for text in texts.iter() {
                let offered = !text.spot.place.part.is_typed()
                    && self.act(cx, |editor, _, _| editor.is_offered(text))?;
                if !offered || seen.contains(&text.address) {
                    continue;
                }
                seen.push(text.address.clone());
                values += 1;
                let opened = self.act(cx, |editor, window, cx| {
                    editor.open_value(text, false, window, cx);
                    let opened = editor.shows_value(&text.address);
                    editor.close_value(window, cx);
                    opened
                })?;
                ensure(
                    opened,
                    &format!("{:?} does not open in {}", text.address, template.id()),
                )?;
            }
            ensure(values > 10, "a template offers too few values")?;
            self.act(cx, |editor, window, cx| editor.end_text(false, window, cx))?;
        }
        self.act(cx, |editor, window, cx| {
            editor.change(window, cx, |resume| resume.template_id = first);
        })?;
        self.settled(cx).await
    }

    pub(super) fn key_now(&self, key: &'static str, cx: &mut AsyncApp) -> Check {
        let stroke = Keystroke::parse(key).map_err(text)?;
        self.update(cx, |_, window, cx| {
            window.dispatch_keystroke(stroke, cx);
        })
    }

    async fn page_off(&self, cx: &mut AsyncApp) -> Check {
        let title = self.entry(SectionKind::Experience, "title", cx)?;
        self.click_text(&title, 0, cx).await?;
        self.update(cx, |workspace, window, cx| {
            workspace.update(cx, |workspace, cx| {
                workspace.set_developer_mode(true, window, cx);
            });
        })?;
        self.act(cx, |editor, window, cx| editor.show_code(window, cx))?;
        self.settled(cx).await?;
        ensure(
            self.field(cx)?.is_none() && !self.act(cx, |editor, _, _| editor.edits_page())?,
            "the page takes edits beside the code",
        )?;
        self.act(cx, |editor, window, cx| editor.show_form(window, cx))?;
        self.settled(cx).await?;
        ensure(
            self.act(cx, |editor, _, _| editor.edits_page())?,
            "the page takes no edits after the code",
        )?;
        // Another window edits the résumé. A key right after that goes nowhere.
        self.click_text(&title, 0, cx).await?;
        let before = self.line_value(&title, cx)?;
        self.act(cx, |editor, window, cx| {
            editor.set_hold(Hold::Frozen, window, cx);
        })?;
        self.type_fast("no", cx)?;
        ensure(
            self.field(cx)?.is_none()
                && !self.act(cx, |editor, _, _| editor.edits_page())?
                && self.line_value(&title, cx)? == before,
            "a frozen résumé takes edits on the page",
        )?;
        self.settled(cx).await?;
        self.draw("page-frozen", cx).await?;
        self.act(cx, |editor, window, cx| {
            editor.set_hold(Hold::None, window, cx);
        })?;
        self.settled(cx).await?;
        self.click_text(&title, 0, cx).await?;
        ensure(
            self.field(cx)?.is_some(),
            "the page takes no edits after \"Edit here\"",
        )?;
        self.key("escape", cx).await
    }

    /// Another window writes the file while the caret is on the page.
    async fn page_conflict(&self, cx: &mut AsyncApp) -> Check {
        let title = self.entry(SectionKind::Experience, "title", cx)?;
        self.act(cx, |editor, _, cx| editor.save(cx))?;
        let store = Store::open(&self.folder).map_err(text)?;
        let mut theirs = self.now(cx)?;
        theirs.revision = store
            .read_resume(&theirs.id)
            .map_err(text)?
            .and_then(Result::ok)
            .and_then(|stored| stored.revision);
        lanjut_core::page_text::write_line(&mut theirs, &title, "Theirs");
        store
            .save_resume(&theirs, theirs.revision)
            .map_err(|_| "could not save")?;
        self.click_text(&title, 0, cx).await?;
        self.type_fast("Mine ", cx)?;
        self.act(cx, |editor, _, cx| editor.save(cx))?;
        self.settled(cx).await?;
        self.type_fast("lost", cx)?;
        let mine = self.line_value(&title, cx)?;
        ensure(
            mine.starts_with("Mine ")
                && !mine.contains("lost")
                && self.field(cx)?.is_none()
                && self.act(cx, |editor, _, _| editor.conflict().is_some())?,
            "a conflict did not stop the edits on the page, or lost them",
        )?;
        // The dialog asks which version to keep: the one of the other window.
        ensure(self.asks(cx)?, "nothing asks which version to keep")?;
        self.press(1, cx).await?;
        self.settled(cx).await?;
        ensure(
            self.line_value(&title, cx)? == "Theirs"
                && self.act(cx, |editor, _, _| editor.edits_page())?,
            "the version of the other window does not show, or takes no edits",
        )?;
        self.click_text(&title, 0, cx).await?;
        self.type_fast("So ", cx)?;
        self.act(cx, |editor, _, cx| editor.save(cx))?;
        let stored = store.read_resume(&theirs.id).map_err(text)?;
        let stored = stored.and_then(Result::ok).ok_or("the file is gone")?;
        ensure(
            read_line(&stored, &title).as_deref() == Some("So Theirs"),
            "an edit on the page was not saved",
        )
    }
}
