//! Import and export through the file dialogs of Windows.

use std::path::{Path, PathBuf};

use gpui::{App, SharedString, Window};
use gpui_component::{WindowExt as _, button::Button, notification::Notification};
use lanjut_core::docx::to_docx;
use lanjut_core::export_text::to_text;
use lanjut_core::import::{Failure, Imported, Options, import_pdf};
use lanjut_core::interchange::{ReadError, from_json, to_json};
use lanjut_core::model::Resume;
use lanjut_core::pdf::to_pdf;
use lanjut_core::store::write_atomic;
use lanjut_core::yaml::{from_yaml, to_yaml};

use crate::copy;
use crate::word::Word;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    Pdf,
    Docx,
    Text,
    Json,
    Yaml,
}

impl Format {
    pub const ALL: [Self; 5] = [Self::Pdf, Self::Docx, Self::Text, Self::Json, Self::Yaml];

    pub const fn label(self) -> Word {
        match self {
            Self::Pdf => copy::export::PDF,
            Self::Docx => copy::export::DOCX,
            Self::Yaml => copy::export::YAML,
            Self::Text => copy::export::TEXT,
            Self::Json => copy::export::JSON,
        }
    }

    pub const fn hint(self) -> Word {
        match self {
            Self::Pdf => copy::export::PDF_HINT,
            Self::Docx => copy::export::DOCX_HINT,
            Self::Yaml => copy::export::YAML_HINT,
            Self::Text => copy::export::TEXT_HINT,
            Self::Json => copy::export::JSON_HINT,
        }
    }

    pub const fn extension(self) -> &'static str {
        match self {
            Self::Pdf => "pdf",
            Self::Docx => "docx",
            Self::Yaml => "yaml",
            Self::Text => "txt",
            Self::Json => "json",
        }
    }

    pub fn bytes(self, resume: &Resume) -> Result<Vec<u8>, String> {
        match self {
            Self::Pdf => to_pdf(resume),
            Self::Docx => to_docx(resume),
            Self::Yaml => Ok(to_yaml(resume).into_bytes()),
            Self::Text => Ok(to_text(resume).into_bytes()),
            Self::Json => Ok(to_json(resume).into_bytes()),
        }
    }
}

/// A title as a file name that Windows accepts.
pub fn file_name(title: &str, format: Format) -> String {
    let ending = format!(".{}", format.extension());
    let title = title.trim();
    let start = title.len().saturating_sub(ending.len());
    let name = match title.get(start..) {
        Some(end) if end.eq_ignore_ascii_case(&ending) => &title[..start],
        _ => title,
    };
    clean_name(name, &ending)
}

