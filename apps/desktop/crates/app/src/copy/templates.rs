//! The words of the template page, from `platform.templates` of the web copy.

use lanjut_core::fonts::CATALOG;
use lanjut_core::presets::{Field, Preset};
use lanjut_core::words::{self, fill, message};

use crate::bar::Says;
use crate::word::Word::{self, Key};

pub const FIELD: Word = Key("platform.templates.fieldLabel");
pub const LIST: Word = Key("platform.templates.listLabel");
pub const BACK: Word = Key("platform.templates.back");
pub const ALL: Word = Key("platform.templates.allTemplates");
pub const WITH: Word = Key("platform.templates.previewWith");
pub const IN_USE: Word = Key("platform.templates.inUse");
pub const SAMPLE: Word = Key("forms.create.sourceSample");

pub fn use_it(name: &str) -> Says {
    Says::fill("platform.templates.use", &[("name", &name)])
}

pub fn apply_to(title: &str) -> Says {
    Says::fill("platform.templates.applyTo", &[("title", &title)])
}

pub fn open(title: &str) -> Says {
    Says::fill("platform.grid.open", &[("title", &title)])
}

pub fn preview_of(name: &str) -> String {
    fill("platform.templates.previewLabel", &[("name", &name)])
}

/// The name of a field, and who its pages show.
pub const fn field(field: Field) -> (Word, Word) {
    let (title, body) = match field {
        Field::Software => (
            "platform.templates.fields.software.title",
            "platform.templates.fields.software.body",
        ),
        Field::Technology => (
            "platform.templates.fields.technology.title",
            "platform.templates.fields.technology.body",
        ),
        Field::Creative => (
            "platform.templates.fields.creative.title",
            "platform.templates.fields.creative.body",
        ),
        Field::Academic => (
            "platform.templates.fields.academic.title",
            "platform.templates.fields.academic.body",
        ),
        Field::Business => (
            "platform.templates.fields.business.title",
            "platform.templates.fields.business.body",
        ),
        Field::Healthcare => (
            "platform.templates.fields.healthcare.title",
            "platform.templates.fields.healthcare.body",
        ),
        Field::Education => (
            "platform.templates.fields.education.title",
            "platform.templates.fields.education.body",
        ),
        Field::Marketing => (
            "platform.templates.fields.marketing.title",
            "platform.templates.fields.marketing.body",
        ),
    };
    (Key(title), Key(body))
}

pub fn description(id: &str) -> &'static str {
    words::message(&format!("platform.templates.descriptions.{id}")).unwrap_or_default()
}

/// The name of a preset: its layout, its color, and its font.
pub fn preset_name(preset: &Preset) -> String {
    let color = preset.swatch.map(|id| {
        let shown = message(&format!("editor.styling.swatches.{}", id.to_lowercase()));
        shown.unwrap_or(id)
    });
    let font = preset.font.and_then(|id| {
        let found = CATALOG.iter().find(|font| font.0 == id);
        found.map(|font| font.2)
    });
    let parts = [Some(preset.layout.name()), color, font];
    parts.into_iter().flatten().collect::<Vec<_>>().join(" · ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_template_and_field_has_its_words() {
        for template in lanjut_core::templates::Template::ALL {
            assert!(!description(template.id()).is_empty(), "{}", template.id());
        }
        for shown in Field::ALL {
            let (title, body) = field(shown);
            assert!(!title.starts_with("platform.") && !body.starts_with("platform."));
        }
    }
}
