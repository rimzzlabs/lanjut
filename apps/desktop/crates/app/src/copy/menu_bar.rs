//! The names in the menu bar of macOS. The web app has a few of these words.
//! The others stay in English, with the names that Apple gives them.

use crate::copy::language;
use crate::word::Word::{self, Key, Own};

pub const SERVICES: Word = Own("Services");
pub const HIDE: Word = Own("Hide Lanjut");
pub const HIDE_OTHERS: Word = Own("Hide Others");
pub const SHOW_ALL: Word = Own("Show All");
pub const QUIT: Word = Own("Quit Lanjut");
pub const FILE: Word = Own("File");
pub const CLOSE_WINDOW: Word = Own("Close Window");
pub const CUT: Word = Own("Cut");
pub const PASTE: Word = Own("Paste");
/// GPUI knows the menu that macOS fills with the windows by this name.
pub const WINDOW: Word = Own("Window");
pub const MINIMIZE: Word = Own("Minimize");
pub const ZOOM: Word = Own("Zoom");
pub const FULL: Word = Own("Enter Full Screen");
pub const NOT_FULL: Word = Own("Exit Full Screen");

pub const SAVE: Word = Key("forms.common.save");
pub const EDIT: Word = Key("editor.chrome.edit");
pub const UNDO: Word = Key("editor.chrome.undo");
pub const REDO: Word = Key("editor.chrome.redo");
pub const COPY: Word = Key("editor.leftovers.copy");

/// Apple writes each word of an English name with a capital.
fn named(english: &'static str, word: Word) -> Word {
    if language() == "en" {
        Own(english)
    } else {
        word
    }
}

pub fn close_tab() -> Word {
    named("Close Tab", Key("editor.leave.close.leave"))
}

pub fn select_all() -> Word {
    named("Select All", Key("profile.export.all"))
}
