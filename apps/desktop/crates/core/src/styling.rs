//! The Styling tab's changes to a résumé, from
//! `apps/web/src/components/editor/editor-styling`.

use serde_json::{Number, Value};

use crate::colors;
use crate::links::LABEL_MAX;
use crate::model::Resume;
use crate::templates::Template;
use crate::text::{js_len, js_trim};

pub const SCALE: (f64, f64) = (0.8, 1.2);
pub const LINE_HEIGHT: (f64, f64) = (1.2, 2.0);
pub const LETTERS: (f64, f64) = (-0.5, 0.5);
pub const SECTIONS: (f64, f64) = (-24.0, 60.0);

pub const SWATCHES: [(&str, &str); 8] = [
    ("Navy", "#1e3a8a"),
    ("Blue", "#1d4ed8"),
    ("Teal", "#0f766e"),
    ("Green", "#15803d"),
    ("Red", "#b91c1c"),
    ("Purple", "#6d28d9"),
    ("Rust", "#9a3412"),
    ("Slate", "#334155"),
];

/// Room between sections, and the line height as a step from the template's.
const DENSITIES: [(i64, f64); 3] = [(-12, -0.1), (0, 0.0), (16, 0.15)];
const BALANCED: usize = 1;

/// A number that prints as the web app writes it: `1`, not `1.0`.
fn number(value: f64) -> Option<Number> {
    let value = (value * 100.0).round() / 100.0;
    if value.fract() == 0.0 {
        Some(Number::from(value as i64))
    } else {
        Number::from_f64(value)
    }
}

