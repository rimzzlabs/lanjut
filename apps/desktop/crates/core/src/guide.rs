//! The guides of the web app (`apps/web/src/content/guides`), as blocks that a
//! window can draw. `build.rs` puts the Markdown in the library, so a guide
//! that changes on the web changes here with the next build.

mod blocks;
mod dates;

use std::collections::HashMap;
use std::sync::LazyLock;

use serde::Deserialize;

pub use blocks::{Align, Block, Inline, Link, Span, Table, read as read_blocks};
pub use dates::long as long_date;

use crate::export_text::to_text;
use crate::templates::Template;
use crate::text::is_js_space;

const WORDS_PER_MINUTE: f64 = 200.0;
/// The lines of plain text on the cover of a guide.
const COVER_LINES: usize = 18;

/// Who writes the guides, and their site.
pub const AUTHOR: (&str, &str) = ("Rizki Citra", "https://rimzzlabs.com");

#[derive(Deserialize)]
struct Language {
    words: Words,
    samples: Vec<Sample>,
    guides: Vec<Source>,
}

#[derive(Deserialize)]
struct Source {
    slug: String,
    source: String,
}

/// The copy around the guides, in the language of the guides.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Words {
    pub hub_title: String,
    pub hub_description: String,
    pub hub_link: String,
    pub byline: String,
    pub published: String,
    pub updated: String,
    pub plain_text_label: String,
    pub cta_heading: String,
    pub cta_body: String,
    pub cta_build: String,
    pub cta_templates: String,
    pub on_this_page: String,
    pub more_guides: String,
    pub read_guide: String,
    reading_time: String,
    pub sample_open: String,
    pub sample_all: String,
    pub sample_use: String,
}

impl Words {
    /// Such as "5 min read".
    pub fn reading_time(&self, minutes: u32) -> String {
        self.reading_time.replace("{minutes}", &minutes.to_string())
    }
}

/// A template of the sample gallery.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Sample {
    pub id: String,
    pub description: String,
}

impl Sample {
    pub fn name(&self) -> String {
        Template::parse(&self.id).map_or_else(
            || Template::name_of(&self.id),
            |template| template.name().into(),
        )
    }
}

/// A heading in the list "On this page".
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Content {
    pub level: u8,
    /// The id of the heading, as `Link::Heading` names it.
    pub id: String,
    pub text: String,
}

/// The parts of a guide's page under its title, in order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Part {
    /// The list "On this page" (`Guide::contents`).
    Contents,
    /// The sample résumé of the language in these templates, a tile that leads
    /// to all of them, and the same résumé as plain text.
    Samples(Vec<Sample>),
    /// `Guide::blocks`.
    Body,
    /// The card with the buttons to a new résumé and to the templates.
    StartYours,
    /// The other guides, by slug.
    MoreGuides(Vec<String>),
}

/// The picture of a guide in the list of guides.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cover {
    /// The first page of the sample résumé in this template.
    Page(&'static str),
    /// The first lines of the sample résumé as plain text (`cover_text`).
    Text,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Guide {
    pub slug: String,
    /// The title for a tab or a window.
    pub title: String,
    pub description: String,
    /// The title on the page.
    pub heading: String,
    pub lead: String,
    /// The days as `2026-12-27`.
    pub published: String,
    pub updated: String,
    /// Such as "Updated", and the day in words.
    pub date: (String, String),
    pub minutes: u32,
    pub contents: Vec<Content>,
    pub blocks: Vec<Block>,
    pub cover: Cover,
    pub parts: Vec<Part>,
}

static LANGUAGES: LazyLock<HashMap<String, Language>> = LazyLock::new(|| {
    let text = include_str!(concat!(env!("OUT_DIR"), "/guides.json"));
    // It is part of the build, and a test reads each language.
    serde_json::from_str(text).expect("the bundled guides are valid")
});

/// A language that has no guides gets the English ones.
fn language(id: &str) -> (&str, &'static Language) {
    match LANGUAGES.get(id) {
        Some(language) => (id, language),
        None => ("en", &LANGUAGES["en"]),
    }
}

pub fn words(language_id: &str) -> &'static Words {
    &language(language_id).1.words
}

/// The guides in the order of the web's list.
pub fn guides(language_id: &str) -> Vec<Guide> {
    let (id, language) = language(language_id);
    language
        .guides
        .iter()
        .filter_map(|source| read(id, language, source))
        .collect()
}

pub fn guide(language_id: &str, slug: &str) -> Option<Guide> {
    let (id, language) = language(language_id);
    let source = language.guides.iter().find(|source| source.slug == slug)?;
    read(id, language, source)
}

/// The sample résumé of a language as plain text, as the gallery shows it.
pub fn sample_text(language_id: &str) -> String {
    to_text(&crate::model::sample(language(language_id).0, ""))
}

/// The first lines of that text, for a cover.
pub fn cover_text(language_id: &str) -> String {
    let text = sample_text(language_id);
    text.split('\n')
        .take(COVER_LINES)
        .collect::<Vec<_>>()
        .join("\n")
}

fn reading_minutes(markdown: &str) -> u32 {
    let words = markdown.split(is_js_space).filter(|word| !word.is_empty());
    let minutes = (words.count() as f64 / WORDS_PER_MINUTE + 0.5).floor();
    minutes.max(1.0) as u32
}

fn read(language_id: &str, language: &Language, source: &Source) -> Option<Guide> {
    let text = source.source.replace("\r\n", "\n");
    let (details, body) = text.strip_prefix("---\n")?.split_once("\n---\n")?;
    let details = crate::yaml::read_value(details).ok()?;
    let detail = |key: &str| details[key].as_str().map(String::from);
    let blocks = blocks::read(body);
    let contents: Vec<Content> = blocks
        .iter()
        .filter_map(|block| match block {
            Block::Heading { level, id, text } if matches!(level, 2 | 3) => Some(Content {
                level: *level,
                id: id.clone(),
                text: blocks::plain_text(text),
            }),
            _ => None,
        })
        .collect();
    let is_example = source.slug == "ats-resume-examples";
    let others: Vec<String> = language
        .guides
        .iter()
        .filter(|other| other.slug != source.slug)
        .map(|other| other.slug.clone())
        .collect();
    let parts = [
        (!contents.is_empty()).then_some(Part::Contents),
        is_example.then(|| Part::Samples(language.samples.clone())),
        Some(Part::Body),
        Some(Part::StartYours),
        (!others.is_empty()).then_some(Part::MoreGuides(others)),
    ];
    let (published, updated) = (detail("published")?, detail("updated")?);
    let label = if published == updated {
        &language.words.published
    } else {
        &language.words.updated
    };
    Some(Guide {
        slug: source.slug.clone(),
        title: detail("title")?,
        description: detail("description")?,
        heading: detail("heading")?,
        lead: detail("lead")?,
        date: (label.clone(), dates::long(language_id, &updated)),
        published,
        updated,
        minutes: reading_minutes(body),
        contents,
        blocks,
        cover: if is_example {
            Cover::Page("awal")
        } else {
            Cover::Text
        },
        parts: parts.into_iter().flatten().collect(),
    })
}
