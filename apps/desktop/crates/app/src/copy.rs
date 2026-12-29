//! Every text that the interface shows, in English. Keep new copy here, so a
//! translation has one file to work from. Field labels and placeholders come
//! from the section registry of `lanjut-core`.

pub const APP: &str = "Lanjut";

pub mod shell {
    pub const TAGLINE: &str = "ATS Resume Builder";
    pub const PAGES: &str = "Pages";
    pub const OTHER: &str = "Other";
    pub const WORKSPACE: &str = "Workspace";
    pub const EDITOR: &str = "Editor";
    pub const GUIDE: &str = "Guide";
    pub const FEEDBACK: &str = "Send feedback";
    pub const SETTINGS: &str = "Settings";
    pub const DARK: &str = "Dark theme";
    pub const MORE: &str = "More settings";
    pub const CHANGELOG: &str = "Changelog";
    pub const SUPPORT: &str = "Support";
    pub const STAR: &str = "Star on GitHub";
    pub const FOLD: &str = "Toggle sidebar";
    pub const GUEST: &str = "Guest";
    pub const NO_JOB: &str = "No job title";
    pub const NO_EMAIL: &str = "No email";
    pub const NO_PLACE: &str = "No location";
    pub const SWITCH: &str = "Switch to";
    pub const RESTORE: &str = "Restore from backup";

    pub fn version() -> String {
        format!("Version {}", env!("CARGO_PKG_VERSION"))
    }

    pub fn profile_menu(name: &str) -> String {
        format!("Profile menu for {name}")
    }

    pub fn resumes(count: usize) -> String {
        match count {
            0 => "No resumes".into(),
            1 => "1 resume".into(),
            _ => format!("{count} resumes"),
        }
    }
}

pub mod preferences {
    pub const TITLE: &str = "Preferences";
    pub const HINT: &str = "How Lanjut looks and moves on this device.";
    pub const THEME: &str = "Theme";
    pub const THEME_HINT: &str = "Light, dark, or the same as your device.";
    pub const ANIMATION: &str = "Animation";
    pub const ANIMATION_HINT: &str = "Off stops movement on screen. System follows your device.";
    pub const SYSTEM: &str = "System";
    pub const ON: &str = "On";
    pub const OFF: &str = "Off";
    pub const CLOSE: &str = "Close";
}

pub mod library {
    pub const SEARCH: &str = "Search your resume";
    pub const NEW: &str = "New resume";
    pub const VIEW: &str = "View";
    pub const SORT: &str = "Sort by";
    pub const LAYOUT: &str = "Layout";
    pub const BY_EDIT: &str = "Last edited";
    pub const BY_NAME: &str = "Name (A–Z)";
    pub const GRID: &str = "Grid";
    pub const LIST: &str = "List";
    pub const EMPTY_TITLE: &str = "No resumes yet";
    pub const EMPTY_BODY: &str = "Nothing is saved on this device yet. Start from an example filled with your profile, or pick a template first.";
    pub const START_SAMPLE: &str = "Start from an example";
    pub const RESTORE_TITLE: &str = "Used Lanjut on another device?";
    pub const RESTORE_HINT: &str = "Drop the backup file to restore it.";
    pub const NO_MATCH: &str = "No resumes match";
    pub const RENAME: &str = "Rename";
    pub const DUPLICATE: &str = "Duplicate";
    pub const DOWNLOAD: &str = "Download";
    pub const DELETE: &str = "Delete";
    pub const MORE: &str = "Menu";
    pub const UNTITLED: &str = "Untitled resume";
    pub const THANKS: &str = "Thanks to everyone building Lanjut";
    pub const THANKS_BODY: &str = "Lanjut is free and open source, and it grows with every contribution. Translate it into your language, fix a bug, or build the feature you wish it had.";
    pub const CONTRIBUTE: &str = "Contribute on GitHub";
    pub const BAD_FILES: &str = "Some files could not be opened";
    pub const BAD_FILES_BODY: &str = "Lanjut left them as they are.";
    pub const SHOW_FILE: &str = "Show in folder";
    pub const LOAD_FAILED: &str = "Couldn't load your resumes";
    pub const TRY_AGAIN: &str = "Try again";
    pub const UNDO: &str = "Undo";

    pub fn empty_title(profile: Option<&str>) -> String {
        profile.map_or_else(
            || EMPTY_TITLE.into(),
            |name| format!("No resumes in {name} yet"),
        )
    }

    pub const EMPTY_PROFILE: &str = "Each profile keeps its own resumes. Start one below, or switch profiles from your avatar in the top bar.";

    pub fn create(query: &str) -> String {
        format!("Create “{query}”")
    }

