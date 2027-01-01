//! Every text that the interface shows, by its key in the messages of the web
//! app, so each language has the web's own words. `Own` marks a text that only
//! this app has: it stays in English.

use lanjut_core::words::{self, Piece, Value, fill, pieces};

use crate::word::Word::{self, Key, Ours, Own};

pub const APP: &str = "Lanjut";

/// The language of the interface, which a new résumé takes.
pub fn language() -> &'static str {
    words::language()
}

pub mod conflict {
    use super::{Key, Word, fill};

    pub const CHANGED: Word = Key("conflict.changedDescription");
    pub const DELETED: Word = Key("conflict.deletedDescription");
    pub const KEEP_OTHER: Word = Key("conflict.keepOther");
    pub const SAVE_COPY: Word = Key("conflict.saveCopy");
    pub const RESTORE: Word = Key("conflict.restore");
    pub const CLOSE: Word = Key("conflict.close");
    /// The names of the items in the messages.
    pub const PROFILE: &str = "profile";
    pub const RESUME: &str = "resume";

    pub const FROZEN: Word = Key("conflict.frozenDescription");
    pub const EDIT_HERE: Word = Key("conflict.editHere");

    pub fn frozen(item: &str) -> String {
        fill("conflict.frozenTitle", &[("item", &item)])
    }

    pub fn changed(item: &str) -> String {
        fill("conflict.changedTitle", &[("item", &item)])
    }

    pub fn deleted(item: &str) -> String {
        fill("conflict.deletedTitle", &[("item", &item)])
    }
}

pub mod shell {
    use super::{Key, Word, fill};

    pub const TAGLINE: Word = Key("platform.sidebar.tagline");
    pub const PAGES: Word = Key("platform.sidebar.pages");
    pub const OTHER: Word = Key("platform.sidebar.other");
    pub const WORKSPACE: Word = Key("platform.sidebar.workspace");
    pub const EDITOR: Word = Key("platform.breadcrumb.editor");
    pub const BROWSE: Word = Key("platform.sidebar.browseTemplate");
    pub const TEMPLATES: Word = Key("platform.breadcrumb.browseTemplates");
    pub const TRACKER: Word = Key("platform.sidebar.tracker");
    pub const GUIDE: Word = Key("platform.sidebar.guide");
    pub const FEEDBACK: Word = Key("platform.sidebar.feedback");
    pub const SETTINGS: Word = Key("platform.sidebar.settings");
    pub const DARK: Word = Key("platform.sidebar.darkTheme");
    pub const MORE: Word = Key("platform.sidebar.moreSettings");
    pub const CHANGELOG: Word = Key("platform.sidebar.changelog");
    pub const SUPPORT: Word = Key("platform.sidebar.support");
    pub const STAR: Word = Key("platform.navbar.starOnGithub");
    pub const FOLD: Word = Key("ui.toggleSidebar");
    pub const GUEST: Word = Key("profile.guest");
    pub const NO_JOB: Word = Key("profile.details.noJobTitle");
    pub const NO_EMAIL: Word = Key("profile.details.noEmail");
    pub const NO_PLACE: Word = Key("profile.details.noPlace");
    pub const SWITCH: Word = Key("profile.switchTo");
    pub const RESTORE: Word = Key("platform.emptyState.restoreButton");

    pub fn version() -> String {
        fill(
            "platform.sidebar.version",
            &[("version", &env!("CARGO_PKG_VERSION"))],
        )
    }

    pub fn profile_menu(name: &str) -> String {
        fill("profile.menuLabel", &[("name", &name)])
    }

    pub fn resumes(count: usize) -> String {
        fill("profile.resumeCount", &[("count", &count)])
    }
}

pub mod language {
    use lanjut_core::words::message;

    use super::{Key, Word};

    pub const LABEL: Word = Key("language.label");
    pub const HINT: Word = Key("profile.languageDescription");

    /// A language by its own name, which is the same in every language.
    pub fn name(id: &str) -> &'static str {
        message(&format!("language.{id}")).unwrap_or_default()
    }
}

/// The size of the interface. The web has none, because a browser has a zoom
/// of its own, so these words are the desktop's. A native speaker still has to
/// check all but the English and the Indonesian ones.
pub mod size {
    use super::{Word, number};
    use crate::scale::Choice;
    use crate::word::Word::Ours;

