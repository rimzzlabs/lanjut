//! The words about work that is not saved.

use crate::conflict::Kind;
use crate::copy::conflict;
use crate::editor::Unsaved;
use crate::leave::Leaving;
use crate::word::Word::{self, Key, Ours, Own};
use lanjut_core::words::fill;

pub const NOT_SAVED: Word = Key("editor.saveStatus.failed");
pub const SAVED: Word = Key("editor.leave.reason.saved");
pub const DROP: Word = Key("editor.leave.dropNote");
/// The web says this about the storage of the browser.
const FAILED: Word = Ours([
    "Lanjut could not save your last changes. The disk can be full or blocked.",
    "Lanjut gagal menyimpan perubahan terakhirmu. Disk bisa jadi penuh atau diblokir.",
    "Lanjut n'a pas pu enregistrer vos dernières modifications. Le disque est peut-être plein ou bloqué.",
    "Lanjut no pudo guardar tus últimos cambios. El disco puede estar lleno o bloqueado.",
    "Lanjut konnte deine letzten Änderungen nicht speichern. Die Festplatte ist vielleicht voll oder gesperrt.",
    "O Lanjut não conseguiu salvar suas últimas alterações. O disco pode estar cheio ou bloqueado.",
    "Lanjut 没能保存你最近的更改。磁盘可能已满或被禁止写入。",
]);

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

pub fn save_failed(item: &str) -> String {
    fill("editor.leave.saveFailed", &[("item", &item)])
}

pub fn title(leaving: Leaving, title: &str) -> String {
    match leaving {
        Leaving::Close => fill("editor.leave.close.title", &[("title", &title)]),
        Leaving::Window => format!("Close Lanjut and “{title}”?"),
        Leaving::Switch => fill("editor.leave.switch.title", &[("title", &title)]),
    }
}

pub fn reason(unsaved: &Unsaved, item: &str) -> String {
    match unsaved {
        Unsaved::Waiting => Key("editor.leave.reason.saving"),
        Unsaved::Failed(_) => FAILED,
        Unsaved::Refused { newer: true, .. } => {
            Own("This is an older version of Lanjut, so it cannot save your last changes.")
        }
        Unsaved::Refused { why, .. } => return why.clone(),
        Unsaved::Code => Key("editor.leave.reason.code"),
        Unsaved::Conflict(Kind::Changed) => {
            return fill("editor.leave.reason.changed", &[("item", &item)]);
        }
        Unsaved::Conflict(Kind::Deleted) => {
            return fill("editor.leave.reason.deleted", &[("item", &item)]);
        }
    }
    .into()
}

/// The title and the text of the popover behind the button.
pub fn status(unsaved: &Unsaved, item: &str) -> (String, String) {
    const TITLE: &str = "Lanjut did not save your last change";
    match unsaved {
        Unsaved::Waiting | Unsaved::Code => (TITLE.into(), reason(unsaved, item)),
        Unsaved::Failed(why) => (
            TITLE.into(),
            format!(
                "The disk can be full or blocked. Your changes are still on screen. Download a copy from the Document tab before you close this window. ({why})"
            ),
        ),
        Unsaved::Refused { newer: true, .. } => (
            fill("editor.saveStatus.outdatedTitle", &[("item", &item)]),
            "This is an older version, so it did not save your last change. That keeps the newer changes safe. Update Lanjut to keep editing.".into(),
        ),
        Unsaved::Refused { why, .. } => (TITLE.into(), why.clone()),
        Unsaved::Conflict(Kind::Changed) => {
            (conflict::changed(item), conflict::CHANGED.into())
        }
        Unsaved::Conflict(Kind::Deleted) => {
            (conflict::deleted(item), conflict::DELETED.into())
        }
    }
}
