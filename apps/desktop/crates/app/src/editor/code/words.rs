//! The words of the code mode, as in `editor.code` of the web copy.

pub const MODE: &str = "Editor mode";
pub const FORM: &str = "Form";
pub const CODE: &str = "Code";
pub const VIEW: &str = "View";
pub const SPLIT: &str = "Split";
pub const PREVIEW: &str = "Preview";
pub const FORMAT: &str = "Format";
pub const VALID: &str = "Applied";
pub const INVALID: &str = "Not applied";
pub const PENDING: &str = "Checking";
pub const DISCARD_TITLE: &str = "Discard this text?";
pub const DISCARD_HINT: &str =
    "The text has an error, so Lanjut did not apply it. The resume keeps its last valid version.";
pub const KEEP: &str = "Keep editing";
pub const DISCARD: &str = "Discard";
pub const UNAPPLIED: &str =
    "The code holds a text that Lanjut did not apply, because it has an error.";
pub const DEVELOPER: &str = "Developer mode";
pub const DEVELOPER_HINT: &str =
    "Adds a Form and Code switch to the editor. Edit a resume as Markdown, YAML, or JSON.";

pub fn label(format: &str) -> String {
    format!("Resume as {format}")
}

pub fn more(count: usize) -> String {
    format!("+{count} more")
}

pub fn ignored(count: usize) -> String {
    if count == 1 {
        "Applied, but 1 block has no field in its section and is left out".into()
    } else {
        format!("Applied, but {count} blocks have no field in their section and are left out")
    }
}
