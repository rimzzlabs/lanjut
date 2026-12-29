//! Every text that the interface shows, in English. Keep new copy here, so a
//! translation has one file to work from. Field labels and placeholders come
//! from the section registry of `lanjut-core`.

pub const APP: &str = "Lanjut";

pub mod library {
    pub const TITLE: &str = "Your résumés";
    pub const NEW: &str = "New résumé";
    pub const IMPORT: &str = "Import";
    pub const IMPORT_HINT: &str = "Open a Lanjut résumé file (.json) or a profile backup";
    pub const EMPTY_TITLE: &str = "No résumés yet";
    pub const EMPTY_BODY: &str = "Start from a sample or a blank page. You can also import a résumé file or a profile backup from the Lanjut web app.";
    pub const RENAME: &str = "Rename";
    pub const DUPLICATE: &str = "Duplicate";
    pub const DELETE: &str = "Delete";
    pub const MORE: &str = "More actions";
    pub const UNTITLED: &str = "Untitled résumé";
    pub const BAD_FILES: &str = "Some files could not be opened";
    pub const BAD_FILES_BODY: &str = "Lanjut left them as they are.";
    pub const SHOW_FILE: &str = "Show in folder";
    pub const LOAD_FAILED: &str = "Lanjut could not read its data folder";
    pub const TRY_AGAIN: &str = "Try again";

    pub fn open(title: &str) -> String {
        format!("Open {title}")
    }

    pub fn copy_of(title: &str) -> String {
        format!("{title} (copy)")
    }

    pub fn edited(when: &str) -> String {
        format!("Edited {when}")
    }

    pub fn delete_title(title: &str) -> String {
        format!("Delete “{title}”?")
    }

    pub const DELETE_BODY: &str =
        "This removes the résumé from this computer. You cannot undo this.";
}

pub mod time {
    pub const NOW: &str = "just now";

    pub fn ago(count: i64, unit: &str) -> String {
        let plural = if count == 1 { "" } else { "s" };
        format!("{count} {unit}{plural} ago")
    }
}

pub mod create {
    pub const TITLE: &str = "New résumé";
    pub const NAME: &str = "Name";
    pub const NAME_PLACEHOLDER: &str = "Untitled résumé";
    pub const TEMPLATE: &str = "Template";
    pub const START: &str = "Start from";
    pub const SAMPLE: &str = "A sample you can edit";
    pub const BLANK: &str = "A blank page";
    pub const LANGUAGE: &str = "Résumé language";
    pub const CREATE: &str = "Create";
    pub const CANCEL: &str = "Cancel";
}

pub mod rename {
    pub const TITLE: &str = "Rename résumé";
    pub const SAVE: &str = "Rename";
}

pub mod editor {
    pub const BACK: &str = "All résumés";
    pub const UNDO: &str = "Undo";
    pub const REDO: &str = "Redo";
    pub const EXPORT: &str = "Export";
    pub const DOCUMENT: &str = "Document";
    pub const HEADER: &str = "Personal information";
    pub const FILE_NAME: &str = "Résumé name";
    pub const TEMPLATE: &str = "Template";
    pub const LANGUAGE: &str = "Résumé language";
    pub const FONT: &str = "Font";
    pub const TEMPLATE_FONT: &str = "Template default";
    pub const ICONS: &str = "Show contact icons";
    pub const LINKS: &str = "Links";
    pub const LINK_ADDRESS: &str = "Address";
    pub const LINK_PLACEHOLDER: &str = "linkedin.com/in/you";
    pub const ADD_LINK: &str = "Add link";
    pub const REMOVE_LINK: &str = "Remove link";
    pub const ADD_ENTRY: &str = "Add entry";
    pub const REMOVE_ENTRY: &str = "Remove entry";
    pub const EMPTY_ENTRY: &str = "New entry";
    pub const MOVE_UP: &str = "Move section up";
    pub const MOVE_DOWN: &str = "Move section down";
    pub const HIDE: &str = "Hide section";
    pub const SHOW: &str = "Show section";
    pub const SECTION_TITLE: &str = "Section title";
    pub const NEW_SECTION: &str = "New section";
    pub const ADD_TEXT_SECTION: &str = "Add text section";
    pub const ADD_LIST_SECTION: &str = "Add list section";
    pub const REMOVE_SECTION: &str = "Remove section";
    pub const COLUMNS: &str = "Two columns";
    pub const PROFICIENCY: &str = "Show proficiency";
    pub const NO_LEVEL: &str = "No level";
    pub const DATE_HINT: &str = "Such as Jan 2023, 2023, or Present";
    pub const UNKNOWN_SECTION: &str =
        "This version of Lanjut cannot edit this section. It stays in the résumé.";
    pub const EMPTY_SECTION: &str = "Nothing here yet. An empty section does not print.";

