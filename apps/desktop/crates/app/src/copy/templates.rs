//! The words of the template page, from `platform.templates` of the web copy.

use lanjut_core::presets::Field;

pub const FIELD: &str = "Field of work";
pub const LIST: &str = "Templates";
pub const BACK: &str = "Back";
pub const ALL: &str = "Back to all templates";
pub const WITH: &str = "Preview with";
pub const IN_USE: &str = "In use";
pub const SAMPLE: &str = "Sample";

pub fn use_it(name: &str) -> String {
    format!("Use {name}")
}

pub fn apply_to(title: &str) -> String {
    format!("Apply to {title}")
}

pub fn open(title: &str) -> String {
    format!("Open {title}")
}

pub fn preview_of(name: &str) -> String {
    format!("Preview of {name}")
}

/// The name of a field, and who its pages show.
pub const fn field(field: Field) -> (&'static str, &'static str) {
    match field {
        Field::Software => (
            "Software engineering",
            "Shown on the résumé of a software engineer.",
        ),
        Field::Technology => ("Technology", "Shown on the résumé of a data scientist."),
        Field::Creative => (
            "Creative and design",
            "Shown on the résumé of a brand designer.",
        ),
        Field::Academic => (
            "Academic and research",
            "Shown on the résumé of a postdoctoral researcher.",
        ),
        Field::Business => (
            "Business and finance",
            "Shown on the résumé of a financial analyst.",
        ),
        Field::Healthcare => ("Healthcare", "Shown on the résumé of a registered nurse."),
        Field::Education => ("Education", "Shown on the résumé of a mathematics teacher."),
        Field::Marketing => (
            "Marketing and sales",
            "Shown on the résumé of a digital marketing manager.",
        ),
    }
}

pub fn description(id: &str) -> &'static str {
    match id {
        "awal" => {
            "A clean, single-column ATS-safe starter. Linear reading order, no columns or tables, with room for every section."
        }
        "ketat" => {
            "A compact serif classic: centered ruled section headings, right-aligned contact column, and italic dates. Dense without feeling cramped."
        }
        "luasa" => {
            "An airy minimalist layout: letterspaced headings, a single contact line, and slim accent bars. Generous whitespace throughout."
        }
        "tebal" => {
            "A bold, modern statement: oversized name, heavy uppercase headings over thick rules, and strong typographic hierarchy."
        }
        "klasik" => {
            "A traditional all-serif CV: centered name and contacts, quiet centered headings, and italic dates. Timeless and formal."
        }
        "ketik" => {
            "A typewriter-flavored technical look: monospace name, headings, and dates over a clean sans body. Built for developers."
        }
        "polos" => {
            "A plain, Harvard-style page in an Arial-like sans: bold underlined headings and everything aligned left. The safest choice for strict applicant tracking systems."
        }
        "garis" => {
            "A clean sans layout: each heading runs into a thin rule across the page, with contact icons and quiet gray dates."
        }
        "anggun" => {
            "A soft Garamond look: a centered name, italic section headings over a short rule, and italic dates. Formal and literary."
        }
        "tegas" => {
            "Merriweather headings over a Source Sans body: a thick bar marks each section, with contact icons. Strong but readable."
        }
        "segar" => {
            "A compact, modern Open Sans page: a large name, underlined bold headings, and tight spacing for a full page of experience."
        }
        "rapi" => {
            "A tidy corporate page in a Calibri-like sans: bold uppercase headings over a gray rule and a single contact line. Looks at home next to a Word résumé."
        }
        "lugas" => {
            "A direct Roboto page: a large bold name, contact icons, and a rule above each heading. Plain and confident."
        }
        "kertas" => {
            "An academic page in a Times-like serif: a centered uppercase name, bold ruled headings, and italic places. Made for research and teaching roles."
        }
        "jurnal" => {
            "An editorial Source Serif look: a large name, an italic headline, and a thick rule under each heading."
        }
        "kode" => {
            "IBM Plex Mono for the name, headings, roles, and dates over a clean sans body, with dotted heading rules and contact icons. Built for engineers."
        }
        "mesin" => {
            "Courier Prime typewriter type for the name, headings, roles, and dates over a Lora serif body, with a centered uppercase name and underlined headings."
        }
        "ringkas" => {
            "The most compact layout: small gray headings, a single contact line, and tight line spacing to fit a long history on one page."
        }
        "tengah" => {
            "A centered name and contacts, with each heading centered between two thin rules. Balanced and calm."
        }
        "elok" => {
            "A Lora name over a clean Inter body: letterspaced headings under a thin rule, and contact icons."
        }
        _ => "",
    }
}
