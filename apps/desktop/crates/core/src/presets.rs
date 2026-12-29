//! The looks in the template gallery, grouped by field of work, from
//! `packages/resume/src/template-presets.ts`. A preset is presentation only: a
//! layout with an optional color and font.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use serde_json::{Map, Value};

use crate::colors::PARTS;
use crate::fonts::CATALOG;
use crate::model::Resume;
use crate::styling::SWATCHES;
use crate::templates::Template::{self, *};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Field {
    Software,
    Technology,
    Creative,
    Academic,
    Business,
    Healthcare,
    Education,
    Marketing,
}

impl Field {
    /// Top to bottom in the gallery.
    pub const ALL: [Self; 8] = [
        Self::Software,
        Self::Technology,
        Self::Creative,
        Self::Academic,
        Self::Business,
        Self::Healthcare,
        Self::Education,
        Self::Marketing,
    ];

    pub const fn id(self) -> &'static str {
        match self {
            Self::Software => "software",
            Self::Technology => "technology",
            Self::Creative => "creative",
            Self::Academic => "academic",
            Self::Business => "business",
            Self::Healthcare => "healthcare",
            Self::Education => "education",
            Self::Marketing => "marketing",
        }
    }
}

type Spec = (Template, Option<&'static str>, Option<&'static str>);

const PRESETS: [(Field, &[Spec]); 8] = [
    (
        Field::Software,
        &[
            (Kode, None, None),
            (Ketik, None, None),
            (Mesin, None, None),
            (Kode, Some("teal"), None),
            (Kode, Some("blue"), None),
            (Ketik, Some("green"), None),
            (Garis, Some("blue"), None),
            (Awal, Some("teal"), None),
            (Lugas, Some("slate"), None),
            (Segar, Some("blue"), None),
            (Ringkas, Some("teal"), None),
            (Elok, Some("green"), None),
            (Tegas, Some("slate"), None),
        ],
    ),
    (
        Field::Technology,
        &[
            (Lugas, None, None),
            (Garis, None, None),
            (Segar, None, None),
            (Lugas, Some("navy"), None),
            (Garis, Some("purple"), None),
            (Rapi, Some("blue"), None),
            (Segar, Some("teal"), None),
            (Ringkas, Some("navy"), None),
            (Tegas, Some("blue"), None),
            (Elok, Some("purple"), None),
            (Ketat, Some("navy"), None),
            (Tengah, Some("teal"), None),
            (Tebal, Some("blue"), None),
        ],
    ),
    (
        Field::Creative,
        &[
            (Luasa, None, None),
            (Tebal, None, None),
            (Elok, None, None),
            (Luasa, Some("rust"), None),
            (Tebal, Some("purple"), None),
            (Jurnal, Some("red"), None),
            (Elok, Some("rust"), None),
            (Anggun, Some("purple"), None),
            (Tengah, Some("red"), None),
            (Segar, Some("purple"), None),
            (Mesin, Some("rust"), None),
            (Garis, Some("red"), None),
            (Tegas, Some("purple"), None),
        ],
    ),
    (
        Field::Academic,
        &[
            (Kertas, None, None),
            (Jurnal, None, None),
            (Anggun, None, None),
            (Kertas, Some("navy"), None),
            (Klasik, Some("navy"), None),
            (Anggun, Some("green"), None),
            (Jurnal, Some("slate"), None),
            (Ketat, Some("rust"), None),
            (Polos, Some("navy"), None),
            (Tengah, Some("slate"), None),
            (Mesin, Some("slate"), None),
            (Klasik, Some("green"), Some("eb-garamond")),
        ],
    ),
    (
        Field::Business,
        &[
            (Rapi, None, None),
            (Ketat, None, None),
            (Klasik, None, None),
            (Ringkas, None, None),
            (Rapi, Some("navy"), None),
            (Polos, Some("slate"), None),
            (Ketat, Some("slate"), None),
            (Klasik, Some("blue"), None),
            (Tegas, Some("navy"), None),
            (Ringkas, Some("slate"), None),
            (Lugas, Some("blue"), None),
            (Garis, Some("green"), None),
        ],
    ),
    (
        Field::Healthcare,
        &[
            (Polos, None, None),
            (Polos, Some("teal"), None),
            (Rapi, Some("teal"), None),
            (Awal, Some("green"), None),
            (Garis, Some("teal"), None),
            (Lugas, Some("green"), None),
            (Tengah, Some("blue"), None),
            (Segar, Some("green"), None),
            (Klasik, Some("teal"), None),
            (Ringkas, Some("blue"), None),
            (Elok, Some("teal"), None),
            (Kertas, Some("green"), None),
        ],
    ),
    (
        Field::Education,
        &[
            (Tengah, None, None),
            (Awal, None, None),
            (Tengah, Some("green"), None),
            (Awal, Some("rust"), None),
            (Klasik, Some("purple"), None),
            (Anggun, Some("rust"), None),
            (Rapi, Some("green"), None),
            (Elok, Some("blue"), None),
            (Polos, Some("blue"), None),
            (Luasa, Some("green"), None),
            (Jurnal, Some("purple"), None),
            (Kertas, Some("rust"), None),
        ],
    ),
    (
        Field::Marketing,
        &[
            (Tegas, None, None),
            (Tebal, Some("red"), None),
            (Segar, Some("red"), None),
            (Lugas, Some("red"), None),
            (Elok, Some("red"), None),
            (Luasa, Some("purple"), None),
            (Garis, Some("rust"), None),
            (Jurnal, Some("rust"), None),
            (Tegas, Some("red"), None),
            (Tengah, Some("purple"), None),
            (Awal, Some("blue"), None),
            (Rapi, Some("purple"), None),
            (Ketik, Some("purple"), None),
        ],
    ),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Preset {
    pub layout: Template,
    pub field: Field,
    /// The id of a color swatch.
    pub swatch: Option<&'static str>,
    /// The id of a font of the catalog.
    pub font: Option<&'static str>,
}

/// The samples of every field, by field and language.
pub(crate) fn field_samples() -> &'static BTreeMap<String, BTreeMap<String, Resume>> {
    static SAMPLES: OnceLock<BTreeMap<String, BTreeMap<String, Resume>>> = OnceLock::new();
    SAMPLES.get_or_init(|| {
        // The samples are part of the build, and a test reads each one.
        serde_json::from_str(include_str!("../assets/samples/fields.txt"))
            .expect("the bundled samples are valid")
    })
}

