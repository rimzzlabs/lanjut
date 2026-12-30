//! The stored résumé document, at the schema version of the web app
//! (`packages/resume/src/types.ts`).
//!
//! Each level keeps the fields it does not know in `extra`, and the values of
//! an entry stay as JSON, so a read and a write never drop what a newer or
//! another writer put there.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Number, Value, json};

use crate::registry::{
    CANONICAL_ORDER, CUSTOM_LIST_FIELDS, FieldKind, FieldSchema, HEADER_FIELDS, SectionKind,
};

pub const SCHEMA_VERSION: u64 = 28;

pub type Extra = Map<String, Value>;

/// The typed fields of a header or an entry, by key.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Fields(pub Map<String, Value>);

impl Fields {
    pub fn empty(schema: &[FieldSchema]) -> Self {
        let mut fields = Self::default();
        for field in schema {
            match field.kind {
                FieldKind::Plain => fields.set_plain(field.key, ""),
                FieldKind::Rich => fields.set_rich(field.key, empty_rich()),
            }
        }
        fields
    }

    fn value_of(&self, key: &str, kind: &str) -> Option<&Value> {
        let field = self.0.get(key)?;
        (field.get("kind")?.as_str()? == kind).then(|| field.get("value"))?
    }

    /// The raw text of a plain field, or an empty string.
    pub fn plain(&self, key: &str) -> &str {
        self.value_of(key, "plain")
            .and_then(Value::as_str)
            .unwrap_or("")
    }

    pub fn rich(&self, key: &str) -> Option<&Value> {
        self.value_of(key, "richtext")
    }

    fn set(&mut self, key: &str, kind: &str, value: Value) {
        if let Some(field) = self.0.get_mut(key).and_then(Value::as_object_mut) {
            field.insert("kind".into(), kind.into());
            field.insert("value".into(), value);
            return;
        }
        self.0
            .insert(key.into(), json!({ "kind": kind, "value": value }));
    }

    pub fn set_plain(&mut self, key: &str, value: &str) {
        self.set(key, "plain", value.into());
    }

    pub fn set_rich(&mut self, key: &str, value: Value) {
        self.set(key, "richtext", value);
    }
}

