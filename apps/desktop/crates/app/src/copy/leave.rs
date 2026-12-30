//! The words about work that is not saved.

use crate::conflict::Kind;
use crate::copy::conflict;
use crate::editor::Unsaved;
use crate::leave::Leaving;

pub const NOT_SAVED: &str = "Not saved";
pub const SAVED: &str = "Your changes are saved now.";
pub const DROP: &str = "If you go on without saving, you lose them. What is already saved stays.";
pub const SAVE_FAILED: &str = "The save did not work, so the resume stays open.";

pub struct Words {
    pub stay: &'static str,
    pub drop: &'static str,
    pub save: &'static str,
    pub leave: &'static str,
}

pub const fn words(leaving: Leaving) -> Words {
    match leaving {
        Leaving::Close => Words {
            stay: "Keep the tab open",
            drop: "Close without saving",
            save: "Save and close",
            leave: "Close tab",
        },
        Leaving::Window => Words {
            stay: "Keep Lanjut open",
            drop: "Close without saving",
            save: "Save and close",
            leave: "Close Lanjut",
        },
        Leaving::Switch => Words {
            stay: "Keep editing",
            drop: "Leave without saving",
            save: "Save and continue",
            leave: "Continue",
        },
    }
}

pub fn title(leaving: Leaving, title: &str) -> String {
    match leaving {
        Leaving::Close => format!("Close “{title}”?"),
        Leaving::Window => format!("Close Lanjut and “{title}”?"),
        Leaving::Switch => format!("Leave “{title}”?"),
    }
}

pub fn reason(unsaved: &Unsaved) -> String {
    match unsaved {
        Unsaved::Waiting => "Your last changes are not saved yet.",
        Unsaved::Failed(_) => {
            "Lanjut could not save your last changes. The disk can be full or blocked."
        }
        Unsaved::Refused { newer: true, .. } => {
            "This is an older version of Lanjut, so it cannot save your last changes."
        }
        Unsaved::Refused { why, .. } => return why.clone(),
        Unsaved::Code => crate::editor::code::words::UNAPPLIED,
        Unsaved::Conflict(Kind::Changed) => {
            "Another window changed this resume, so this one cannot save its last changes."
        }
        Unsaved::Conflict(Kind::Deleted) => {
            "Another window deleted this resume, so this one cannot save its last changes."
        }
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
            "A newer version of Lanjut changed this resume".into(),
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
