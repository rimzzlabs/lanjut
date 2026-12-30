//! How each template looks, as data. The measures come from the web templates
//! (`apps/web/src/components/editor/templates`) and from
//! `packages/resume/src/templates.ts`. The layout reads this table only, so a
//! new template is a new row here.

mod looks;

use crate::model::Resume;
use crate::scene::Rgb;
use Slot::Sans;
use looks::LOOKS;

pub const FOREGROUND: Rgb = [10, 10, 10];
pub const MUTED: Rgb = [82, 82, 82];

/// The place of a font in a template. A picked font takes all three.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Slot {
    Sans,
    Serif,
    Mono,
}

/// One kind of text in a template.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Type {
    pub slot: Slot,
    pub size: f32,
    pub weight: u16,
    pub italic: bool,
    pub upper: bool,
    pub underline: bool,
    /// Letter spacing in em. Only the screen shows it: in a PDF it splits the
    /// words for a parser.
    pub tracking: f32,
    pub color: Rgb,
}

/// A line of a heading or a bar beside a block.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rule {
    /// The space between the line and the text.
    pub gap: f32,
    pub thickness: f32,
    pub color: Rgb,
    pub opacity: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Heading {
    Plain,
    Below(Rule),
    /// A line as wide as the text.
    BelowText(Rule),
    /// A short line in the middle, and its width.
    BelowShort(Rule, f32),
    Above(Rule),
    /// A line above and a line below.
    Between(Rule),
    /// A line from the text to the right edge.
    After(Rule),
    /// A line on each side of the text.
    Around(Rule),
    Bar(Rule),
    /// A line of dashes, and the length of one. The rule's color is fixed when
    /// the last value is false.
    Dashes(Rule, f32, bool),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Contacts {
    /// One under the other, at the right of the name.
    Side { gap: f32, icon_at_end: bool },
    /// One text with a separator. `whole` keeps each contact on one line.
    Text {
        separator: &'static str,
        whole: bool,
    },
    /// Items in a row that wraps.
    Row { gap: (f32, f32), icons: bool },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    pub id: &'static str,
    pub name: &'static str,
    /// The line height of the body text when the résumé sets none.
    pub line_height: f64,
    pub sans: &'static str,
    pub serif: &'static str,
    pub mono: &'static str,
    pub kerning: bool,

    pub centered: bool,
    /// A bar at the left of the header.
    pub header_bar: Option<Rule>,
    pub full_name: Type,
    pub headline: Type,
    pub headline_gap: f32,
    pub contacts: Contacts,
    pub contact: Type,
    pub contacts_gap: f32,

    pub heading: Type,
    pub heading_line: Heading,
    pub heading_centered: bool,

    /// The font of rich text, of a company's context, and of the lists.
    pub body: Slot,
    pub title: Type,
    pub links_projects: bool,
    pub dates: Type,
    pub dates_mark: &'static str,
    pub tabular_dates: bool,
    /// A date size that the size of the body does not change.
    pub fixed_dates: bool,
    /// The dates stand on the line of the company, not on the line of the title.
    pub dates_on_place: bool,
    pub place: Type,
    /// The space under the title of an education entry.
    pub education_gap: f32,
    pub square_bullets: bool,
    /// A bar at the left of the summary, the education, and the certificates.
    pub bar: Option<Rule>,
}

pub(crate) const fn text(slot: Slot, size: f32) -> Type {
    Type {
        slot,
        size,
        weight: 400,
        italic: false,
        upper: false,
        underline: false,
        tracking: 0.0,
        color: FOREGROUND,
    }
}

impl Type {
    pub(crate) const fn weight(self, weight: u16) -> Self {
        Self { weight, ..self }
    }

    const fn italic(self) -> Self {
        Self {
            italic: true,
            ..self
        }
    }

    const fn upper(self) -> Self {
        Self {
            upper: true,
            ..self
        }
    }

    const fn tracked(self, tracking: f32) -> Self {
        Self { tracking, ..self }
    }

    const fn underline(self) -> Self {
        Self {
            underline: true,
            ..self
        }
    }

    pub(crate) const fn muted(self) -> Self {
        Self {
            color: MUTED,
            ..self
        }
    }
}

const fn rule(gap: f32, thickness: f32, color: Rgb, opacity: f32) -> Rule {
    Rule {
        gap,
        thickness,
        color,
        opacity,
    }
}

const ROW: Contacts = Contacts::Row {
    gap: (16.0, 4.0),
    icons: true,
};
const CENTERED_ROW: Contacts = Contacts::Row {
    gap: (12.0, 2.0),
    icons: false,
};

const fn inline(separator: &'static str, whole: bool) -> Contacts {
    Contacts::Text { separator, whole }
}

/// What most templates share: a name, a row of contacts under it, and entries
/// in Inter.
const BASE: Look = Look {
    id: "",
    name: "",
    line_height: 1.4,
    sans: "Inter",
    serif: "Lora",
    mono: "GeistMono",
    kerning: true,
    centered: false,
    header_bar: None,
    full_name: text(Sans, 24.0).weight(700),
    headline: text(Sans, 14.0).muted(),
    headline_gap: 2.0,
    contacts: ROW,
    contact: text(Sans, 12.0),
    contacts_gap: 8.0,
    heading: text(Sans, 14.0).weight(700),
    heading_line: Heading::Plain,
    heading_centered: false,
    body: Sans,
    title: text(Sans, 14.0).weight(600),
    links_projects: true,
    dates: text(Sans, 12.0).muted(),
    dates_mark: "–",
    tabular_dates: false,
    fixed_dates: false,
    dates_on_place: false,
    place: text(Sans, 12.0).muted(),
    education_gap: 0.0,
    square_bullets: false,
    bar: None,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Template {
    Awal,
    Ketat,
    Luasa,
    Tebal,
    Klasik,
    Ketik,
    Polos,
    Garis,
    Anggun,
    Tegas,
    Segar,
    Rapi,
    Lugas,
    Kertas,
    Jurnal,
    Kode,
    Mesin,
    Ringkas,
    Tengah,
    Elok,
}

impl Template {
    /// In the order that every list of templates shows: by name.
    pub const ALL: [Self; 20] = [
        Self::Anggun,
        Self::Awal,
        Self::Elok,
        Self::Garis,
        Self::Jurnal,
        Self::Kertas,
        Self::Ketat,
        Self::Ketik,
        Self::Klasik,
        Self::Kode,
        Self::Luasa,
        Self::Lugas,
        Self::Mesin,
        Self::Polos,
        Self::Rapi,
        Self::Ringkas,
        Self::Segar,
        Self::Tebal,
        Self::Tegas,
        Self::Tengah,
    ];

    pub fn look(self) -> &'static Look {
        &LOOKS[self as usize]
    }

    /// The template of an id, or nothing for one that this app cannot draw.
    pub fn parse(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|template| template.id() == id)
    }

    pub fn id(self) -> &'static str {
        self.look().id
    }

    pub fn name(self) -> &'static str {
        self.look().name
    }

    /// The name of a template by its id, also of one that this app cannot draw:
    /// each id is its name in lower case.
    pub fn name_of(id: &str) -> String {
        let mut letters = id.chars();
        letters.next().map_or_else(String::new, |first| {
            first.to_uppercase().chain(letters).collect()
        })
    }

    /// Whether the header can show an icon beside each contact.
    pub fn has_icons(self) -> bool {
        match self.look().contacts {
            Contacts::Side { .. } => true,
            Contacts::Row { icons, .. } => icons,
            Contacts::Text { .. } => false,
        }
    }

    /// The template that draws a résumé. Awal stands in for one that this app
    /// does not know.
    pub fn of(resume: &Resume) -> Self {
        Self::parse(&resume.template_id).unwrap_or(Self::Awal)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_template_has_its_own_look_and_the_list_is_by_name() {
        for template in Template::ALL {
            assert_eq!(format!("{template:?}"), template.name());
            assert_eq!(Template::name_of(template.id()), template.name());
            assert_eq!(Template::parse(template.id()), Some(template));
        }
        assert!(Template::ALL.is_sorted_by_key(|template| template.name()));
    }
}