/// The sample person of a field in a document language.
pub fn field_sample(field: Field, language: &str) -> &'static Resume {
    let samples = &field_samples()[field.id()];
    samples.get(language).unwrap_or_else(|| &samples["en"])
}

/// The presets of a field in the order of the gallery.
pub fn of_field(field: Field) -> impl Iterator<Item = Preset> {
    PRESETS
        .iter()
        .filter(move |(of, _)| *of == field)
        .flat_map(|(field, specs)| {
            specs.iter().map(|(layout, swatch, font)| Preset {
                layout: *layout,
                field: *field,
                swatch: *swatch,
                font: *font,
            })
        })
}

/// Every preset, field by field.
pub fn all() -> impl Iterator<Item = Preset> {
    Field::ALL.into_iter().flat_map(of_field)
}

impl Preset {
    /// The plain look of a layout.
    pub fn plain(layout: Template) -> Self {
        let field = all()
            .find(|preset| preset.layout == layout && preset.swatch.is_none())
            .map_or(Field::Software, |preset| preset.field);
        Self {
            layout,
            field,
            swatch: None,
            font: None,
        }
    }

    pub fn id(&self) -> String {
        let font = self.font.map(|font| match font {
            "eb-garamond" => "garamond",
            other => other,
        });
        [Some(self.layout.id()), self.swatch, font]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .join("-")
    }

    /// The layout, then the color and the font, such as "Kode · Teal".
    pub fn name(&self) -> String {
        let swatch = self.swatch.map(|id| {
            let find = |swatch: &&(&'static str, &str)| swatch.0.eq_ignore_ascii_case(id);
            SWATCHES.iter().find(find).map_or(id, |swatch| swatch.0)
        });
        let font = self.font.and_then(|id| {
            let found = CATALOG.iter().find(|font| font.0 == id);
            found.map(|font| font.2)
        });
        [Some(self.layout.name()), swatch, font]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .join(" · ")
    }

    /// The swatch on every part, or nothing for the layout's own colors.
    pub fn colors(&self) -> Option<Value> {
        let id = self.swatch?;
        let (_, hex) = SWATCHES
            .iter()
            .find(|swatch| swatch.0.eq_ignore_ascii_case(id))?;
        let parts = PARTS.map(|part| (part.to_owned(), Value::from(*hex)));
        Some(Value::Object(Map::from_iter(parts)))
    }

    /// Gives a résumé this look. Its content stays.
    pub fn apply(&self, resume: &mut Resume) {
        resume.template_id = self.layout.id().into();
        resume.font = self.font.map(Into::into);
        resume.colors = self.colors();
    }

    /// Whether a résumé already has this look.
    pub fn is_worn_by(&self, resume: &Resume) -> bool {
        let colors = self.colors();
        let part = |colors: Option<&Value>, part: &str| {
            colors
                .and_then(|colors| colors.get(part))
                .and_then(Value::as_str)
                .map(str::to_owned)
        };
        Template::of(resume) == self.layout
            && resume.font.as_deref() == self.font
            && PARTS
                .iter()
                .all(|name| part(resume.colors.as_ref(), name) == part(colors.as_ref(), name))
    }

    /// The sample person of the field in this look.
    pub fn sample(&self, language: &str) -> Resume {
        let mut resume = field_sample(self.field, language).clone();
        self.apply(&mut resume);
        resume
    }
}