    pub const LABEL: Word = Ours([
        "UI size",
        "Ukuran tampilan",
        "Taille de l’interface",
        "Tamaño de la interfaz",
        "Anzeigegröße",
        "Tamanho da interface",
        "界面大小",
    ]);
    pub const HINT: Word = Ours([
        "Makes all text, buttons, and pages larger or smaller.",
        "Perbesar atau perkecil semua teks, tombol, dan halaman.",
        "Agrandit ou réduit tous les textes, les boutons et les pages.",
        "Amplía o reduce todos los textos, botones y páginas.",
        "Macht alle Texte, Schaltflächen und Seiten größer oder kleiner.",
        "Aumenta ou diminui todos os textos, botões e páginas.",
        "放大或缩小所有文字、按钮和页面。",
    ]);
    pub const SMALLER: Word = Ours([
        "Smaller",
        "Lebih kecil",
        "Plus petit",
        "Más pequeño",
        "Kleiner",
        "Menor",
        "缩小",
    ]);
    pub const LARGER: Word = Ours([
        "Larger",
        "Lebih besar",
        "Plus grand",
        "Más grande",
        "Größer",
        "Maior",
        "放大",
    ]);
    const AUTOMATIC: Word = Ours([
        "Automatic",
        "Otomatis",
        "Automatique",
        "Automático",
        "Automatisch",
        "Automático",
        "自动",
    ]);

    pub fn value(choice: Choice, percent: u32) -> String {
        match choice {
            Choice::Automatic => format!("{AUTOMATIC} ({})", number::percent(percent.into())),
            Choice::Percent(percent) => number::percent(percent.into()),
        }
    }

    /// Without the percent of Automatic, for the narrow menu of the settings.
    pub fn short(choice: Choice) -> String {
        match choice {
            Choice::Automatic => AUTOMATIC.into(),
            Choice::Percent(percent) => number::percent(percent.into()),
        }
    }

    pub fn now(choice: Choice, percent: u32) -> String {
        format!("{LABEL}: {}", value(choice, percent))
    }
}

pub mod preferences {
    use super::{Key, Word};

    pub const TITLE: Word = Key("profile.preferences");
    pub const HINT: Word = Key("profile.preferencesDescription");
    pub const THEME: Word = Key("profile.theme");
    pub const THEME_HINT: Word = Key("profile.themeDescription");
    pub const ANIMATION: Word = Key("nav.animation");
    pub const ANIMATION_HINT: Word = Key("profile.animationDescription");
    pub const SYSTEM: Word = Key("nav.animationSystem");
    pub const ON: Word = Key("nav.animationOn");
    pub const OFF: Word = Key("nav.animationOff");
    pub const CLOSE: Word = Key("ui.close");
}

pub mod library {
    use lanjut_core::words::{self, Value};

    use super::{Key, Ours, Piece, Word, fill, pieces};

    pub const SEARCH: Word = Key("platform.toolbar.searchResume");
    pub const NEW: Word = Key("platform.toolbar.newResume");
    pub const VIEW: Word = Key("platform.library.view");
    pub const SORT: Word = Key("platform.library.sortBy");
    pub const LAYOUT: Word = Key("platform.library.layout");
    pub const BY_EDIT: Word = Key("platform.library.lastEdited");
    pub const BY_NAME: Word = Key("platform.toolbar.sortNameAsc");
    pub const GRID: Word = Key("platform.library.viewGrid");
    pub const LIST: Word = Key("platform.library.viewList");
    pub const EMPTY_TITLE: Word = Key("platform.emptyState.title");
    pub const EMPTY_BODY: Word = Key("platform.emptyState.description");
    pub const START_SAMPLE: Word = Key("platform.emptyState.startSample");
    pub const BROWSE: Word = Key("platform.emptyState.browseTemplates");
    pub const RESTORE_TITLE: Word = Key("platform.emptyState.restoreTitle");
    pub const RESTORE_HINT: Word = Key("platform.emptyState.restoreDrop");
    pub const NO_MATCH: Word = Key("platform.grid.emptyTitle");
    pub const RENAME: Word = Key("platform.grid.rename");
    pub const DUPLICATE: Word = Key("platform.grid.duplicate");
    pub const DOWNLOAD: Word = Key("platform.grid.download");
    pub const DELETE: Word = Key("platform.grid.delete");
    pub const MORE: Word = Key("platform.grid.menu");
    pub const UNTITLED: Word = Key("forms.create.untitled");
    pub const THANKS: Word = Key("contributors.title");
    pub const THANKS_BODY: Word = Key("contributors.description");
    pub const CONTRIBUTE: Word = Key("contributors.contribute");
    pub const BAD_FILES: Word = Ours([
        "Some files could not be opened",
        "Beberapa berkas nggak bisa dibuka",
        "Certains fichiers n'ont pas pu être ouverts",
        "No se pudieron abrir algunos archivos",
        "Einige Dateien konnten nicht geöffnet werden",
        "Não foi possível abrir alguns arquivos",
        "有些文件无法打开",
    ]);
    pub const BAD_FILES_BODY: Word = Ours([
        "Lanjut left them as they are.",
        "Lanjut membiarkannya apa adanya.",
        "Lanjut les a laissés tels quels.",
        "Lanjut los dejó como están.",
        "Lanjut hat sie unverändert gelassen.",
        "O Lanjut os deixou como estão.",
        "Lanjut 没有改动它们。",
    ]);
    pub const SHOW_FILE: Word = Ours([
        "Show in folder",
        "Tampilkan di folder",
        "Afficher dans le dossier",
        "Mostrar en la carpeta",
        "Im Ordner anzeigen",
        "Mostrar na pasta",
        "在文件夹中显示",
    ]);
    pub const MISSING: Word = Ours([
        "This résumé is not on this computer any more.",
        "CV ini sudah nggak ada di perangkat ini.",
        "Ce CV n'est plus sur cet appareil.",
        "Este CV ya no está en este dispositivo.",
        "Dieser Lebenslauf ist nicht mehr auf diesem Gerät.",
        "Este currículo não está mais neste dispositivo.",
        "这台设备上已经没有这份简历了。",
    ]);
    pub const LOAD_FAILED: Word = Key("platform.grid.errorTitle");
    pub const TRY_AGAIN: Word = Ours([
        "Try again",
        "Coba lagi",
        "Réessayer",
        "Reintentar",
        "Erneut versuchen",
        "Tentar de novo",
        "重试",
    ]);
    pub const UNDO: Word = Key("forms.common.undo");

