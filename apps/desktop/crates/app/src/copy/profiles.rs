//! The words of the profiles, as in the web app.

pub const NEW: &str = "New profile";
pub const NEW_HINT: &str = "Keep one profile for each kind of job or job market. Each profile keeps its own resumes, and new resumes start with its information.";
pub const ADD: &str = "Add new profile";
pub const CREATE: &str = "Add profile";
pub const PROFILE: &str = "Profile";
pub const PROFILE_HINT: &str =
    "Your personal information and summary. New resumes in this profile start with them.";
pub const EDIT: &str = "Edit profile";
pub const NAME_REQUIRED: &str = "Enter a first name. It names this profile.";
pub const SAVED: &str = "Profile saved on this device";
pub const SWITCH: &str = "Switch";
pub const CANCEL: &str = "Cancel";

pub const DELETE: &str = "Delete profile";
pub const DELETE_HINT: &str =
    "Its resumes move to a profile you pick. Only the information saved in this profile goes away.";
pub const MOVE_TO: &str = "Move resumes to";

pub const EXPORT: &str = "Export profile";
pub const EXPORT_TITLE: &str = "Export profiles";
pub const EXPORT_HINT: &str = "Pick the profiles to put in the backup. You get one file. Import it on another device to carry on there.";
pub const ALL: &str = "Select all";
pub const NONE: &str = "Clear all";
pub const BACKUP_ALL: &str = "Back up all profiles";
pub const BACKUP_SAVED: &str = "Backup downloaded";
pub const BACKUP_FAILED: &str = "Couldn't make the backup. Try again.";

pub const RESTORE_HINT: &str = "Pick the profiles to restore. Nothing on this device is deleted, and the newer copy of each resume stays. Lanjut switches to the first profile you pick.";
pub const NOTHING_NEW: &str = "This device already has everything in this file.";
pub const UP_TO_DATE: &str = "Already up to date";
pub const RESTORE_FAILED: &str = "Couldn't save the import. Try again.";
pub const NOT_BACKUP: &str = "This file is not a Lanjut profile backup.";
pub const ONE_RESUME: &str =
    "This file holds one resume. Import it from the Document tab in the editor.";
pub const NEWER: &str =
    "A newer version of Lanjut made this file. Update Lanjut, then import it again.";
pub const UNREADABLE: &str = "Couldn't read this file.";
pub const TOO_LARGE: &str = "This file is too large to be a profile backup.";

pub const SELECT_EXPORT: &str = "Export";
pub const SELECT_DELETE: &str = "Delete";
pub const CLEAR: &str = "Clear selection";

pub const SAME_HINT: &str = "Two profiles with one name are hard to tell apart in the switcher. Change the name, or keep it.";
pub const SAME_KEPT: &str = "You kept this name. Both profiles show it.";
pub const SAME_KEEP: &str = "Keep this name";
pub const SAME_CONFIRM: &str = "Two profiles with one name are hard to tell apart in the switcher. Save with this name anyway?";
pub const SAME_CHANGE: &str = "Change name";
pub const SAME_SAVE: &str = "Save anyway";

pub fn plural(count: usize, one: &str, many: &str) -> String {
    format!("{count} {}", if count == 1 { one } else { many })
}

pub fn same_title(name: &str) -> String {
    format!("Another profile is named {name}")
}

pub fn created(name: &str) -> String {
    format!("{name} is saved on this device.")
}

pub fn select(name: &str) -> String {
    format!("Select {name}")
}

pub fn selected(count: usize) -> String {
    format!("{count} selected")
}

pub fn delete_title(names: &[String]) -> String {
    match names {
        [name] => format!("Delete {name}?"),
        _ => format!("Delete {} profiles?", names.len()),
    }
}

pub fn delete_lost(count: usize) -> String {
    let what = if count == 1 {
        "This profile and the information saved in it will be lost".into()
    } else {
        format!("These {count} profiles and the information saved in them will be lost")
    };
    format!("{what}: the name, contact details, links, photo, and summary. This cannot be undone.")
}

pub fn delete_move(count: usize) -> String {
    let what = plural(count, "resume moves", "resumes move");
    format!("{what} here, so no resume is lost.")
}

pub fn delete_action(count: usize) -> String {
    match count {
        1 => DELETE.into(),
        _ => format!("Delete {count} profiles"),
    }
}

pub fn download(count: usize) -> String {
    match count {
        0 => "Download".into(),
        _ => format!("Download {}", plural(count, "profile", "profiles")),
    }
}

pub fn restore_title(count: usize) -> String {
    format!("Restore {}?", plural(count, "profile", "profiles"))
}

pub fn restore_action(count: usize) -> String {
    match count {
        0 => "Restore".into(),
        _ => format!("Restore {}", plural(count, "profile", "profiles")),
    }
}

pub fn restored(names: &[String]) -> String {
    match names {
        [name] => format!("{name} imported"),
        _ => format!("{} profiles restored", names.len()),
    }
}

pub fn refused(count: usize) -> String {
    format!(
        "{} not restored, because the file on this computer cannot be replaced.",
        plural(count, "resume was", "resumes were")
    )
}

/// What restoring a profile changes.
pub fn plan(status: &str, new: usize, newer: usize, same: usize, applications: usize) -> String {
    let mut parts = vec![status.to_owned()];
    if new > 0 {
        parts.push(plural(new, "new resume", "new resumes"));
    }
    if newer > 0 {
        parts.push(format!("{newer} newer"));
    }
    if same > 0 {
        parts.push(format!("{same} up to date"));
    }
    if applications > 0 {
        parts.push(plural(applications, "application", "applications"));
    }
    parts.join(" · ")
}

pub const STATUS_ADD: &str = "New profile";
pub const STATUS_UPDATE: &str = "Newer details";
pub const STATUS_HERE: &str = "On this device";