/// An empty restricted rich text document: one empty paragraph.
pub fn empty_rich() -> Value {
    json!({ "type": "doc", "content": [{ "type": "paragraph" }] })
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Entry {
    pub id: String,
    pub fields: Fields,
    #[serde(flatten)]
    pub extra: Extra,
}

impl Entry {
    pub fn empty(schema: &[FieldSchema]) -> Self {
        Self {
            id: new_id(),
            fields: Fields::empty(schema),
            extra: Extra::new(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Section {
    pub id: String,
    /// Kept as text, so a type this version does not know survives a save.
    #[serde(rename = "type")]
    pub type_id: String,
    pub title: String,
    pub entries: Vec<Entry>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub columns: Option<Number>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub show_proficiency: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub variant: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hidden: Option<bool>,
    #[serde(flatten)]
    pub extra: Extra,
}

impl Section {
    pub fn empty(kind: SectionKind) -> Self {
        Self {
            id: new_id(),
            type_id: kind.id().into(),
            title: kind.default_title().into(),
            entries: Vec::new(),
            columns: kind.is_grid().then(|| 2.into()),
            show_proficiency: kind.is_grid().then_some(true),
            variant: None,
            hidden: Some(false),
            extra: Extra::new(),
        }
    }

    pub fn custom(list: bool, title: &str) -> Self {
        let mut section = Self::empty(SectionKind::Custom);
        section.title = title.into();
        section.variant = Some(if list { "list" } else { "rich" }.into());
        section.entries = vec![Entry::empty(section.entry_fields())];
        section
    }

    pub fn kind(&self) -> Option<SectionKind> {
        SectionKind::parse(&self.type_id)
    }

    pub fn is_hidden(&self) -> bool {
        self.hidden.unwrap_or(false)
    }

    pub fn is_list_variant(&self) -> bool {
        self.variant.as_deref() == Some("list")
    }

    /// Whether the section holds one rich text body in place of entries.
    pub fn is_body(&self) -> bool {
        match self.kind() {
            Some(SectionKind::Summary) => true,
            Some(SectionKind::Custom) => !self.is_list_variant(),
            _ => false,
        }
    }

    pub fn entry_fields(&self) -> &'static [FieldSchema] {
        match self.kind() {
            Some(SectionKind::Custom) if self.is_list_variant() => CUSTOM_LIST_FIELDS,
            Some(kind) => kind.fields(),
            None => &[],
        }
    }

    pub fn column_count(&self) -> usize {
        match self.columns.as_ref().and_then(Number::as_f64) {
            Some(1.0) => 1,
            _ => 2,
        }
    }

    pub fn shows_proficiency(&self) -> bool {
        self.show_proficiency.unwrap_or(true)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Header {
    pub fields: Fields,
    /// Links as JSON, because the web app keeps and skips a link of a shape
    /// that it does not know.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub links: Option<Vec<Value>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub photo: Option<String>,
    #[serde(flatten)]
    pub extra: Extra,
}

impl Header {
    pub fn empty() -> Self {
        Self {
            fields: Fields::empty(HEADER_FIELDS),
            ..Self::default()
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Resume {
    pub id: String,
    pub schema_version: u64,
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profile_id: Option<String>,
    pub template_id: String,
    pub language: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub show_icons: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub photo_size: Option<Number>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub photo_radius: Option<Number>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub photo_align: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub section_spacing: Option<Number>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub font: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub letter_spacing: Option<Number>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub line_height: Option<Number>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name_scale: Option<Number>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title_scale: Option<Number>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub body_scale: Option<Number>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub colors: Option<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub contact_labels: Option<Value>,
    pub header: Header,
    pub sections: Vec<Section>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub revision: Option<u64>,
    pub created_at: String,
    pub updated_at: String,
    #[serde(flatten)]
    pub extra: Extra,
}

impl Resume {
    /// A document with every core section and no entries.
    pub fn blank(title: &str) -> Self {
        let now = now_iso();
        Self {
            id: new_id(),
            schema_version: SCHEMA_VERSION,
            title: title.into(),
            profile_id: None,
            template_id: "awal".into(),
            language: "en".into(),
            show_icons: Some(true),
            photo_size: None,
            photo_radius: None,
            photo_align: None,
            section_spacing: Some(0.into()),
            font: None,
            letter_spacing: Some(0.into()),
            line_height: None,
            name_scale: None,
            title_scale: None,
            body_scale: None,
            colors: None,
            contact_labels: None,
            header: Header::empty(),
            sections: CANONICAL_ORDER
                .into_iter()
                .filter(|kind| *kind != SectionKind::Custom)
                .map(Section::empty)
                .collect(),
            revision: None,
            created_at: now.clone(),
            updated_at: now,
            extra: Extra::new(),
        }
    }

    /// The same content under new ids and dates, so it shares no identity
    /// with its source.
    pub fn duplicate(&self, title: &str) -> Self {
        let now = now_iso();
        let mut copy = self.clone();
        copy.id = new_id();
        copy.title = title.into();
        copy.revision = None;
        copy.created_at.clone_from(&now);
        copy.updated_at = now;
        for section in &mut copy.sections {
            section.id = new_id();
            for entry in &mut section.entries {
                entry.id = new_id();
            }
        }
        copy
    }

    pub fn section_of(&self, kind: SectionKind) -> Option<&Section> {
        self.sections
            .iter()
            .find(|section| section.type_id == kind.id())
    }

    pub fn section_mut(&mut self, id: &str) -> Option<&mut Section> {
        self.sections.iter_mut().find(|section| section.id == id)
    }
}

/// The sample résumé in a document language, under new ids.
pub fn sample(language: &str, title: &str) -> Resume {
    let text = match language {
        "id" => include_str!("../assets/samples/id.json"),
        "fr" => include_str!("../assets/samples/fr.json"),
        "es" => include_str!("../assets/samples/es.json"),
        "de" => include_str!("../assets/samples/de.json"),
        "pt" => include_str!("../assets/samples/pt.json"),
        "zh" => include_str!("../assets/samples/zh.json"),
        _ => include_str!("../assets/samples/en.json"),
    };
    // The samples are part of the build, and a test reads each one.
    let resume: Resume = serde_json::from_str(text).expect("a bundled sample is valid");
    resume.duplicate(title)
}

pub fn new_id() -> String {
    nanoid::nanoid!()
}

/// The current time as `Date.prototype.toISOString` writes it.
pub fn now_iso() -> String {
    jiff::Timestamp::now()
        .strftime("%Y-%m-%dT%H:%M:%S.%3fZ")
        .to_string()
}