    pub fn empty_title(profile: Option<&str>) -> String {
        profile.map_or_else(
            || EMPTY_TITLE.into(),
            |name| fill("platform.emptyState.profileTitle", &[("name", &name)]),
        )
    }

    pub const EMPTY_PROFILE: Word = Key("platform.emptyState.profileDescription");

    pub fn create(query: &str) -> String {
        fill("platform.grid.create", &[("query", &query)])
    }

    pub fn open(title: &str) -> String {
        fill("platform.grid.open", &[("title", &title)])
    }

    pub fn copy_of(title: &str) -> String {
        fill("platform.grid.copyOf", &[("title", &title)])
    }

    pub fn ready(percent: u32) -> String {
        fill("editor.readiness.percent", &[("percent", &percent)])
    }

    /// The template, how many letters it has, and the last edit. No letter is
    /// not worth a word. The line can break at each space, but a dot never
    /// starts one.
    pub fn facts(template: &str, letters: usize, when: &str) -> String {
        facts_in(words::language(), template, letters, when)
    }

    pub fn facts_in(language: &str, template: &str, letters: usize, when: &str) -> String {
        let count: [Value; 1] = [("count", &letters)];
        let letters =
            (letters > 0).then(|| words::fill_in(language, "platform.grid.letters", &count));
        let edited = words::word_in(language, "platform.grid.edited");
        // The last edit goes to the next line in one piece.
        let edited = format!("{edited} {when}").replace(' ', "\u{a0}");
        std::iter::once(template.to_owned())
            .chain(letters)
            .chain([edited])
            .collect::<Vec<_>>()
            .join("\u{a0}· ")
    }

    pub fn delete_title(title: &str) -> Vec<Piece> {
        pieces("forms.delete.title", &[("title", &title)])
    }

    pub fn delete_body(title: &str, letters: usize) -> Vec<Piece> {
        pieces(
            "forms.delete.description",
            &[("title", &title), ("letters", &letters)],
        )
    }

    pub fn deleted(title: &str) -> String {
        fill("forms.delete.toast", &[("title", &title)])
    }
}

pub mod create {
    use super::{Key, Piece, Value, Word, fill, pieces};

    pub const TITLE: Word = Key("forms.create.title");
    pub const HINT: Word = Key("forms.create.description");
    pub const TEMPLATE: Word = Key("forms.create.stepTemplate");
    pub const TEMPLATE_HINT: Word = Key("forms.create.templateHint");
    pub const CONTENT: Word = Key("forms.create.stepContent");
    pub const CONTENT_TITLE: Word = Key("forms.create.contentTitle");
    pub const SAMPLE: Word = Key("forms.create.sourceSample");
    pub const SAMPLE_HINT: Word = Key("forms.create.sourceSampleHint");
    pub const BLANK: Word = Key("forms.create.sourceEmpty");
    pub const BLANK_HINT: Word = Key("forms.create.sourceEmptyHint");
    pub const IMPORT: Word = Key("forms.create.sourceImport");
    pub const IMPORT_HINT: Word = Key("forms.create.sourceImportHint");
    pub const WAITING: Word = Key("forms.create.previewImport");
    pub const CREATE: Word = Key("forms.create.submit");
    pub const CANCEL: Word = Key("forms.common.cancel");
    pub const BACK: Word = Key("forms.common.back");
    pub const NEXT: Word = Key("forms.common.next");

