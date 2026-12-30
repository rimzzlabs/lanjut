//! The words about cover letters.

use crate::word::Word::{self, Key};
use lanjut_core::words::fill;

pub const TITLE: Word = Key("letter.title");
pub const SAVE_FAILED: Word = Key("letter.saveFailed");
pub const LABEL: Word = Key("letter.menu.label");
pub const RESUME: Word = Key("letter.menu.resume");
pub const LETTERS: Word = Key("letter.menu.letters");
pub const ADD: Word = Key("letter.menu.add");
pub const NEW: Word = Key("letter.menu.new");
pub const DUPLICATE: Word = Key("letter.duplicate.action");
pub const COPIED: Word = Key("letter.duplicate.done");
pub const NOT_FOUND: Word = Key("letter.editor.notFound");
pub const TODAY: Word = Key("letter.editor.today");
pub const CLEAR_DATE: Word = Key("letter.editor.clearDate");
pub const NO_DATE: Word = Key("letter.editor.noDate");
pub const ADD_DATE: Word = Key("editor.pageText.addDate");
pub const PAGES_HINT: Word = Key("letter.editor.pagesHint");

pub fn rename(name: &str) -> String {
    fill("letter.menu.rename", &[("name", &name)])
}

pub fn delete(name: &str) -> String {
    fill("letter.menu.delete", &[("name", &name)])
}

pub fn pages(count: usize) -> String {
    fill("letter.editor.pages", &[("count", &count)])
}

/// The text came along, so it can still name the company of the old letter.
pub fn check(company: &str) -> String {
    if company.is_empty() {
        return Key("letter.duplicate.checkAny").into();
    }
    fill("letter.duplicate.check", &[("company", &company)])
}

/// The words of the side panel.
pub mod panel {
    use super::{Key, Word};

    pub const TO: Word = Key("letter.panel.to");
    pub const TO_HINT: Word = Key("letter.panel.toHint");
    pub const LETTER: Word = Key("letter.panel.letter");
    pub const LETTER_HINT: Word = Key("letter.panel.letterHint");
    pub const FROM: Word = Key("letter.panel.from");
    pub const FROM_HINT: Word = Key("letter.panel.fromHint");
    pub const EDIT_RESUME: Word = Key("letter.panel.editResume");
    pub const OPTIONAL: Word = Key("letter.panel.optional");
    pub const IDEAS: Word = Key("letter.panel.ideas");
}

/// The words of the rename dialog for a letter.
pub mod naming {
    use super::fill;

    fn of_letter(key: &'static str) -> String {
        fill(key, &[("item", &"letter")])
    }

    pub fn hint() -> String {
        of_letter("forms.rename.description")
    }

    pub fn label() -> String {
        of_letter("forms.rename.label")
    }

    pub fn placeholder() -> String {
        of_letter("forms.rename.placeholder")
    }
}
