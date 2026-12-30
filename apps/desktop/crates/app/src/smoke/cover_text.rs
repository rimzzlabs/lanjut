//! The texts of a cover letter: its form in the side panel, the calendar of its
//! date, and the same texts typed on the page.

use gpui::Focusable as _;
use lanjut_core::letter::today;
use lanjut_core::letter_words::{LetterField, placeholder_spans};
use lanjut_core::page_text::Address;

use super::*;
use crate::editor::Tab;
use crate::editor::letter::LetterAct;
use crate::files::{Format, write_pair};

const BODY: Address = Address::Letter(LetterField::Body);
const DATE: Address = Address::Letter(LetterField::Date);

const fn on(field: LetterField) -> Address {
    Address::Letter(field)
}

impl Smoke {
    fn cover_line(&self, field: LetterField, cx: &mut AsyncApp) -> Check<String> {
        self.act(cx, |editor, _, _| editor.read_text(&on(field)))?
            .ok_or_else(|| "the letter has no such line".into())
    }

    fn cover_body(&self, cx: &mut AsyncApp) -> Check<String> {
        let text = self.act(cx, |editor, _, _| editor.opened_text(&BODY))?;
        Ok(text.ok_or("the letter has no body")?.text().to_owned())
    }

    /// What the input of the form says.
    fn cover_input(&self, field: LetterField, cx: &mut AsyncApp) -> Check<String> {
        self.act(cx, |editor, window, cx| {
            let state = editor.letter_line(field, window, cx);
            state.read(cx).value().to_string()
        })
    }

    pub(super) async fn cover_text(&self, cx: &mut AsyncApp) -> Check {
        self.ask_letter(LetterAct::New, cx).await?;
        self.settled(cx).await?;
        self.draw("cover-text-new", cx).await?;
        self.cover_form(cx).await?;
        self.act(cx, |editor, _, cx| editor.scroll_panel_to_end(cx))?;
        self.still(cx).await?;
        self.draw("cover-text-end", cx).await?;
        self.act(cx, |editor, _, cx| editor.show_tab(Tab::Content, cx))?;
        self.cover_calendar(cx).await?;
        self.cover_page(cx).await?;
        self.cover_placeholder(cx).await?;
        self.cover_hints(cx).await?;
        self.cover_downloads(cx).await?;
        self.cover_styling(cx).await
    }

    /// A new letter starts in the first field, and the page follows it.
    async fn cover_form(&self, cx: &mut AsyncApp) -> Check {
        self.type_fast("Ada", cx)?;
        // Edits that follow each other at once share an undo step.
        let pause = cx.background_executor().timer(Duration::from_millis(700));
        ensure(
            self.cover_line(LetterField::Name, cx)? == "Ada",
            "a new letter does not start in the name of the recipient",
        )?;
        self.act(cx, |editor, window, cx| {
            let state = editor.letter_line(LetterField::Company, window, cx);
            state.read(cx).focus_handle(cx).focus(window, cx);
        })?;
        pause.await;
        self.type_fast("Acme", cx)?;
        self.settled(cx).await?;
        self.draw("cover-text-form", cx).await?;
        let printed = self.printed(&on(LetterField::Company), cx)?;
        ensure(
            printed.first().is_some_and(|line| line.ghost.is_none()),
            "the page does not print the company of the form",
        )?;
        self.act(cx, |editor, window, cx| editor.undo(window, cx))?;
        self.settled(cx).await?;
        ensure(
            self.cover_input(LetterField::Company, cx)?.is_empty()
                && self.cover_input(LetterField::Name, cx)? == "Ada",
            "an undo did not take back the company alone",
        )?;
        self.act(cx, |editor, window, cx| editor.redo(window, cx))?;
        self.settled(cx).await
    }