    pub fn content_hint() -> String {
        let untitled = super::library::UNTITLED;
        fill("forms.create.contentHint", &[("untitled", &untitled)])
    }

    /// Which profile the résumé goes into, and whether that one fills it.
    pub fn profile_note(name: &str, fills: bool) -> Vec<Piece> {
        let values: [Value; 1] = [("name", &name)];
        if fills {
            pieces("profile.prefillNote", &values)
        } else {
            pieces("profile.joinNote", &values)
        }
    }
}

pub mod templates;

pub mod rename {
    use super::{Key, Word, fill};

    pub const TITLE: Word = Key("forms.rename.title");

    fn of_resume(key: &'static str) -> String {
        fill(key, &[("item", &"resume")])
    }

    pub fn hint() -> String {
        of_resume("forms.rename.description")
    }

    pub fn label() -> String {
        of_resume("forms.rename.label")
    }

    pub fn placeholder() -> String {
        of_resume("forms.rename.placeholder")
    }

    pub fn too_short(least: usize) -> String {
        fill("forms.validation.titleMin", &[("min", &least)])
    }

    pub fn too_long(most: usize) -> String {
        fill("forms.validation.titleMax", &[("max", &most)])
    }

    pub const LIMITS: Word = Key("forms.rename.fieldDescription");
    pub const SAVE: Word = Key("forms.common.save");
}

pub mod download {
    use super::{Key, Word, fill};

    pub const HINT: Word = Key("platform.download.description");
    pub const FORMAT: Word = Key("forms.download.format");
    pub const NAME: Word = Key("forms.download.fileName");
    pub const PLACEHOLDER: Word = Key("forms.download.fileNamePlaceholder");

    pub fn title(title: &str) -> String {
        fill("forms.download.title", &[("title", &title)])
    }

    pub fn submit(format: &str) -> String {
        fill("forms.download.downloadAs", &[("format", &format)])
    }
}

pub mod editor;
pub mod leave;
pub mod letter;
#[cfg(target_os = "macos")]
pub mod menu_bar;
pub mod number;
pub mod old_lanjut;
pub mod profiles;
pub mod tracker;
pub mod window;

pub mod export {
    use super::{Key, Ours, Own, Word};

    pub const PDF: Word = Own("PDF");
    pub const DOCX: Word = Own("DOCX");
    pub const TEXT: Word = Own("TXT");
    pub const YAML: Word = Own("YAML");
    pub const JSON: Word = Own("JSON");
    pub const PDF_HINT: Word = Key("forms.download.formatHint.pdf");
    pub const DOCX_HINT: Word = Key("forms.download.formatHint.docx");
    pub const YAML_HINT: Word = Key("forms.download.formatHint.yaml");
    pub const TEXT_HINT: Word = Key("forms.download.formatHint.txt");
    pub const JSON_HINT: Word = Key("forms.download.formatHint.json");
    pub const FAILED: Word = Ours([
        "The export did not finish",
        "Ekspornya gagal",
        "L'export n'a pas abouti",
        "La exportación no se completó",
        "Der Export wurde nicht abgeschlossen",
        "A exportação não foi concluída",
        "导出没有完成",
    ]);
    pub const SHOW: Word = super::library::SHOW_FILE;

    const DONE: Word = Ours([
        "Downloaded {name}",
        "{name} sudah diunduh",
        "{name} téléchargé",
        "Se descargó {name}",
        "{name} heruntergeladen",
        "{name} baixado",
        "已下载 {name}",
    ]);

    pub fn done(name: &str) -> String {
        DONE.fill(&[("name", &name)])
    }
}

pub mod import {
    use super::{Key, Word};

    pub const PDF_EMPTY: Word = Key("forms.import.errorEmpty");
    pub const PDF_LOCKED: Word = Key("forms.import.errorEncrypted");
    pub const PDF_BROKEN: Word = Key("forms.import.errorGeneric");
    pub const DISCLAIMER: Word = Key("forms.import.disclaimer");
    pub const REPORT: Word = Key("forms.import.reportIssue");
    pub const DROP: Word = Key("forms.import.dropPrompt");
    pub const DROP_HINT: Word = Key("forms.import.hint");
    pub const READING: Word = Key("forms.import.parsing");
    pub const UNSUPPORTED: Word = Key("forms.import.errorUnsupported");
    pub const TOO_LARGE: Word = Key("forms.import.errorTooLarge");
    pub const INVALID: Word = Key("forms.import.errorInvalidData");
    pub const READY: Word = Key("forms.import.parsed");
    pub const REMOVE: Word = Key("forms.import.remove");
}

