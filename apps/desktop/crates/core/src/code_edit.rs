//! The code mode: a résumé as text, and an edit of that text back into the
//! résumé. It mirrors `packages/resume/src/interchange/code-edit.ts`.

use serde_json::{Map, Value};

use crate::interchange::{ReadError, from_interchange, to_interchange, to_json};
use crate::labels::labels;
use crate::links::printed_links;
use crate::model::{Entry, Resume, Section};
use crate::registry::SectionKind;
use crate::text::js_trim;
use crate::yaml::{read_value, to_yaml};
use crate::{resume_md, resume_md_read};

/// Markdown holds the header and the sections. YAML and JSON hold the settings
/// too.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CodeFormat {
    Markdown,
    Yaml,
    Json,
}

fn without_photo(resume: &Resume) -> Resume {
    let mut copy = resume.clone();
    copy.header.photo = None;
    copy
}

/// The text of a résumé. The photo stays out: it is too long to edit.
pub fn code_text(resume: &Resume, format: CodeFormat) -> String {
    let resume = without_photo(resume);
    match format {
        CodeFormat::Markdown => resume_md::write(&to_interchange(&resume)),
        CodeFormat::Yaml => to_yaml(&resume),
        CodeFormat::Json => to_json(&resume),
    }
}

#[derive(Debug)]
pub struct CodeEdit {
    /// The résumé after the edit, or nothing when the text changes nothing.
    pub resume: Option<Resume>,
    /// The blocks of Markdown with no field in their section. They are left
    /// out, and the line under the code says how many there are.
    pub ignored: usize,
    /// The first core section whose title in the text is not what prints.
    pub fixed: Option<FixedHeading>,
}

/// A title that the text gives to a core section, and the heading that prints.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FixedHeading {
    pub title: String,
    pub heading: &'static str,
}

fn fixed_heading(document: &Value, language: &str) -> Option<FixedHeading> {
    let sections = document["sections"].as_array().into_iter().flatten();
    let mut core = sections.filter_map(|section| {
        let kind = SectionKind::parse(section["type"].as_str()?)?;
        let title = js_trim(section["title"].as_str()?);
        let is_core = kind != SectionKind::Custom && !title.is_empty();
        is_core.then(|| (title, labels(language).heading(kind)))
    });
    let same = |a: &str, b: &str| resume_md::normalize_label(a) == resume_md::normalize_label(b);
    let (title, heading) = core.find(|(title, heading)| !same(title, heading))?;
    Some(FixedHeading {
        title: title.into(),
        heading,
    })
}

fn keep_entry_ids(entries: &mut [Entry], previous: &[Entry]) {
    for (entry, old) in entries.iter_mut().zip(previous) {
        entry.id.clone_from(&old.id);
    }
}

/// A section takes the id of the one it replaces: a core section by type, a
/// custom one by its place among the custom ones, and an entry by its index.
fn keep_section_ids(sections: &mut [Section], previous: &[Section]) {
    let is_custom = |section: &Section| section.kind() == Some(SectionKind::Custom);
    let mut customs = previous.iter().filter(|section| is_custom(section));
    for section in sections {
        let old = if is_custom(section) {
            customs.next()
        } else {
            previous.iter().find(|old| old.type_id == section.type_id)
        };
        if let Some(old) = old {
            section.id.clone_from(&old.id);
            keep_entry_ids(&mut section.entries, &old.entries);
        }
    }
}

/// Markdown does not hold the label of a link, so a link keeps the label of
/// the link at its place with the same platform.
fn keep_link_labels(next: &mut Resume, base: &Value) {
    let old = base["header"]["links"].as_array();
    let mut kept = Map::new();
    for (link, old) in next
        .header
        .links
        .iter()
        .flatten()
        .zip(old.into_iter().flatten())
    {
        if link["platform"] == old["platform"]
            && let (Some(id), Some(label)) = (link["id"].as_str(), old.get("label"))
        {
            kept.insert(id.into(), label.clone());
        }
    }
    if kept.is_empty() {
        return;
    }
    match next.contact_labels.as_mut().and_then(Value::as_object_mut) {
        Some(labels) => labels.extend(kept),
        None => next.contact_labels = Some(kept.into()),
    }
}

/// A link takes the id of the link at its place when the platform or the
/// address is the same, so its label, which has that id as its key, stays.
fn keep_link_ids(next: &mut Resume, previous: &Resume) {
    let old = printed_links(&previous.header);
    let mut renames = Vec::new();
    for (link, old) in next.header.links.iter_mut().flatten().zip(old) {
        if link["platform"] == old.platform || link["url"] == old.url.as_str() {
            let before = link["id"].as_str().unwrap_or("").to_owned();
            link["id"] = old.id.as_str().into();
            renames.push((before, old.id));
        }
    }
    let Some(labels) = next.contact_labels.take() else {
        return;
    };
    let labels: Map<_, _> = labels
        .as_object()
        .into_iter()
        .flatten()
        .map(|(key, label)| {
            let new = renames.iter().find(|(before, _)| before == key);
            let key = new.map_or(key, |(_, id)| id);
            (key.clone(), label.clone())
        })
        .collect();
    next.contact_labels = Some(labels.into());
}

/// Puts the content of a read document into the résumé. A setting that the
/// document leaves out goes back to its default, as in an import. The title,
/// the template, the language, and the photo stay.
fn merge(resume: &Resume, mut next: Resume, document: &Value) -> Resume {
    keep_link_ids(&mut next, resume);
    keep_section_ids(&mut next.sections, &resume.sections);
    if document.get("template").is_none() {
        next.template_id.clone_from(&resume.template_id);
    }
    if document.get("language").is_none() {
        next.language.clone_from(&resume.language);
    }
    if next.header.photo.is_none() {
        next.header.photo.clone_from(&resume.header.photo);
    }
    next.id.clone_from(&resume.id);
    next.schema_version = resume.schema_version;
    next.profile_id.clone_from(&resume.profile_id);
    next.revision = resume.revision;
    next.created_at.clone_from(&resume.created_at);
    next.updated_at.clone_from(&resume.updated_at);
    next.extra.clone_from(&resume.extra);
    next
}

fn same_content(a: &Resume, b: &Resume) -> bool {
    // YAML writes a number as the web app compares it: 1.0 is 1.
    a.header.photo == b.header.photo && to_yaml(&without_photo(a)) == to_yaml(&without_photo(b))
}

/// Reads an edited text into the résumé. A text with an error gives the error,
/// and never a part of a résumé.
pub fn apply_code(resume: &Resume, text: &str, format: CodeFormat) -> Result<CodeEdit, ReadError> {
    let mut ignored = 0;
    let mut base = Value::Null;
    let document = match format {
        CodeFormat::Json => {
            let text = text.strip_prefix('\u{feff}').unwrap_or(text);
            serde_json::from_str(text).map_err(|error| ReadError::Syntax(error.to_string()))?
        }
        CodeFormat::Yaml => read_value(text).map_err(ReadError::Syntax)?,
        CodeFormat::Markdown => {
            base = to_interchange(&without_photo(resume));
            let read = resume_md_read::read(text, &base).map_err(ReadError::Syntax)?;
            ignored = read.ignored;
            read.document
        }
    };
    let mut next = from_interchange(&document, &resume.title).map_err(ReadError::Schema)?;
    if format == CodeFormat::Markdown {
        keep_link_labels(&mut next, &base);
    }
    let next = merge(resume, next, &document);
    let fixed = fixed_heading(&document, &next.language);
    let resume = (!same_content(&next, resume)).then_some(next);
    Ok(CodeEdit {
        resume,
        ignored,
        fixed,
    })
}