    pub fn page(number: usize, count: usize) -> String {
        format!("{number}/{count}")
    }

    pub fn other_template(id: &str) -> String {
        format!(
            "This résumé uses the template “{id}”, which the desktop app cannot draw yet. The preview and the PDF use Awal. The résumé keeps “{id}” until you pick another template."
        )
    }
}

pub mod rich {
    pub const BOLD: &str = "Bold (Ctrl+B)";
    pub const ITALIC: &str = "Italic (Ctrl+I)";
    pub const BULLETS: &str = "Bulleted list";
    pub const NUMBERS: &str = "Numbered list";
    pub const LINK: &str = "Link";
    pub const HINT: &str = "**bold**, *italic*, [link](address), - list, 1. list";
}

pub mod export {
    pub const PDF: &str = "PDF";
    pub const TEXT: &str = "Plain text (.txt)";
    pub const JSON: &str = "Lanjut file (.json)";
    pub const FAILED: &str = "The export did not finish";
    pub const SHOW: &str = "Show in folder";

    pub fn done(name: &str) -> String {
        format!("Exported {name}")
    }
}

pub mod import {
    pub const FAILED: &str = "Nothing was imported";
    pub const NOT_JSON: &str = "This file is not a Lanjut résumé or backup.";
    pub const NEWER: &str = "A newer version of Lanjut made this file.";
    pub const INVALID: &str = "This backup is damaged or incomplete.";

    pub fn invalid_resume(details: &str) -> String {
        format!("This résumé file has a problem: {details}")
    }

    pub fn resume(title: &str) -> String {
        format!("Imported “{title}”")
    }

    fn resumes(count: usize) -> String {
        let plural = if count == 1 { "" } else { "s" };
        format!("{count} résumé{plural}")
    }

    pub fn backup(added: usize, updated: usize, kept: usize) -> String {
        format!(
            "Backup imported: {} added, {updated} updated, {kept} already up to date.",
            resumes(added)
        )
    }

    pub fn refused(count: usize) -> String {
        format!(
            "{} not imported, because the file on this computer cannot be replaced.",
            resumes(count)
        )
    }

    pub fn applications(count: usize) -> String {
        let plural = if count == 1 { "" } else { "s" };
        format!(
            "The backup also holds {count} job application{plural}. Lanjut keeps them, but the desktop app does not show them yet."
        )
    }
}

pub mod save {
    pub const FAILED: &str = "Not saved";
    pub const CONFLICT_TITLE: &str = "This résumé changed somewhere else";
    pub const CONFLICT_BODY: &str = "Another window or program changed or deleted the file, so Lanjut did not save over it. Which version do you want to keep?";
    pub const LOAD_SAVED: &str = "Open the saved version";
    pub const KEEP_COPY: &str = "Keep mine as a copy";
    pub const REFUSED_TITLE: &str = "Lanjut cannot replace this file";
    pub const IO_TITLE: &str = "Lanjut could not save your last change";
    pub const IO_BODY: &str =
        "Your changes are still on screen. Export a copy before you close this window.";
    pub const TRY_AGAIN: &str = "Try again";
    pub const LEAVE_TITLE: &str = "Leave without saving?";
    pub const LEAVE_BODY: &str = "Your last changes are not saved. They are lost if you leave now.";
    pub const LEAVE: &str = "Leave without saving";
    pub const STAY: &str = "Stay";
    pub const GONE: &str = "The saved version is gone. Keep yours as a copy.";
}

pub mod problem {
    pub fn unreadable(reason: &str) -> String {
        format!("The file is damaged: {reason}")
    }

    pub const NEWER: &str = "A newer version of Lanjut saved this file. Update the app to open it.";
    pub const OLDER: &str =
        "An old version of Lanjut saved this file. Open it in the web app, then export it again.";
}

pub mod theme {
    pub const LABEL: &str = "Theme";
    pub const SYSTEM: &str = "Same as Windows";
    pub const LIGHT: &str = "Light";
    pub const DARK: &str = "Dark";
}
