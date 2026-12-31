//! The words of the code mode, as in `editor.code` of the web copy.

use lanjut_core::code_edit::FixedHeading;
use lanjut_core::words::{Piece, fill, pieces};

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

/// How Tab works in the code, as one sentence.
pub fn keys_said() -> String {
    fill("editor.code.keys", &[])
}

/// The same sentence in its parts.
pub fn keys() -> Vec<Hint> {
    hints(pieces("editor.code.keys", &[]))
}

/// A part of the sentence about the keys: the name of a key, or words.
#[derive(Debug, PartialEq, Eq)]
pub struct Hint {
    pub text: String,
    pub is_key: bool,
    /// Whether the message has a space before it.
    pub apart: bool,
}

fn hints(pieces: Vec<Piece>) -> Vec<Hint> {
    let mut apart = false;
    let mut hints = Vec::new();
    for piece in pieces {
        let text = piece.text.trim();
        apart |= piece.text.starts_with(char::is_whitespace);
        if !text.is_empty() {
            hints.push(Hint {
                text: text.to_owned(),
                is_key: piece.tag.as_deref() == Some("key"),
                apart: apart && !hints.is_empty(),
            });
            apart = false;
        }
        apart |= piece.text.ends_with(char::is_whitespace);
    }
    hints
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

#[cfg(test)]
mod tests {
    use lanjut_core::words::{LANGUAGES, pieces_in};

    use super::*;

    /// The parts as text: a key in brackets, and a line where a space was.
    fn drawn(hints: &[Hint]) -> String {
        let draw = |hint: &Hint| {
            let space = if hint.apart { "_" } else { "" };
            let text = &hint.text;
            if hint.is_key {
                format!("{space}[{text}]")
            } else {
                format!("{space}{text}")
            }
        };
        hints.iter().map(draw).collect()
    }

    #[test]
    fn the_sentence_about_the_keys_splits_in_each_language() {
        let wanted = [
            ("en", "[Tab]_indents._[Esc]_then_[Tab]_leaves."),
            (
                "id",
                "[Tab]_untuk indentasi._[Esc]_lalu_[Tab]_untuk keluar.",
            ),
            ("fr", "[Tab]_indente._[Esc]_puis_[Tab]_pour sortir."),
            ("es", "[Tab]_sangra._[Esc]_y luego_[Tab]_sale."),
            (
                "de",
                "[Tab]_rückt ein._[Esc], dann_[Tab]_verlässt das Feld.",
            ),
            ("pt", "[Tab]_recua._[Esc]_e depois_[Tab]_sai."),
            ("zh", "[Tab]_缩进。先按_[Esc]_再按_[Tab]_可离开。"),
        ];
        assert_eq!(wanted.len(), LANGUAGES.len());
        for (id, text) in wanted {
            let hints = hints(pieces_in(id, "editor.code.keys", &[]));
            assert_eq!(drawn(&hints), text, "{id}");
        }
    }

    #[test]
    fn a_broken_tag_loses_no_words() {
        let read = |message: &'static str| drawn(&hints(pieces_in("en", message, &[])));
        // A key that no file has shows itself, so it stands for a message here.
        assert_eq!(read("Tab indents."), "Tab indents.");
        assert_eq!(read("<key>Tab indents."), "[Tab indents.]");
        assert_eq!(read("Tab</key> indents."), "Tab indents.");
        assert_eq!(read("<key>Tab</key indents."), "[Tab</key indents.]");
        assert_eq!(read("<key></key> x <key> </key>y"), "x_y");
        assert_eq!(read(""), "");
    }
}
