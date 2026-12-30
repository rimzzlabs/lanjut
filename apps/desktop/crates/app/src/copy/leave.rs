//! The words about work that is not saved.

use crate::conflict::Kind;
use crate::copy::conflict;
use crate::editor::Unsaved;
use crate::leave::Leaving;
use crate::word::Word::{self, Key, Own};
use lanjut_core::words::fill;

pub const NOT_SAVED: Word = Key("editor.saveStatus.failed");
pub const SAVED: Word = Key("editor.leave.reason.saved");
pub const DROP: Word = Key("editor.leave.dropNote");
pub const SAVE_FAILED: Word = Key("editor.leave.saveFailed");

pub struct Words {
    pub stay: Word,
    pub drop: Word,
    pub save: Word,
    pub leave: Word,
}

pub fn words(leaving: Leaving) -> Words {
    match leaving {
        Leaving::Close => Words {
            stay: Key("editor.leave.close.stay"),
            drop: Key("editor.leave.close.drop"),
            save: Key("editor.leave.close.save"),
            leave: Key("editor.leave.close.leave"),
        },
        Leaving::Window => Words {
            stay: Own("Keep Lanjut open"),
            leave: Own("Close Lanjut"),
            ..words(Leaving::Close)
        },
        Leaving::Switch => Words {
            stay: Key("editor.leave.switch.stay"),
            drop: Key("editor.leave.switch.drop"),
            save: Key("editor.leave.switch.save"),
            leave: Key("editor.leave.switch.leave"),
        },
    }
}

pub fn title(leaving: Leaving, title: &str) -> String {
    match leaving {
        Leaving::Close => fill("editor.leave.close.title", &[("title", &title)]),
        Leaving::Window => format!("Close Lanjut and “{title}”?"),
        Leaving::Switch => fill("editor.leave.switch.title", &[("title", &title)]),
    }
}

pub fn reason(unsaved: &Unsaved) -> String {
    match unsaved {
        Unsaved::Waiting => Key("editor.leave.reason.saving"),
        Unsaved::Failed(_) => {
            Own("Lanjut could not save your last changes. The disk can be full or blocked.")
        }
        Unsaved::Refused { newer: true, .. } => {
            Own("This is an older version of Lanjut, so it cannot save your last changes.")
        }
        Unsaved::Refused { why, .. } => return why.clone(),
        Unsaved::Code => Key("editor.leave.reason.code"),
        Unsaved::Conflict(Kind::Changed) => Key("editor.leave.reason.changed"),
        Unsaved::Conflict(Kind::Deleted) => Key("editor.leave.reason.deleted"),
    }
    .into()
}

/// The title and the text of the popover behind the button.
pub fn status(unsaved: &Unsaved) -> (String, String) {
    const FAILED: &str = "Lanjut did not save your last change";
    match unsaved {
        Unsaved::Waiting | Unsaved::Code => (FAILED.into(), reason(unsaved)),
        Unsaved::Failed(why) => (
            FAILED.into(),
            format!(
                "The disk can be full or blocked. Your changes are still on screen. Download a copy from the Document tab before you close this window. ({why})"
            ),
        ),
        Unsaved::Refused { newer: true, .. } => (
            Key("editor.saveStatus.outdatedTitle").into(),
            "This is an older version, so it did not save your last change. That keeps the newer changes safe. Update Lanjut to keep editing.".into(),
        ),
        Unsaved::Refused { why, .. } => (FAILED.into(), why.clone()),
        Unsaved::Conflict(Kind::Changed) => {
            (conflict::changed(conflict::RESUME), conflict::CHANGED.into())
        }
        Unsaved::Conflict(Kind::Deleted) => {
            (conflict::deleted(conflict::RESUME), conflict::DELETED.into())
        }
    }
}