fn value(number: Option<&Number>, fallback: f64) -> f64 {
    number.and_then(Number::as_f64).unwrap_or(fallback)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Measure {
    Name,
    Title,
    Body,
    Sections,
    Lines,
    Letters,
}

impl Measure {
    /// The lowest value, the highest one, and the step.
    pub const fn range(self) -> (f64, f64, f64) {
        match self {
            Self::Name | Self::Title | Self::Body => (SCALE.0, SCALE.1, 0.05),
            Self::Sections => (SECTIONS.0, SECTIONS.1, 1.0),
            Self::Lines => (LINE_HEIGHT.0, LINE_HEIGHT.1, 0.05),
            Self::Letters => (LETTERS.0, LETTERS.1, 0.05),
        }
    }

    pub fn read(self, resume: &Resume) -> f64 {
        match self {
            Self::Name => value(resume.name_scale.as_ref(), 1.0),
            Self::Title => value(resume.title_scale.as_ref(), 1.0),
            Self::Body => value(resume.body_scale.as_ref(), 1.0),
            Self::Sections => value(resume.section_spacing.as_ref(), 0.0),
            Self::Lines => value(resume.line_height.as_ref(), base_line_height(resume)),
            Self::Letters => value(resume.letter_spacing.as_ref(), 0.0),
        }
    }

    pub fn write(self, resume: &mut Resume, next: f64) {
        let (low, high, _) = self.range();
        let next = number(next.clamp(low, high));
        match self {
            Self::Name => resume.name_scale = next,
            Self::Title => resume.title_scale = next,
            Self::Body => resume.body_scale = next,
            Self::Sections => resume.section_spacing = next,
            Self::Lines => resume.line_height = next,
            Self::Letters => resume.letter_spacing = next,
        }
    }
}

fn base_line_height(resume: &Resume) -> f64 {
    Template::of(resume).look().line_height
}

fn density_line_height(resume: &Resume, step: f64) -> f64 {
    let raw = (base_line_height(resume) + step).clamp(LINE_HEIGHT.0, LINE_HEIGHT.1);
    (raw * 100.0).round() / 100.0
}

/// Compact, balanced, or airy, as 0, 1, or 2.
pub fn set_density(resume: &mut Resume, density: usize) {
    let (sections, lines) = DENSITIES[density];
    resume.section_spacing = Some(sections.into());
    // Balanced hands the line height back to the template.
    resume.line_height = if density == BALANCED {
        None
    } else {
        number(density_line_height(resume, lines))
    };
}

pub fn density_of(resume: &Resume) -> Option<usize> {
    let lines = Measure::Lines.read(resume);
    let sections = Measure::Sections.read(resume);
    DENSITIES.iter().position(|(room, step)| {
        (sections - *room as f64).abs() < f64::EPSILON
            && (lines - density_line_height(resume, *step)).abs() < 0.001
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Group {
    Typography,
    Spacing,
    ContactLabels,
    Colors,
}

impl Group {
    pub fn is_default(self, resume: &Resume) -> bool {
        let rests = |measure: Measure, at: f64| (measure.read(resume) - at).abs() < f64::EPSILON;
        match self {
            Self::Typography => {
                resume.font.as_deref().is_none_or(str::is_empty)
                    && [Measure::Name, Measure::Title, Measure::Body]
                        .into_iter()
                        .all(|measure| rests(measure, 1.0))
            }
            Self::Spacing => {
                rests(Measure::Sections, 0.0)
                    && resume.line_height.is_none()
                    && rests(Measure::Letters, 0.0)
            }
            Self::ContactLabels => resume.contact_labels.is_none(),
            Self::Colors => resume.colors.is_none(),
        }
    }

    pub fn reset(self, resume: &mut Resume) {
        match self {
            Self::Typography => {
                resume.font = None;
                resume.name_scale = None;
                resume.title_scale = None;
                resume.body_scale = None;
            }
            Self::Spacing => {
                resume.line_height = None;
                resume.section_spacing = Some(0.into());
                resume.letter_spacing = Some(0.into());
            }
            Self::ContactLabels => resume.contact_labels = None,
            Self::Colors => resume.colors = None,
        }
    }
}

/// Sets or drops one key of an optional record, and drops an empty record.
fn set_key(record: &mut Option<Value>, key: &str, next: Option<&str>) {
    let mut map = match record.take() {
        Some(Value::Object(map)) => map,
        _ => serde_json::Map::new(),
    };
    match next {
        Some(next) => {
            map.insert(key.into(), next.into());
        }
        None => {
            map.shift_remove(key);
        }
    }
    *record = (!map.is_empty()).then_some(Value::Object(map));
}

pub fn color_of(resume: &Resume, part: &str) -> Option<String> {
    let colors = colors::allowed(resume.colors.as_ref());
    colors.get(part)?.as_str().map(ToOwned::to_owned)
}

pub fn set_color(resume: &mut Resume, part: &str, hex: Option<&str>) {
    set_key(&mut resume.colors, part, hex);
}

pub fn label_of(resume: &Resume, key: &str) -> String {
    let label = resume.contact_labels.as_ref().and_then(|all| all.get(key));
    label.and_then(Value::as_str).unwrap_or("").to_owned()
}

/// An empty label shows the address again.
pub fn set_label(resume: &mut Resume, key: &str, label: &str) {
    if js_len(label) > LABEL_MAX {
        return;
    }
    let label = (!js_trim(label).is_empty()).then_some(label);
    set_key(&mut resume.contact_labels, key, label);
}

#[derive(Clone, Debug, PartialEq)]
pub enum Hex {
    /// Nothing yet, or a color that is still being typed.
    Partial,
    Invalid,
    /// Too light on the paper, with its contrast ratio.
    Low(f64),
    Fine(String),
}

/// Reads a color that a person types for a part.
pub fn read_hex(part: &str, text: &str) -> Hex {
    let text = js_trim(text).to_ascii_lowercase();
    let digits = text.strip_prefix('#').unwrap_or(&text);
    if !digits.bytes().all(|byte| byte.is_ascii_hexdigit()) || digits.len() > 6 {
        return Hex::Invalid;
    }
    let digits = match digits.len() {
        3 => digits.chars().flat_map(|digit| [digit, digit]).collect(),
        6 => digits.to_owned(),
        _ => return Hex::Partial,
    };
    let hex = format!("#{digits}");
    let ratio = colors::contrast_on_paper(&hex);
    if ratio < colors::contrast_floor(part) {
        Hex::Low(ratio)
    } else {
        Hex::Fine(hex)
    }
}