    async fn cover_calendar(&self, cx: &mut AsyncApp) -> Check {
        self.act(cx, |editor, window, cx| editor.show_days(true, window, cx))?;
        self.still(cx).await?;
        self.draw("cover-days", cx).await?;
        let before = self.cover_line(LetterField::Date, cx)?;
        ensure(before == today(), "a new letter does not carry today")?;
        for key in ["pagedown", "home", "right", "enter"] {
            self.key(key, cx).await?;
        }
        self.settled(cx).await?;
        let chosen = self.cover_line(LetterField::Date, cx)?;
        ensure(
            chosen > before && !self.act(cx, |editor, _, _| editor.letters.days_open)?,
            "the keys of the calendar did not choose a day and close it",
        )?;
        self.open_page_value(&DATE, cx).await?;
        self.draw("cover-page-days", cx).await?;
        self.key("pageup", cx).await?;
        self.draw("cover-page-month", cx).await?;
        self.key("escape", cx).await?;
        ensure(
            !self.value_is_open(cx)? && self.cover_line(LetterField::Date, cx)? == chosen,
            "Escape did not close the calendar of the page as it was",
        )?;
        self.act(cx, |editor, window, cx| {
            editor.write_letter_line(LetterField::Date, "", window, cx)
        })?;
        self.settled(cx).await?;
        self.draw("cover-no-date", cx).await?;
        self.open_page_value(&DATE, cx).await?;
        self.key("enter", cx).await?;
        self.settled(cx).await?;
        ensure(
            self.cover_line(LetterField::Date, cx)? == today() && !self.value_is_open(cx)?,
            "Enter did not add the day of today",
        )
    }

    /// Typing on the page, the form, and one list of undo steps.
    async fn cover_page(&self, cx: &mut AsyncApp) -> Check {
        let company = on(LetterField::Company);
        self.click_text(&company, 0, cx).await?;
        self.key("end", cx).await?;
        self.type_fast(" Labs", cx)?;
        self.settled(cx).await?;
        self.draw("cover-page-typed", cx).await?;
        ensure(
            self.cover_input(LetterField::Company, cx)? == "Acme Labs"
                && self.cover_line(LetterField::Company, cx)? == "Acme Labs",
            "a text of the page did not reach the form",
        )?;
        self.key("ctrl-z", cx).await?;
        self.settled(cx).await?;
        ensure(
            self.cover_line(LetterField::Company, cx)? == "Acme",
            "an undo on the page did not take one step back",
        )?;
        self.key("ctrl-y", cx).await?;
        self.key("escape", cx).await?;
        // The lines with no words show while the person is at the recipient.
        self.draw("cover-page-optional", cx).await?;
        let role = self.printed(&on(LetterField::Role), cx)?;
        let ghost = role.first().and_then(|line| line.ghost.clone());
        ensure(
            ghost.is_some_and(|ghost| ghost.is_optional),
            "the role has no quiet placeholder",
        )?;
        // The header belongs to the résumé.
        let texts = self.act(cx, |editor, _, cx| {
            editor.preview().read(cx).drawn().texts.clone()
        })?;
        ensure(
            texts
                .iter()
                .all(|text| matches!(text.address, Address::Letter(_))),
            "the page of a letter offers a text of the résumé",
        )
    }

    /// A click in a placeholder takes all of it, and an arrow key does not.
    async fn cover_placeholder(&self, cx: &mut AsyncApp) -> Check {
        let before = self.cover_body(cx)?;
        let span = placeholder_spans(&before).into_iter().next();
        let span = span.ok_or("a new letter has no placeholder")?;
        let row = before[..span.start].rfind('\n').map_or(0, |at| at + 1);
        let rows = before[..span.start].matches('\n').count();
        let lines = self.printed(&BODY, cx)?;
        let line = lines
            .iter()
            .rfind(|line| line.spot.row == rows && line.spot.start() <= span.start - row + 3)
            .ok_or("the placeholder is not on the page")?;
        let x = line.spot.caret(span.start - row + 3);
        let y = line.spot.y + line.spot.height / 2.0;
        let place = self.on_window(line.page, x, y, cx)?;
        self.click(place.x.into(), super::speed::down(place.y), cx)
            .await?;
        self.settled(cx).await?;
        self.draw("cover-placeholder", cx).await?;
        let selected = |smoke: &Self, cx: &mut AsyncApp| -> Check<_> {
            let field = smoke.field(cx)?.ok_or("the body did not open")?;
            smoke.update(cx, |_, _, cx| field.read(cx).selection())
        };
        ensure(
            selected(self, cx)? == span,
            "a click did not take the whole placeholder",
        )?;
        self.key("left", cx).await?;
        self.key("right", cx).await?;
        self.key("right", cx).await?;
        ensure(
            selected(self, cx)? == (span.start + 2..span.start + 2),
            "an arrow key does not stop in a placeholder",
        )?;
        self.click(place.x.into(), super::speed::down(place.y), cx)
            .await?;
        self.type_fast("the team", cx)?;
        self.settled(cx).await?;
        let after = format!("{}the team{}", &before[..span.start], &before[span.end..]);
        ensure(
            self.cover_body(cx)? == after,
            "typing did not replace the placeholder",
        )?;
        let form = self.act(cx, |editor, window, cx| {
            let state = editor.letter_body(window, cx);
            state.read(cx).text().text().to_owned()
        })?;
        ensure(
            form == after,
            "the form does not follow the body of the page",
        )?;
        self.key("escape", cx).await
    }

