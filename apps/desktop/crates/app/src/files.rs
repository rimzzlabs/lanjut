//! Import and export through the file dialogs of Windows.

use std::path::{Path, PathBuf};

use gpui::{App, Window};
use gpui_component::{WindowExt as _, button::Button, notification::Notification};
use lanjut_core::backup::{BackupError, parse_backup};
use lanjut_core::export_text::to_text;
use lanjut_core::interchange::{ReadError, from_json, to_json};
use lanjut_core::model::Resume;
use lanjut_core::pdf::to_pdf;
use lanjut_core::store::{Store, write_atomic};

use crate::{copy, problems};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    Pdf,
    Text,
    Json,
}

impl Format {
    pub const ALL: [Self; 3] = [Self::Pdf, Self::Text, Self::Json];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Pdf => copy::export::PDF,
            Self::Text => copy::export::TEXT,
            Self::Json => copy::export::JSON,
        }
    }

    pub const fn hint(self) -> &'static str {
        match self {
            Self::Pdf => copy::export::PDF_HINT,
            Self::Text => copy::export::TEXT_HINT,
            Self::Json => copy::export::JSON_HINT,
        }
    }

    pub const fn extension(self) -> &'static str {
        match self {
            Self::Pdf => "pdf",
            Self::Text => "txt",
            Self::Json => "json",
        }
    }

    pub fn bytes(self, resume: &Resume) -> Result<Vec<u8>, String> {
        match self {
            Self::Pdf => to_pdf(resume),
            Self::Text => Ok(to_text(resume).into_bytes()),
            Self::Json => Ok(to_json(resume).into_bytes()),
        }
    }
}

/// A title as a file name that Windows accepts.
pub fn file_name(title: &str, format: Format) -> String {
    let extension = format.extension();
    let mut name = title.trim();
    if let Some((start, end)) = name.rsplit_once('.')
        && end.eq_ignore_ascii_case(extension)
    {
        name = start;
    }
    let mut clean = String::new();
    for c in name.chars() {
        if !c.is_control() && !"\\/:*?\"<>|".contains(c) {
            clean.push(c);
        } else if !clean.ends_with('-') {
            clean.push('-');
        }
    }
    let clean = clean.trim_matches([' ', '.']);
    let clean = if clean.is_empty() { "resume" } else { clean };
    format!("{clean}.{extension}")
}

fn documents() -> PathBuf {
    std::env::var_os("USERPROFILE").map_or_else(PathBuf::new, |home| {
        let documents = Path::new(&home).join("Documents");
        if documents.is_dir() {
            documents
        } else {
            home.into()
        }
    })
}

/// Asks for a place, writes the file there, and tells the person.
pub fn export(resume: Resume, name: &str, format: Format, window: &mut Window, cx: &mut App) {
    let suggestion = file_name(name, format);
    let answer = cx.prompt_for_new_path(&documents(), Some(&suggestion));
    window
        .spawn(cx, async move |cx| {
            let path = match answer.await {
                Ok(Ok(Some(path))) => path,
                Ok(Err(error)) => {
                    let message = error.to_string();
                    cx.update(|window, cx| failed(copy::export::FAILED, message, window, cx))
                        .ok();
                    return;
                }
                _ => return,
            };
            let target = path.clone();
            let written = cx
                .background_executor()
                .spawn(async move {
                    let bytes = format.bytes(&resume)?;
                    write_atomic(&target, &bytes).map_err(|error| error.to_string())
                })
                .await;
            cx.update(|window, cx| match written {
                Ok(()) => exported(path, window, cx),
                Err(message) => failed(copy::export::FAILED, message, window, cx),
            })
            .ok();
        })
        .detach();
}

fn exported(path: PathBuf, window: &mut Window, cx: &mut App) {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let note = Notification::success(copy::export::done(&name))
        .action(move |_, _, _| {
            let path = path.clone();
            Button::new("show-export")
                .label(copy::export::SHOW)
                .on_click(move |_, _, cx| cx.reveal_path(&path))
        })
        .autohide(true);
    window.push_notification(note, cx);
}

