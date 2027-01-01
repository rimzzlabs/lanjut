//! The words about work that is not saved.

use crate::conflict::Kind;
use crate::copy::conflict;
use crate::editor::Unsaved;
use crate::leave::Leaving;
use crate::word::Word::{self, Key, Ours};
use lanjut_core::words::fill;

pub const NOT_SAVED: Word = Key("editor.saveStatus.failed");
pub const SAVED: Word = Key("editor.leave.reason.saved");
pub const DROP: Word = Key("editor.leave.dropNote");
/// A close of the window closes the résumé on screen too.
const WINDOW: Word = Ours([
    "Close Lanjut and “{title}”?",
    "Tutup Lanjut dan “{title}”?",
    "Fermer Lanjut et « {title} » ?",
    "¿Cerrar Lanjut y «{title}»?",
    "Lanjut und „{title}“ schließen?",
    "Fechar o Lanjut e “{title}”?",
    "关闭 Lanjut 和“{title}”？",
]);
const OUTDATED: Word = Ours([
    "This is an older version of Lanjut, so it cannot save your last changes.",
    "Ini versi Lanjut yang lama, jadi perubahan terakhirmu nggak bisa disimpan.",
    "Cette version de Lanjut est ancienne et ne peut pas enregistrer vos dernières modifications.",
    "Esta es una versión anterior de Lanjut y no puede guardar tus últimos cambios.",
    "Das ist eine ältere Version von Lanjut, die deine letzten Änderungen nicht speichern kann.",
    "Esta é uma versão antiga do Lanjut e não consegue salvar suas últimas alterações.",
    "这是旧版 Lanjut，无法保存你最近的更改。",
]);

const TITLE: Word = Ours([
    "Lanjut did not save your last change",
    "Lanjut tidak menyimpan perubahan terakhirmu",
    "Lanjut n'a pas enregistré votre dernière modification",
    "Lanjut no guardó tu último cambio",
    "Lanjut hat deine letzte Änderung nicht gespeichert",
    "O Lanjut não salvou sua última alteração",
    "Lanjut 没有保存你的最近一次更改",
]);
const FAILED_BODY: Word = Ours([
    "The disk can be full or blocked. Your changes are still on screen. Download a copy from the Document tab before you close this window. ({why})",
    "Disk bisa jadi penuh atau diblokir. Perubahanmu masih ada di layar. Unduh salinan dari tab Dokumen sebelum kamu menutup jendela ini. ({why})",
    "Le disque est peut-être plein ou bloqué. Vos modifications sont toujours à l'écran. Téléchargez une copie depuis l'onglet Document avant de fermer cette fenêtre. ({why})",
    "El disco puede estar lleno o bloqueado. Tus cambios siguen en pantalla. Descarga una copia desde la pestaña Documento antes de cerrar esta ventana. ({why})",
    "Die Festplatte ist vielleicht voll oder gesperrt. Deine Änderungen sind noch auf dem Bildschirm. Lade vor dem Schließen dieses Fensters eine Kopie im Tab Dokument herunter. ({why})",
    "O disco pode estar cheio ou bloqueado. Suas alterações continuam na tela. Baixe uma cópia na aba Documento antes de fechar esta janela. ({why})",
    "磁盘可能已满或被禁止写入。你的更改仍显示在屏幕上。关闭这个窗口前，请在“文档”标签页下载一份副本。（{why}）",
]);
const OUTDATED_BODY: Word = Ours([
    "This is an older version, so it did not save your last change. That keeps the newer changes safe. Update Lanjut to keep editing.",
    "Ini versi lama, jadi perubahan terakhirmu nggak disimpan. Dengan begitu, perubahan dari versi baru tetap aman. Perbarui Lanjut buat lanjut edit.",
    "Cette version est ancienne, donc elle n'a pas enregistré votre dernière modification. Cela protège les modifications plus récentes. Mettez Lanjut à jour pour continuer.",
    "Esta es una versión anterior, así que no guardó tu último cambio. Así los cambios más recientes quedan a salvo. Actualiza Lanjut para seguir editando.",
    "Das ist eine ältere Version. Sie hat deine letzte Änderung deshalb nicht gespeichert. So bleiben die neueren Änderungen sicher. Aktualisiere Lanjut, um weiterzubearbeiten.",
    "Esta é uma versão mais antiga, então não salvou sua última alteração. Isso protege as mudanças mais novas. Atualize o Lanjut para continuar editando.",
    "这是旧版本，所以没有保存你的最近一次更改。这样可以保护较新的更改不被覆盖。请更新 Lanjut，然后继续编辑。",
]);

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
            stay: Ours([
                "Keep Lanjut open",
                "Biarkan Lanjut terbuka",
                "Garder Lanjut ouvert",
                "Dejar Lanjut abierto",
                "Lanjut offen lassen",
                "Manter o Lanjut aberto",
                "保持 Lanjut 打开",
            ]),
            leave: Ours([
                "Close Lanjut",
                "Tutup Lanjut",
                "Fermer Lanjut",
                "Cerrar Lanjut",
                "Lanjut schließen",
                "Fechar o Lanjut",
                "关闭 Lanjut",
            ]),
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
        Leaving::Window => WINDOW.fill(&[("title", &title)]),
        Leaving::Switch => fill("editor.leave.switch.title", &[("title", &title)]),
    }
}

pub fn reason(unsaved: &Unsaved, item: &str) -> String {
    match unsaved {
        Unsaved::Waiting => Key("editor.leave.reason.saving"),
        Unsaved::Failed(_) => FAILED,
        Unsaved::Refused { newer: true, .. } => OUTDATED,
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
    match unsaved {
        Unsaved::Waiting | Unsaved::Code => (TITLE.into(), reason(unsaved, item)),
        Unsaved::Failed(why) => (TITLE.into(), FAILED_BODY.fill(&[("why", why)])),
        Unsaved::Refused { newer: true, .. } => (
            fill("editor.saveStatus.outdatedTitle", &[("item", &item)]),
            OUTDATED_BODY.into(),
        ),
        Unsaved::Refused { why, .. } => (TITLE.into(), why.clone()),
        Unsaved::Conflict(Kind::Changed) => (conflict::changed(item), conflict::CHANGED.into()),
        Unsaved::Conflict(Kind::Deleted) => (conflict::deleted(item), conflict::DELETED.into()),
    }
}
