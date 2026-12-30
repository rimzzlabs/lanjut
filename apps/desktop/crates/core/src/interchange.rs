//! The JSON interchange file (`lanjut-resume`, version 1) that both apps read
//! and write. It mirrors `packages/resume/src/interchange/codec.ts`.

use serde_json::{Map, Number, Value, json};

use crate::colors;
use crate::interchange_check::{Issue, check};
use crate::labels::{self, Labels};
use crate::links::{
    EMAIL_LABEL, LEGACY_KEYS, move_legacy_links, new_link, printed_links, usable_labels,
};
use crate::markdown::{from_markdown, to_markdown};
use crate::model::{Entry, Header, Resume, Section};
use crate::registry::{CANONICAL_ORDER, FieldKind, FieldSchema, HEADER_FIELDS, SectionKind};
use crate::text::js_trim;
use crate::view::heading_text;

pub const FORMAT: &str = "lanjut-resume";

#[derive(Debug, PartialEq)]
pub enum ReadError {
    /// The text is not JSON.
    Syntax(String),
    /// The JSON is not a valid interchange document.
    Schema(Vec<Issue>),
}

// --- Résumé to interchange --------------------------------------------------

fn field_text(entry: Option<&Entry>, field: &FieldSchema) -> String {
    let Some(entry) = entry else {
        return String::new();
    };
    match field.kind {
        FieldKind::Plain => entry.fields.plain(field.key).into(),
        FieldKind::Rich => to_markdown(entry.fields.rich(field.key)),
    }
}

fn entry_values(entry: &Entry, fields: &[FieldSchema]) -> Value {
    fields
        .iter()
        .map(|field| (field.key.to_owned(), field_text(Some(entry), field).into()))
        .collect::<Map<_, _>>()
        .into()
}

fn section_value(section: &Section, words: &Labels) -> Option<Value> {
    let kind = section.kind()?;
    let mut out = Map::new();
    out.insert("type".into(), kind.id().into());
    if kind == SectionKind::Custom {
        let variant = section.variant.as_deref().unwrap_or("rich");
        out.insert("variant".into(), variant.into());
    }
    out.insert("title".into(), heading_text(section, kind, words).into());
    out.insert("hidden".into(), section.is_hidden().into());
    if section.is_body() {
        let body = section
            .entries
            .first()
            .map(|entry| to_markdown(entry.fields.rich("body")));
        out.insert("body".into(), body.unwrap_or_default().into());
        return Some(out.into());
    }
    let entries: Vec<_> = section
        .entries
        .iter()
        .map(|entry| entry_values(entry, section.entry_fields()))
        .collect();
    out.insert("entries".into(), entries.into());
    if kind.is_grid() {
        let columns = section.columns.clone().unwrap_or_else(|| 2.into());
        out.insert("columns".into(), Value::Number(columns));
        out.insert("showProficiency".into(), section.shows_proficiency().into());
    }
    Some(out.into())
}

pub(crate) fn header_value(header: &Header, labels: &Map<String, Value>) -> Value {
    let mut out: Map<String, Value> = HEADER_FIELDS
        .iter()
        .map(|field| (field.key.to_owned(), header.fields.plain(field.key).into()))
        .collect();
    let links: Vec<_> = printed_links(header)
        .into_iter()
        .map(|link| {
            let mut value = json!({ "platform": link.platform, "url": link.url });
            if let Some(label) = labels.get(&link.id) {
                value["label"] = label.clone();
            }
            value
        })
        .collect();
    if !links.is_empty() {
        out.insert("links".into(), links.into());
    }
    out.into()
}

