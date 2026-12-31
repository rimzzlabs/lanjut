//! The words of the profiles, as in the web app.

use lanjut_core::backup_plan::ImportPlan;
use lanjut_core::words::fill;

use crate::bar::Says;
use crate::word::Word::{self, Key, Ours};

pub const NEW: Word = Key("profile.newTitle");
pub const NEW_HINT: Word = Key("profile.newDescription");
pub const ADD: Word = Key("profile.addProfile");
pub const CREATE: Word = Key("profile.create");
pub const PROFILE: Word = Key("profile.profileSection");
pub const PROFILE_HINT: Word = Key("profile.profileDescription");
pub const EDIT: Word = Key("profile.editProfile");
pub const NAME_REQUIRED: Word = Key("forms.validation.profileNameRequired");
pub const SAVED: Word = Key("profile.autoSaved");
pub const SWITCH: Word = Key("profile.newSwitch");
pub const CANCEL: Word = Key("forms.common.cancel");

pub const DELETE: Word = Key("profile.deleteTitle");
pub const DELETE_HINT: Word = Key("profile.deleteDescription");
pub const MOVE_TO: Word = Key("profile.moveTo");

pub const EXPORT: Word = Key("profile.export.button");
pub const EXPORT_TITLE: Word = Key("profile.export.title");
pub const EXPORT_HINT: Word = Key("profile.export.description");
pub const ALL: Word = Key("profile.export.all");
pub const NONE: Word = Key("profile.export.none");
pub const BACKUP_ALL: Word = Key("profile.backupAll");
pub const BACKUP_SAVED: Word = Key("profile.backupSaved");
pub const BACKUP_FAILED: Word = Key("profile.backupFailed");

pub const RESTORE_HINT: Word = Key("profile.restore.description");
pub const NOTHING_NEW: Word = Key("profile.restore.nothingNew");
pub const UP_TO_DATE: Word = Key("profile.restore.statusSame");
pub const RESTORE_FAILED: Word = Ours([
    "Couldn't save the import. Try again.",
    "Nggak bisa menyimpan impor. Coba lagi.",
    "Impossible d'enregistrer l'import. Réessayez.",
    "No se pudo guardar la importación. Inténtalo de nuevo.",
    "Der Import konnte nicht gespeichert werden. Versuche es noch einmal.",
    "Não foi possível salvar a importação. Tente de novo.",
    "无法保存导入的内容。请重试。",
]);
pub const NOT_BACKUP: Word = Key("profile.importErrorInvalid");
pub const ONE_RESUME: Word = Key("profile.importErrorResume");
pub const NEWER: Word = Key("profile.importErrorNewer");
pub const UNREADABLE: Word = Key("profile.importErrorRead");
pub const TOO_LARGE: Word = Key("profile.importErrorTooLarge");

pub const SELECT_EXPORT: Word = Key("profile.select.export");
pub const SELECT_DELETE: Word = Key("profile.select.delete");
pub const CLEAR: Word = Key("profile.select.clear");

pub const SAME_HINT: Word = Key("profile.sameName.description");
pub const SAME_KEPT: Word = Key("profile.sameName.kept");
pub const SAME_KEEP: Word = Key("profile.sameName.keep");
pub const SAME_CONFIRM: Word = Key("profile.sameName.confirm");
pub const SAME_CHANGE: Word = Key("profile.sameName.change");
pub const SAME_SAVE: Word = Key("profile.sameName.save");

/// For the texts that only this app has.
pub fn same_title(name: &str) -> String {
    fill("profile.sameName.title", &[("name", &name)])
}

pub fn created(name: &str) -> String {
    fill("profile.newCreated", &[("name", &name)])
}

pub fn select(name: &str) -> String {
    fill("profile.select.one", &[("name", &name)])
}

pub fn selected(count: usize) -> String {
    fill("profile.select.count", &[("count", &count)])
}

pub fn delete_title(names: &[String]) -> String {
    match names {
        [name] => fill("profile.delete.titleOne", &[("name", &name)]),
        _ => fill("profile.delete.titleMany", &[("count", &names.len())]),
    }
}

pub fn delete_lost(count: usize) -> String {
    fill("profile.delete.lost", &[("count", &count)])
}

pub fn delete_move(count: usize) -> String {
    fill("profile.delete.move", &[("count", &count)])
}

pub fn delete_action(count: usize) -> Says {
    Says::fill("profile.delete.action", &[("count", &count)])
}

pub fn download(count: usize) -> Says {
    Says::fill("profile.export.download", &[("count", &count)])
}

pub fn restore_title(count: usize) -> String {
    fill("profile.restore.title", &[("count", &count)])
}

pub fn restore_action(count: usize) -> Says {
    Says::fill("profile.restore.confirm", &[("count", &count)])
}

pub fn restored(names: &[String]) -> String {
    match names {
        [name] => fill("profile.importDone", &[("name", &name)]),
        _ => fill("profile.restore.done", &[("count", &names.len())]),
    }
}

const REFUSED: Word = Ours([
    "{count, plural, one {# résumé was not restored, because its file on this computer cannot be replaced.} other {# résumés were not restored, because their files on this computer cannot be replaced.}}",
    "{count} CV nggak dipulihkan, karena berkasnya di perangkat ini nggak bisa diganti.",
    "{count, plural, one {# CV n'a pas été restauré, car son fichier sur cet appareil ne peut pas être remplacé.} other {# CV n'ont pas été restaurés, car leurs fichiers sur cet appareil ne peuvent pas être remplacés.}}",
    "{count, plural, one {# CV no se restauró, porque su archivo en este dispositivo no se puede reemplazar.} other {# CV no se restauraron, porque sus archivos en este dispositivo no se pueden reemplazar.}}",
    "{count, plural, one {# Lebenslauf wurde nicht wiederhergestellt, weil sich seine Datei auf diesem Gerät nicht ersetzen lässt.} other {# Lebensläufe wurden nicht wiederhergestellt, weil sich ihre Dateien auf diesem Gerät nicht ersetzen lassen.}}",
    "{count, plural, one {# currículo não foi restaurado, porque o arquivo dele neste dispositivo não pode ser substituído.} other {# currículos não foram restaurados, porque os arquivos deles neste dispositivo não podem ser substituídos.}}",
    "{count} 份简历没有恢复，因为这台设备上的文件无法替换。",
]);

pub fn refused(count: usize) -> String {
    REFUSED.fill(&[("count", &count)])
}

/// What restoring a profile changes.
pub fn plan(status: &str, plan: &ImportPlan) -> String {
    let counts = [
        ("profile.restore.countNew", plan.add.len()),
        ("profile.restore.countNewer", plan.update.len()),
        ("profile.restore.countSame", plan.keep),
        ("profile.restore.countLetters", plan.letters.len()),
        ("profile.restore.countApplications", plan.applications.len()),
    ];
    let counts = counts.into_iter().filter(|(_, count)| *count > 0);
    let parts: Vec<_> = std::iter::once(status.to_owned())
        .chain(counts.map(|(key, count)| fill(key, &[("count", &count)])))
        .collect();
    parts.join(" · ")
}

pub const STATUS_ADD: Word = Key("profile.restore.statusAdd");
pub const STATUS_UPDATE: Word = Key("profile.restore.statusUpdate");
pub const STATUS_HERE: Word = Key("profile.restore.statusHere");
