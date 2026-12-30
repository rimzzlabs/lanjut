//! The texts of the document on screen, by their address: of the letter, or of
//! its résumé. The page and the side panel write the letter through here.

use gpui::{Context, Window};
use lanjut_core::letter::Letter;
use lanjut_core::letter_view;
use lanjut_core::letter_words::{LetterField, ResolvedLetter, letter_date};
use lanjut_core::model::Resume;
use lanjut_core::page_text::{self, Address, opened, read_line, read_rich};
use lanjut_core::rich_edit::RichText;

use super::super::{Editor, Input};

/// The text of an address as the page prints it. The letter is the one that
/// this page was laid out from.
pub fn opened_in(resume: &Resume, letter: Option<&Letter>, address: &Address) -> Option<RichText> {
    match address {
        Address::Letter(field) => letter_view::opened(&ResolvedLetter::of(letter?, resume), *field),
        _ => opened(resume, address),
    }
}

impl Editor {
    /// The letter as it prints, with the header and the words of the résumé.
    pub fn resolved(&self) -> Option<ResolvedLetter> {
        Some(ResolvedLetter::of(self.letter()?, self.resume()))
    }

    /// The stored plain value of a text. Nothing when its place is gone.
    pub(crate) fn read_text(&self, address: &Address) -> Option<String> {
        match address {
            Address::Letter(field) => Some(self.resolved()?.line(*field)?.into()),
            _ => read_line(self.resume(), address),
        }
    }

    pub(crate) fn opened_text(&self, address: &Address) -> Option<RichText> {
        opened_in(self.resume(), self.letter(), address)
    }

    pub(crate) fn is_rich_text(&self, address: &Address) -> bool {
        match address {
            Address::Letter(field) => *field == LetterField::Body && self.shows_letter(),
            _ => page_text::is_rich(self.resume(), address),
        }
    }

    /// Whether the document still has this text.
    pub(crate) fn has_text(&self, address: &Address) -> bool {
        match address {
            Address::Letter(_) => self.shows_letter(),
            _ => {
                let resume = self.resume();
                read_line(resume, address).is_some() || read_rich(resume, address).is_some()
            }
        }
    }

    /// The date of the letter in its words, or nothing without one.
    pub(crate) fn printed_day(&self) -> String {
        let value = self.read_text(&Address::Letter(LetterField::Date));
        letter_date(&self.resume().language, &value.unwrap_or_default())
    }

    /// Ends the current undo step of the document on screen.
    pub(crate) fn end_step(&mut self) {
        self.session.end_step();
        if let Some(open) = &mut self.letters.open {
            open.session.end_step();
        }
    }

    /// Writes one text of the letter. The page and the panel both show it.
    pub(crate) fn write_letter_line(
        &mut self,
        field: LetterField,
        text: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let changed = self.edit_letter(cx, |letter| letter.set_line(field, text));
        if changed {
            self.refresh_inputs(window, cx);
        }
        changed
    }

    pub(crate) fn write_letter_body(
        &mut self,
        text: &RichText,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let changed = self.edit_letter(cx, |letter| {
            let body = text.to_doc(Some(letter.body()));
            letter.set_body(body);
        });
        if changed {
            self.refresh_inputs(window, cx);
        }
        changed
    }

    /// Whether the letter holds what a field says.
    pub(crate) fn holds_letter_text(&self, field: LetterField, text: &RichText) -> bool {
        let Some(letter) = self.resolved() else {
            return false;
        };
        match letter.line(field) {
            Some(line) => line == text.text(),
            None => text.to_doc(Some(letter.body())) == *letter.body(),
        }
    }

    /// Shows the letter in every input of its form that says something else.
    pub(in crate::editor) fn follow_letter_inputs(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(letter) = self.resolved() else {
            return;
        };
        for (field, (input, _)) in &self.letters.inputs {
            match (input, letter.line(*field)) {
                (Input::Line(state), Some(line)) if *state.read(cx).value() != *line => {
                    let line = line.to_owned();
                    state.update(cx, |state, cx| state.set_value(line, window, cx));
                }
                (Input::Rich(state), _) => {
                    state.update(cx, |state, cx| state.show(Some(letter.body()), cx));
                }
                _ => {}
            }
        }
    }
}