/// The interchange document of a résumé, with its keys in the web app's order.
pub fn to_interchange(resume: &Resume) -> Value {
    let mut out = Map::new();
    let mut put = |key: &str, value: Option<Value>| {
        if let Some(value) = value {
            out.insert(key.into(), value);
        }
    };
    let number = |value: &Option<Number>| value.clone().map(Value::Number);
    let text = |value: &Option<String>| value.clone().map(Value::String);
    let object = |value: Map<String, Value>| (!value.is_empty()).then(|| Value::Object(value));

    let labels = usable_labels(resume.contact_labels.as_ref(), &resume.header);
    let mut email = labels.clone();
    email.retain(|key, _| key == EMAIL_LABEL);

    put("format", Some(FORMAT.into()));
    put("version", Some(1.into()));
    put("title", Some(resume.title.clone().into()));
    put("template", Some(resume.template_id.clone().into()));
    put("language", Some(resume.language.clone().into()));
    put("showIcons", Some(resume.show_icons.unwrap_or(true).into()));
    let zero = || Some(Value::from(0));
    put(
        "sectionSpacing",
        number(&resume.section_spacing).or_else(zero),
    );
    put("font", text(&resume.font));
    put(
        "letterSpacing",
        number(&resume.letter_spacing).or_else(zero),
    );
    put("lineHeight", number(&resume.line_height));
    put("nameScale", number(&resume.name_scale));
    put("titleScale", number(&resume.title_scale));
    put("bodyScale", number(&resume.body_scale));
    put("colors", object(colors::allowed(resume.colors.as_ref())));
    put("contactLabels", object(email));
    put("header", Some(header_value(&resume.header, &labels)));
    put("photo", text(&resume.header.photo));
    put("photoSize", number(&resume.photo_size));
    put("photoRadius", number(&resume.photo_radius));
    put("photoAlign", text(&resume.photo_align));
    let words = labels::labels(&resume.language);
    let sections = resume.sections.iter();
    let sections: Vec<_> = sections
        .filter_map(|section| section_value(section, words))
        .collect();
    put("sections", Some(sections.into()));
    out.into()
}

pub fn to_json(resume: &Resume) -> String {
    format!("{:#}\n", to_interchange(resume))
}

// --- Interchange to résumé --------------------------------------------------

/// A data field as text. A bare number, such as a year, reads as its text.
fn scalar(value: Option<&Value>) -> Option<String> {
    match value? {
        Value::String(text) => Some(text.clone()),
        Value::Number(number) => Some(number_text(number)),
        _ => None,
    }
}

/// A number as JavaScript's `String` writes it.
fn number_text(number: &Number) -> String {
    match number.as_f64() {
        Some(value) if number.is_f64() => value.to_string(),
        _ => number.to_string(),
    }
}

fn fill_entry(values: &Value, fields: &'static [FieldSchema]) -> Entry {
    let mut entry = Entry::empty(fields);
    for field in fields {
        let Some(text) = scalar(values.get(field.key)) else {
            continue;
        };
        match field.kind {
            FieldKind::Plain => entry.fields.set_plain(field.key, js_trim(&text)),
            FieldKind::Rich => entry.fields.set_rich(field.key, from_markdown(&text)),
        }
    }
    entry
}

fn read_section(item: &Value) -> Option<Section> {
    let kind = SectionKind::parse(item.get("type")?.as_str()?)?;
    let list = item.get("variant").and_then(Value::as_str) == Some("list");
    let mut section = if kind == SectionKind::Custom {
        Section::custom(list, kind.default_title())
    } else {
        Section::empty(kind)
    };
    // The heading of a core section is fixed, so a title of the text is not kept.
    if kind == SectionKind::Custom
        && let Some(title) = item.get("title").and_then(Value::as_str)
        && !title.is_empty()
    {
        section.title = title.into();
    }
    if let Some(hidden) = item.get("hidden").and_then(Value::as_bool) {
        section.hidden = Some(hidden);
    }
    if section.is_body() {
        if let Some(body) = scalar(item.get("body")) {
            let mut entry = Entry::empty(section.entry_fields());
            entry.fields.set_rich("body", from_markdown(&body));
            section.entries = vec![entry];
        }
        return Some(section);
    }
    let fields = section.entry_fields();
    let entries = item.get("entries").and_then(Value::as_array);
    section.entries = entries
        .into_iter()
        .flatten()
        .map(|values| fill_entry(values, fields))
        .collect();
    if let Some(Value::Number(columns)) = item.get("columns") {
        section.columns = Some(columns.clone());
    }
    if let Some(shows) = item.get("showProficiency").and_then(Value::as_bool) {
        section.show_proficiency = Some(shows);
    }
    Some(section)
}

/// The Summary first, then the sections of the file, then each core section
/// that the file leaves out.
fn complete_sections(mut provided: Vec<Section>) -> Vec<Section> {
    let is_summary = |section: &Section| section.kind() == Some(SectionKind::Summary);
    let summary = provided.iter().position(is_summary).map_or_else(
        || Section::empty(SectionKind::Summary),
        |at| provided.remove(at),
    );
    provided.insert(0, summary);
    for kind in CANONICAL_ORDER {
        let missing = !provided.iter().any(|section| section.kind() == Some(kind));
        if kind != SectionKind::Custom && missing {
            provided.push(Section::empty(kind));
        }
    }
    provided
}