    pub fn open(title: &str) -> String {
        format!("Open {title}")
    }

    pub fn copy_of(title: &str) -> String {
        format!("Copy of {title}")
    }

    pub fn ready(percent: u32) -> String {
        format!("{percent}% ready")
    }

    pub fn facts(template: &str, when: &str) -> String {
        format!("{template} · Edited {when}")
    }

    pub fn delete_title(title: &str) -> String {
        format!("Delete {title}?")
    }

    pub fn delete_body(title: &str) -> String {
        format!("This will delete {title}. You'll have a few seconds to undo. Are you sure?")
    }

    pub fn deleted(title: &str) -> String {
        format!("Deleting \"{title}\"...")
    }
}

pub mod time {
    pub const NOW: &str = "now";

    pub fn ago(count: i64, unit: &str) -> String {
        let plural = if count == 1 { "" } else { "s" };
        format!("{count} {unit}{plural} ago")
    }
}

pub mod create {
    pub const TITLE: &str = "Create a new resume";
    pub const HINT: &str = "Pick a look first, then choose what fills it.";
    pub const TEMPLATE: &str = "Template";
    pub const TEMPLATE_HINT: &str =
        "Every template shows your content. You can switch any time in the editor.";
    pub const CONTENT: &str = "Content";
    pub const CONTENT_TITLE: &str = "What goes in it?";
    pub const CONTENT_HINT: &str =
        "Your new resume opens as \"Untitled resume\". Rename it from the library or the editor.";
    pub const SAMPLE: &str = "Sample";
    pub const SAMPLE_HINT: &str = "A filled-in example that you edit into your own.";
    pub const BLANK: &str = "Blank";
    pub const BLANK_HINT: &str = "Every section, empty and ready for your words.";
    pub const IMPORT: &str = "Import a file";
    pub const IMPORT_HINT: &str = "Bring a JSON resume from Lanjut.";
    pub const DROP: &str = "Drop a JSON file here, or click to browse";
    pub const DROP_HINT: &str = "Your file is read on your device and never uploaded.";
    pub const WAITING: &str = "Drop a file to see your resume here.";
    pub const READY: &str = "Ready to import";
    pub const REMOVE: &str = "Remove file";
    pub const CREATE: &str = "Create resume";
    pub const CANCEL: &str = "Cancel";
    pub const BACK: &str = "Back";
    pub const NEXT: &str = "Next";

    /// The words around the name of the profile.
    pub const PROFILE: &str = "This resume goes into the profile ";
    pub const PROFILE_FILLS: &str = " and starts with its personal information and summary.";
}

pub mod templates {
    pub fn description(id: &str) -> &'static str {
        match id {
            "awal" => {
                "A clean, single-column ATS-safe starter. Linear reading order, no columns or tables, with room for every section."
            }
            "ketat" => {
                "A compact serif classic: centered ruled section headings, right-aligned contact column, and italic dates. Dense without feeling cramped."
            }
            "klasik" => {
                "A traditional all-serif CV: centered name and contacts, quiet centered headings, and italic dates. Timeless and formal."
            }
            _ => "",
        }
    }
}

pub mod rename {
    pub const TITLE: &str = "Rename";
    pub const HINT: &str = "You can rename this resume label to whatever you want. If the value of the label is same as before, it won't be saved.";
    pub const LABEL: &str = "Resume label";
    pub const PLACEHOLDER: &str = "e.g: Software Engineer";
    pub const LIMITS: &str = "At least 3 characters or up. Max 100 characters.";
    pub const SAVE: &str = "Save";
}

pub mod download {
    pub const HINT: &str = "Pick a format and name your file.";
    pub const FORMAT: &str = "Format";
    pub const NAME: &str = "File name";
    pub const PLACEHOLDER: &str = "Software Engineer";

    pub fn title(title: &str) -> String {
        format!("Download {title}")
    }

    pub fn submit(format: &str) -> String {
        format!("Download {format}")
    }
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
    pub const TEXT: &str = "TXT";
    pub const JSON: &str = "JSON";
    pub const PDF_HINT: &str = "Keeps your layout. Best for email and most job sites.";
    pub const TEXT_HINT: &str = "Plain text with no layout, for pasting into application forms.";
    pub const JSON_HINT: &str = "Structured data, for a backup or for another app.";
    pub const FAILED: &str = "The export did not finish";
    pub const SHOW: &str = "Show in folder";

    pub fn done(name: &str) -> String {
        format!("Downloaded {name}")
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
    pub const SYSTEM: &str = "System";
    pub const LIGHT: &str = "Light";
    pub const DARK: &str = "Dark";
}