pub mod save {
    use super::{Key, Ours, Word};

    pub const FAILED: Word = Key("editor.saveStatus.failed");
    pub const CONFLICT_BODY: Word = Ours([
        "Another window or program changed or deleted the file, so Lanjut did not save over it. Which version do you want to keep?",
        "Jendela atau program lain mengubah atau menghapus berkasnya, jadi Lanjut nggak menimpanya. Versi mana yang mau kamu pakai?",
        "Une autre fenêtre ou un autre programme a modifié ou supprimé le fichier, donc Lanjut ne l'a pas remplacé. Quelle version voulez-vous garder ?",
        "Otra ventana u otro programa cambió o eliminó el archivo, así que Lanjut no lo sobrescribió. ¿Qué versión quieres conservar?",
        "Ein anderes Fenster oder Programm hat die Datei geändert oder gelöscht. Lanjut hat sie deshalb nicht überschrieben. Welche Version möchtest du behalten?",
        "Outra janela ou outro programa alterou ou excluiu o arquivo, então o Lanjut não o substituiu. Qual versão você quer manter?",
        "另一个窗口或程序修改或删除了这个文件，所以 Lanjut 没有覆盖它。你想保留哪个版本？",
    ]);
}

pub mod problem {
    use super::{Ours, Word};

    const DAMAGED: Word = Ours([
        "The file is damaged: {reason}",
        "Berkasnya rusak: {reason}",
        "Le fichier est endommagé : {reason}",
        "El archivo está dañado: {reason}",
        "Die Datei ist beschädigt: {reason}",
        "O arquivo está danificado: {reason}",
        "文件已损坏：{reason}",
    ]);

    pub fn unreadable(reason: &str) -> String {
        DAMAGED.fill(&[("reason", &reason)])
    }

    pub const NEWER: Word = Ours([
        "A newer version of Lanjut saved this file. Update the app to open it.",
        "Berkas ini disimpan versi Lanjut yang lebih baru. Perbarui aplikasinya untuk membukanya.",
        "Une version plus récente de Lanjut a enregistré ce fichier. Mettez l'app à jour pour l'ouvrir.",
        "Una versión más reciente de Lanjut guardó este archivo. Actualiza la app para abrirlo.",
        "Eine neuere Version von Lanjut hat diese Datei gespeichert. Aktualisiere die App, um sie zu öffnen.",
        "Uma versão mais nova do Lanjut salvou este arquivo. Atualize o app para abri-lo.",
        "这个文件由更新版本的 Lanjut 保存。请更新应用后再打开。",
    ]);
    pub const OLDER: Word = Ours([
        "An old version of Lanjut saved this file. Open it in the web app, then export it again.",
        "Berkas ini disimpan versi Lanjut yang lama. Buka di aplikasi web, lalu ekspor lagi.",
        "Une ancienne version de Lanjut a enregistré ce fichier. Ouvrez-le dans l'app web, puis exportez-le à nouveau.",
        "Una versión antigua de Lanjut guardó este archivo. Ábrelo en la app web y vuelve a exportarlo.",
        "Eine alte Version von Lanjut hat diese Datei gespeichert. Öffne sie in der Web-App und exportiere sie dann erneut.",
        "Uma versão antiga do Lanjut salvou este arquivo. Abra-o no app da web e exporte de novo.",
        "这个文件由旧版 Lanjut 保存。请在网页版中打开，再重新导出。",
    ]);
}

pub mod theme {
    use super::{Key, Word};

    pub const SYSTEM: Word = Key("profile.themeSystem");
    pub const LIGHT: Word = Key("profile.themeLight");
    pub const DARK: Word = Key("profile.themeDark");
}

#[cfg(test)]
mod tests {
    use super::library::delete_body;

    #[test]
    fn the_question_before_a_delete_names_the_letters_that_go_too() {
        let body = |letters| crate::asks::text_of(&delete_body("Mine", letters));
        assert!(!body(0).contains("letter"), "{}", body(0));
        assert!(body(1).contains("and its cover letter"), "{}", body(1));
        assert!(body(2).contains("its 2 cover letters"), "{}", body(2));
    }
}