/// A header, and the contact labels that go with it, from the file.
pub(crate) fn read_header(
    values: Option<&Value>,
    photo: Option<&str>,
    labels: Option<&Value>,
) -> (Header, Map<String, Value>) {
    let mut header = Header::empty();
    let text = |key: &str| scalar(values.and_then(|values| values.get(key)));
    let keys = HEADER_FIELDS.iter().map(|field| field.key);
    for key in keys.chain(LEGACY_KEYS) {
        if let Some(text) = text(key) {
            header.fields.set_plain(key, js_trim(&text));
        }
    }
    let mut found = Map::new();
    let mut keep = |id: &str, label: Option<&Value>| {
        if let Some(label) = label {
            found.insert(id.into(), label.clone());
        }
    };
    let mut links = Vec::new();
    let listed = values
        .and_then(|values| values.get("links"))
        .and_then(Value::as_array);
    for item in listed.into_iter().flatten() {
        let url = scalar(item.get("url")).unwrap_or_default();
        let url = js_trim(&url);
        if url.is_empty() {
            continue;
        }
        let platform = item.get("platform").and_then(Value::as_str);
        let link = new_link(platform.unwrap_or("other"), url);
        keep(link["id"].as_str().unwrap_or(""), item.get("label"));
        links.push(link);
    }
    header.links = Some(links);
    let label_of = |key: &str| labels.and_then(|labels| labels.get(key));
    keep(EMAIL_LABEL, label_of(EMAIL_LABEL));
    for (key, id) in move_legacy_links(&mut header) {
        keep(&id, label_of(key));
    }
    header.photo = photo.filter(|photo| !photo.is_empty()).map(Into::into);
    let usable = usable_labels(Some(&found.into()), &header);
    (header, usable)
}

/// A new résumé from an interchange document. A document that breaks a rule is
/// refused whole, never read in part.
pub fn from_interchange(data: &Value, fallback_title: &str) -> Result<Resume, Vec<Issue>> {
    let issues = check(data);
    if !issues.is_empty() {
        return Err(issues);
    }
    let text = |key: &str| data.get(key).and_then(Value::as_str);
    let number = |key: &str| match data.get(key) {
        Some(Value::Number(number)) => Some(number.clone()),
        _ => None,
    };
    let title = js_trim(text("title").unwrap_or(""));
    let mut resume = Resume::blank(if title.is_empty() {
        fallback_title
    } else {
        title
    });
    if let Some(template) = text("template") {
        resume.template_id = template.into();
    }
    if let Some(language) = text("language") {
        resume.language = language.into();
    }
    if let Some(shows) = data.get("showIcons").and_then(Value::as_bool) {
        resume.show_icons = Some(shows);
    }
    resume.section_spacing = number("sectionSpacing").or(resume.section_spacing);
    resume.letter_spacing = number("letterSpacing").or(resume.letter_spacing);
    resume.font = text("font").map(Into::into);
    resume.line_height = number("lineHeight");
    resume.name_scale = number("nameScale");
    resume.title_scale = number("titleScale");
    resume.body_scale = number("bodyScale");
    resume.photo_size = number("photoSize");
    resume.photo_radius = number("photoRadius");
    resume.photo_align = text("photoAlign").map(Into::into);
    resume.colors = data.get("colors").and_then(Value::as_object).map(|colors| {
        colors
            .iter()
            .map(|(part, hex)| {
                let hex = hex.as_str().unwrap_or("").to_ascii_lowercase();
                (part.clone(), hex.into())
            })
            .collect::<Map<_, _>>()
            .into()
    });
    let (header, labels) =
        read_header(data.get("header"), text("photo"), data.get("contactLabels"));
    resume.header = header;
    resume.contact_labels = (!labels.is_empty()).then(|| labels.into());
    let sections = data.get("sections").and_then(Value::as_array);
    resume.sections = complete_sections(
        sections
            .into_iter()
            .flatten()
            .filter_map(read_section)
            .collect(),
    );
    Ok(resume)
}

pub fn from_json(text: &str, fallback_title: &str) -> Result<Resume, ReadError> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let data: Value =
        serde_json::from_str(text).map_err(|error| ReadError::Syntax(error.to_string()))?;
    from_interchange(&data, fallback_title).map_err(ReadError::Schema)
}
