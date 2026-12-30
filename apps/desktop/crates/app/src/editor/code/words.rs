//! The words of the code mode, as in `editor.code` of the web copy.

use lanjut_core::code_edit::FixedHeading;
use lanjut_core::words::fill;

use crate::word::Word::{self, Key};

pub const MODE: Word = Key("editor.code.modeLabel");
pub const FORM: Word = Key("editor.code.modeForm");
pub const CODE: Word = Key("editor.code.modeCode");
pub const VIEW: Word = Key("editor.code.viewLabel");
pub const SPLIT: Word = Key("editor.code.viewSplit");
pub const PREVIEW: Word = Key("editor.code.viewPreview");
pub const FORMAT: Word = Key("editor.code.formatLabel");
pub const VALID: Word = Key("editor.code.statusValid");
pub const INVALID: Word = Key("editor.code.statusInvalid");
pub const PENDING: Word = Key("editor.code.statusPending");
pub const DISCARD_TITLE: Word = Key("editor.code.discardTitle");
pub const DISCARD_HINT: Word = Key("editor.code.discardDescription");
pub const KEEP: Word = Key("editor.code.discardCancel");
pub const DISCARD: Word = Key("editor.code.discardConfirm");
pub const DEVELOPER: Word = Key("profile.developerMode");
pub const DEVELOPER_HINT: Word = Key("profile.developerModeDescription");

pub fn label(format: &str) -> String {
    fill("editor.code.label", &[("format", &format)])
}

pub fn more(count: usize) -> String {
    fill("editor.code.moreIssues", &[("count", &count)])
}

/// A title of the text that does not print.
pub fn fixed(heading: &FixedHeading) -> String {
    fill(
        "editor.code.fixedHeading",
        &[("title", &heading.title), ("heading", &heading.heading)],
    )
}

pub fn ignored(count: usize) -> String {
    fill("editor.code.ignored", &[("count", &count)])
}