/// A name with an ending, without what Windows refuses.
pub fn clean_name(name: &str, ending: &str) -> String {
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
    format!("{clean}{ending}")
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

pub const TITLE_MIN: usize = 3;
pub const TITLE_MAX: usize = 100;

type Done = Box<dyn FnOnce(Result<PathBuf, String>, &mut Window, &mut App)>;

/// Asks for a place and writes the file there, away from the window's thread.
/// A person who closes the question hears nothing.
pub fn save_as(
    suggestion: &str,
    bytes: impl FnOnce() -> Result<Vec<u8>, String> + Send + 'static,
    done: impl FnOnce(Result<PathBuf, String>, &mut Window, &mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) {
    let done: Done = Box::new(done);
    let answer = cx.prompt_for_new_path(&documents(), Some(suggestion));
    window
        .spawn(cx, async move |cx| {
            let written = match answer.await {
                Ok(Ok(Some(path))) => {
                    let work = async move {
                        let bytes = bytes()?;
                        write_atomic(&path, &bytes).map_err(|error| error.to_string())?;
                        Ok(path)
                    };
                    cx.background_executor().spawn(work).await
                }
                Ok(Err(error)) => Err(error.to_string()),
                _ => return,
            };
            cx.update(|window, cx| done(written, window, cx)).ok();
        })
        .detach();
}

/// A file that is still to be made.
pub struct Made {
    pub name: String,
    pub bytes: Box<dyn FnOnce() -> Result<Vec<u8>, String> + Send>,
}

pub fn export(resume: Resume, name: &str, format: Format, window: &mut Window, cx: &mut App) {
    let made = Made {
        name: file_name(name, format),
        bytes: Box::new(move || format.bytes(&resume)),
    };
    export_made(made, copy::export::FAILED, window, cx);
}

/// Asks for a place, writes the file there, and tells the person.
pub fn export_made(made: Made, trouble: Word, window: &mut Window, cx: &mut App) {
    save_as(
        &made.name,
        made.bytes,
        move |written, window, cx| match written {
            Ok(path) => exported(path, window, cx),
            Err(message) => failed(trouble, message, window, cx),
        },
        window,
        cx,
    );
}

/// A name that no file of a folder has, as a browser counts them.
fn free_path(folder: &Path, name: &str) -> PathBuf {
    let (stem, ending) = name.rsplit_once('.').unwrap_or((name, ""));
    let numbered = (1..).map(|count| folder.join(format!("{stem} ({count}).{ending}")));
    std::iter::once(folder.join(name))
        .chain(numbered)
        .find(|path| !path.exists())
        .unwrap_or_default()
}

/// Writes two files that belong together. It makes both first, so an error
/// leaves none of them alone. No file that is there is replaced.
pub fn write_pair(folder: &Path, pair: [Made; 2]) -> Result<[PathBuf; 2], String> {
    let [first, second] = pair;
    let (one, two) = ((first.bytes)()?, (second.bytes)()?);
    let write = |name: &str, bytes: &[u8]| {
        let path = free_path(folder, name);
        let written = write_atomic(&path, bytes);
        written.map(|()| path).map_err(|error| error.to_string())
    };
    Ok([write(&first.name, &one)?, write(&second.name, &two)?])
}

/// Asks for a folder and writes both files there.
pub fn export_pair(pair: [Made; 2], trouble: Word, window: &mut Window, cx: &mut App) {
    let answer = cx.prompt_for_paths(gpui::PathPromptOptions {
        files: false,
        directories: true,
        multiple: false,
        prompt: None,
    });
    window
        .spawn(cx, async move |cx| {
            let written = match answer.await {
                Ok(Ok(Some(paths))) => {
                    let Some(folder) = paths.into_iter().next() else {
                        return;
                    };
                    let work = async move { write_pair(&folder, pair) };
                    cx.background_executor().spawn(work).await
                }
                Ok(Err(error)) => Err(error.to_string()),
                _ => return,
            };
            cx.update(|window, cx| match written {
                Ok(paths) => paths
                    .into_iter()
                    .for_each(|path| exported(path, window, cx)),
                Err(message) => failed(trouble, message, window, cx),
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

pub fn failed(title: impl Into<SharedString>, message: String, window: &mut Window, cx: &mut App) {
    let note = Notification::error(message).title(title).autohide(false);
    window.push_notification(note, cx);
}

/// The largest file that an import takes, as in the web app.
const LARGEST: u64 = 10 * 1024 * 1024;

/// The name of a file, for the person to read.
pub fn name_of(path: &Path) -> String {
    path.file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}

/// Reads one résumé from a file, and saves nothing. A PDF can take many
/// seconds, so call it away from the window's thread.
pub fn read_resume(path: &Path) -> Result<Imported, String> {
    use copy::import as text;
    type Reader = fn(&str, &str) -> Result<Resume, ReadError>;

    let ending = path.extension().unwrap_or_default().to_string_lossy();
    let read = match ending.to_lowercase().as_str() {
        "pdf" => None,
        "json" => Some(from_json as Reader),
        "yaml" | "yml" => Some(from_yaml as Reader),
        _ => return Err(text::UNSUPPORTED.into()),
    };
    let size = std::fs::metadata(path).map_err(|error| error.to_string())?;
    if size.len() > LARGEST {
        return Err(text::TOO_LARGE.into());
    }
    let bytes = std::fs::read(path).map_err(|error| error.to_string())?;
    let title = name_of(path);
    let Some(read) = read else {
        let options = Options {
            title,
            language: copy::language().into(),
            template_id: "awal".into(),
        };
        return import_pdf(bytes, &options).map_err(|failure| {
            let problem = match failure {
                Failure::Empty => text::PDF_EMPTY,
                Failure::Encrypted => text::PDF_LOCKED,
                Failure::Error => text::PDF_BROKEN,
            };
            problem.into()
        });
    };
    let resume =
        read(&String::from_utf8_lossy(&bytes), &title).map_err(|_| text::INVALID.to_string())?;
    Ok(Imported {
        resume,
        leftovers: Vec::new(),
    })
}

/// The name of a file without the ending of a format that Lanjut reads.
pub fn title_of(path: &Path) -> String {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let cut = name.rsplit_once('.').filter(|(_, ending)| {
        let ending = ending.to_lowercase();
        matches!(ending.as_str(), "pdf" | "json" | "yml" | "yaml")
    });
    let title = cut.map_or(&*name, |(title, _)| title).trim();
    if title.is_empty() { &name } else { title }.to_owned()
}

/// What is wrong with a name for a résumé.
pub fn title_problem(title: &str) -> Option<String> {
    match title.trim().chars().count() {
        0..TITLE_MIN => Some(copy::rename::too_short(TITLE_MIN)),
        TITLE_MIN..=TITLE_MAX => None,
        _ => Some(copy::rename::too_long(TITLE_MAX)),
    }
}

/// A name that a résumé can take: 3 to 100 characters, cut at the end.
pub fn usable_title(title: &str) -> Option<String> {
    let title: String = title.trim().chars().take(TITLE_MAX).collect();
    (title.chars().count() >= TITLE_MIN).then_some(title)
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
    fn a_file_gives_a_new_resume_its_name() {
        assert_eq!(title_of(Path::new("C:/x/Ada 2026.JSON")), "Ada 2026");
        assert_eq!(title_of(Path::new("notes.v2")), "notes.v2");
        assert_eq!(title_of(Path::new(".json")), ".json");
        assert_eq!(usable_title(" ab "), None);
        assert_eq!(usable_title(&"x".repeat(140)).unwrap().len(), 100);
    }

    #[test]
    fn an_exported_file_reads_back() {
        let folder = std::env::temp_dir().join(format!("lanjut-{}", lanjut_core::model::new_id()));
        std::fs::create_dir_all(&folder).unwrap();
        let write = |name: &str, bytes: &[u8]| {
            let path = folder.join(name);
            std::fs::write(&path, bytes).unwrap();
            read_resume(&path)
        };
        for format in [Format::Json, Format::Yaml] {
            let bytes = format.bytes(&sample("en", "My résumé")).unwrap();
            let name = format!("file.{}", format.extension());
            assert_eq!(write(&name, &bytes).unwrap().resume.title, "My résumé");
        }
        let error = |name, bytes: &[u8]| write(name, bytes).unwrap_err();
        assert_eq!(error("a.json", b"{}"), copy::import::INVALID.text());
        assert_eq!(error("a.yml", b"a: ["), copy::import::INVALID.text());
        assert_eq!(error("a.txt", b"{}"), copy::import::UNSUPPORTED.text());
        assert_eq!(error("a.pdf", b"no pdf"), copy::import::PDF_BROKEN.text());
        let pdf = Format::Pdf.bytes(&sample("en", "x")).unwrap();
        let read = write("Ada.PDF", &pdf).unwrap().resume;
        let name = |resume: &Resume| resume.header.fields.plain("lastName").to_owned();
        assert_eq!(name(&read), name(&sample("en", "x")));
        let large = vec![b' '; 10 * 1024 * 1024 + 1];
        assert_eq!(error("b.json", &large), copy::import::TOO_LARGE.text());
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn two_files_of_one_download_replace_nothing() {
        let folder = std::env::temp_dir().join(format!("lanjut-{}", lanjut_core::model::new_id()));
        std::fs::create_dir_all(&folder).unwrap();
        let made = |bytes: Result<Vec<u8>, String>| Made {
            name: "Ada.txt".into(),
            bytes: Box::new(move || bytes),
        };
        let pair = || [made(Ok(b"letter".into())), made(Ok(b"resume".into()))];
        let written = write_pair(&folder, pair()).unwrap();
        assert_eq!(
            written.map(|path| name_of(&path)),
            ["Ada.txt", "Ada (1).txt"]
        );
        let again = write_pair(&folder, pair()).unwrap();
        assert_eq!(name_of(&again[1]), "Ada (3).txt");
        assert_eq!(std::fs::read(folder.join("Ada.txt")).unwrap(), b"letter");
        let broken = [made(Ok(b"letter".into())), made(Err("no".into()))];
        assert_eq!(write_pair(&folder, broken).unwrap_err(), "no");
        assert_eq!(std::fs::read_dir(&folder).unwrap().count(), 4);
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_name_has_3_to_100_characters() {
        assert_eq!(title_problem(" ab ").unwrap(), "Use at least 3 characters.");
        assert!(title_problem("abc").is_none() && title_problem(&"é".repeat(100)).is_none());
        let long = title_problem(&"x".repeat(101)).unwrap();
        assert_eq!(long, "Keep it to 100 characters or fewer.");
    }
}