pub fn failed(title: &'static str, message: String, window: &mut Window, cx: &mut App) {
    let note = Notification::error(message).title(title).autohide(false);
    window.push_notification(note, cx);
}

/// What the person hears after an import.
#[derive(Debug, PartialEq, Eq)]
pub struct Imported {
    pub message: String,
    pub notes: Vec<String>,
}

pub fn parse(text: &str, name: &str) -> Result<Resume, String> {
    from_json(text, name).map_err(|error| match error {
        ReadError::Syntax(_) => copy::import::NOT_JSON.into(),
        ReadError::Schema(issues) => copy::import::invalid_resume(
            &issues
                .iter()
                .take(3)
                .map(|issue| format!("{}: {}", issue.path, issue.message))
                .collect::<Vec<_>>()
                .join("; "),
        ),
    })
}

/// The text of a file and its name without the extension.
fn read(path: &Path) -> Result<(String, String), String> {
    let bytes = std::fs::read(path).map_err(|error| error.to_string())?;
    let text = String::from_utf8(bytes).map_err(|_| copy::import::NOT_JSON.to_string())?;
    let name = path.file_stem().unwrap_or_default().to_string_lossy();
    Ok((text, name.into()))
}

/// Reads one résumé from a file, and saves nothing.
pub fn read_resume(path: &Path) -> Result<Resume, String> {
    let (text, name) = read(path)?;
    parse(&text, &name)
}

/// Reads a résumé file or a profile backup into the library.
pub fn import_text(store: &Store, text: &str, name: &str) -> Result<Imported, String> {
    match parse_backup(text) {
        Ok(backups) => {
            let summary = store
                .import_backup(&backups)
                .map_err(|error| problems::save_error(&error))?;
            let mut notes = Vec::new();
            if summary.refused > 0 {
                notes.push(copy::import::refused(summary.refused));
            }
            if summary.applications > 0 {
                notes.push(copy::import::applications(summary.applications));
            }
            Ok(Imported {
                message: copy::import::backup(summary.added, summary.updated, summary.kept),
                notes,
            })
        }
        Err(BackupError::NewerVersion) => Err(copy::import::NEWER.into()),
        Err(BackupError::Invalid) => Err(copy::import::INVALID.into()),
        Err(BackupError::Syntax) => Err(copy::import::NOT_JSON.into()),
        Err(BackupError::ResumeFile | BackupError::NotBackup) => {
            let resume = parse(text, name)?;
            store
                .save_resume(&resume, None)
                .map_err(|error| problems::save_error(&error))?;
            Ok(Imported {
                message: copy::import::resume(&resume.title),
                notes: Vec::new(),
            })
        }
    }
}

pub fn import_file(store: &Store, path: &Path) -> Result<Imported, String> {
    let (text, name) = read(path)?;
    import_text(store, &text, &name)
}

#[cfg(test)]
mod tests {
    use super::*;
    use lanjut_core::model::sample;

    #[test]
    fn a_title_becomes_a_safe_file_name() {
        assert_eq!(
            file_name("CV: Ada / 2026", Format::Pdf),
            "CV- Ada - 2026.pdf"
        );
        assert_eq!(file_name("  ...  ", Format::Text), "resume.txt");
        assert_eq!(file_name("Ada.pdf", Format::Pdf), "Ada.pdf");
    }

    #[test]
    fn an_exported_file_imports_as_a_new_resume() {
        let folder = std::env::temp_dir().join(format!("lanjut-files-{}", std::process::id()));
        let store = Store::open(&folder).unwrap();
        let bytes = Format::Json.bytes(&sample("en", "My résumé")).unwrap();
        let imported = import_text(&store, &String::from_utf8(bytes).unwrap(), "file").unwrap();
        assert!(imported.message.contains("My résumé"));
        assert_eq!(store.load().unwrap().resumes.len(), 1);
        assert!(import_text(&store, "%PDF-1.7", "file").is_err());
        assert!(import_text(&store, "{}", "file").is_err());
        std::fs::remove_dir_all(folder).unwrap();
    }
}