    /// An empty body says what each paragraph is for, and prints nothing.
    async fn cover_hints(&self, cx: &mut AsyncApp) -> Check {
        self.click_text(&BODY, 0, cx).await?;
        self.key("ctrl-a", cx).await?;
        self.key("backspace", cx).await?;
        self.settled(cx).await?;
        self.draw("cover-hints-open", cx).await?;
        self.key("escape", cx).await?;
        self.settled(cx).await?;
        self.draw("cover-hints", cx).await?;
        let body = self.printed(&BODY, cx)?;
        ensure(
            body.first().is_some_and(|line| line.ghost.is_some()),
            "an empty body shows no hints",
        )?;
        self.key("enter", cx).await?;
        self.type_fast("Dear", cx)?;
        self.settled(cx).await?;
        ensure(
            self.cover_body(cx)? == "Dear",
            "typing did not go into the empty body",
        )?;
        self.key("escape", cx).await
    }

    /// A letter with placeholders asks before its download. The test always goes
    /// back there, so the dialog of Windows never opens.
    async fn cover_downloads(&self, cx: &mut AsyncApp) -> Check {
        self.ask_letter(LetterAct::New, cx).await?;
        self.act(cx, |editor, _, cx| editor.show_tab(Tab::Document, cx))?;
        self.settled(cx).await?;
        for (what, name) in [
            "cover-download",
            "cover-download-resume",
            "cover-download-both",
        ]
        .into_iter()
        .enumerate()
        {
            self.act(cx, |editor, _, cx| editor.choose_download(what, cx))?;
            self.still(cx).await?;
            self.draw(name, cx).await?;
        }
        let left = placeholder_spans(&self.cover_body(cx)?).len();
        ensure(left > 0, "a new letter has no placeholder")?;
        self.act(cx, |editor, window, cx| editor.download_letter(window, cx))?;
        self.still(cx).await?;
        self.draw("cover-placeholders", cx).await?;
        ensure(self.asks(cx)?, "a download with placeholders did not ask")?;
        self.press(0, cx).await?;
        ensure(!self.asks(cx)?, "Go back did not close the question")?;
        let folder = self.folder.join("downloads");
        std::fs::create_dir_all(&folder).map_err(text)?;
        for format in [Format::Pdf, Format::Docx, Format::Text] {
            let pair = self.act(cx, |editor, _, _| editor.letter_pair(format))?;
            let written = write_pair(&folder, pair.ok_or("no letter to download")?)?;
            let sizes = written.map(|path| std::fs::metadata(path).map_or(0, |file| file.len()));
            ensure(
                sizes.iter().all(|size| *size > 100),
                &format!("a download is too small: {sizes:?}"),
            )?;
        }
        Ok(())
    }

    async fn cover_styling(&self, cx: &mut AsyncApp) -> Check {
        self.act(cx, |editor, _, cx| {
            editor.show_tab(Tab::Styling, cx);
        })?;
        self.still(cx).await?;
        self.draw("cover-styling", cx).await?;
        self.set_dark(cx)?;
        self.act(cx, |editor, _, cx| {
            editor.show_tab(Tab::Content, cx);
        })?;
        self.still(cx).await?;
        self.draw("cover-text-dark", cx).await
    }
}
