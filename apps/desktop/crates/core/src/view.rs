//! What a résumé prints, as linear blocks in reading order. The preview, the
//! PDF, and the plain text all read this one list, so they cannot differ. It
//! mirrors `resume-to-preview.ts` and `resume-blocks.ts` of the web app.

use serde_json::Number;

use crate::colors::{allowed, rgb};
use crate::dates::{by_recency, localize};
use crate::labels::{Labels, labels};
use crate::links::{printed_links, usable_labels, with_https};
use crate::model::{Entry, Resume, Section};
use crate::registry::SectionKind;
use crate::rich::{RichBlock, blocks_of, is_empty};
use crate::rich_edit::run_places;
use crate::text::{is_js_space, join_present, js_trim};

#[derive(Clone, Debug, PartialEq)]
pub struct Contact {
    /// The icon's name: `phone`, `email`, `location`, or a link platform.
    pub icon: &'static str,
    /// The text on the page: the address, or the person's own label.
    pub value: String,
    pub address: String,
    pub href: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Align {
    Top,
    Center,
    Bottom,
}

#[derive(Clone, Debug, PartialEq)]
pub struct HeaderView {
    pub name: String,
    pub headline: String,
    pub photo: Option<String>,
    pub photo_size: f32,
    /// The corner radius in percent of the size.
    pub photo_radius: f32,
    pub photo_align: Align,
    pub contacts: Vec<Contact>,
    pub show_icons: bool,
}

/// An entry with dates. Education reads the degree as the title, and the
/// institution as the place.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Item {
    pub title: String,
    pub title_href: Option<String>,
    pub place: String,
    pub place_href: Option<String>,
    pub location: String,
    pub context: String,
    pub start: String,
    pub end: String,
    pub body: Vec<RichBlock>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum BlockKind {
    Header(HeaderView),
    Heading(String),
    Rich(Vec<RichBlock>),
    Experience(Item),
    Education(Item),
    Certificate(Item),
    /// Names with an optional level, in one or two columns.
    Grid {
        items: Vec<(String, String)>,
        columns: usize,
    },
}

/// Where the document stores what a block prints.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Origin {
    /// Empty for the header.
    pub section: String,
    /// The entries, in the order that the block prints them. For the header,
    /// the field of each contact, or the id of its link.
    pub entries: Vec<String>,
    /// The line and the byte that each run of the rich text starts at. Only
    /// the lines with text count.
    pub runs: Vec<(usize, usize)>,
    /// Whether the person can change the text of the block. A core heading
    /// prints in the document's language, and parsers look for it.
    pub fixed: bool,
    /// Whether an entry has a place for the dates, and an item for a level.
    pub dated: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Block {
    pub kind: BlockKind,
    pub origin: Origin,
    /// The space above, when the block is not the first on its page.
    pub gap: f32,
    pub keep_with_next: bool,
}

/// The colors the person picked. A part without one keeps the template's.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Ink {
    pub name: Option<[u8; 3]>,
    pub heading: Option<[u8; 3]>,
    pub rule: Option<[u8; 3]>,
    pub link: Option<[u8; 3]>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Page {
    pub blocks: Vec<Block>,
    pub language: String,
    pub font: Option<String>,
    pub letter_spacing: f32,
    pub line_height: Option<f32>,
    pub name_scale: f32,
    pub title_scale: f32,
    pub body_scale: f32,
    pub ink: Ink,
}

const SECTION_GAP: f32 = 24.0;
const BODY_GAP: f32 = 8.0;
const ENTRY_GAP: f32 = 16.0;

fn number(value: Option<&Number>, fallback: f32) -> f32 {
    value
        .and_then(Number::as_f64)
        .map_or(fallback, |value| value as f32)
}

fn plain(entry: &Entry, key: &str) -> String {
    js_trim(entry.fields.plain(key)).into()
}

fn heading(title: String, origin: Origin) -> Block {
    Block {
        kind: BlockKind::Heading(title),
        origin,
        gap: SECTION_GAP,
        keep_with_next: true,
    }
}

fn body(kind: BlockKind, origin: Origin) -> Block {
    Block {
        kind,
        origin,
        gap: BODY_GAP,
        keep_with_next: false,
    }
}

/// The heading of a section, on the page and in every text. Only a custom
/// section has a title of its own. The stored title of another one can hold an
/// old name, and nothing reads it.
pub(crate) fn heading_text(section: &Section, kind: SectionKind, words: &Labels) -> String {
    if kind == SectionKind::Custom {
        return section.title.clone();
    }
    words.heading(kind).into()
}

/// The keys of an entry that print as its title, place, and link.
pub(crate) struct ItemKeys {
    pub title: &'static str,
    pub place: &'static str,
    pub body: &'static str,
    website: Option<&'static str>,
    links_title: bool,
}

pub(crate) fn item_keys(kind: SectionKind) -> ItemKeys {
    let keys = |title, place| ItemKeys {
        title,
        place,
        body: "description",
        website: None,
        links_title: false,
    };
    match kind {
        SectionKind::Projects => ItemKeys {
            website: Some("website"),
            links_title: true,
            ..keys("title", "company")
        },
        SectionKind::Organizations => keys("role", "organization"),
        SectionKind::Education => ItemKeys {
            body: "details",
            ..keys("degree", "institution")
        },
        SectionKind::Certifications => ItemKeys {
            website: Some("url"),
            links_title: true,
            ..keys("name", "issuer")
        },
        SectionKind::Custom => keys("title", "subtitle"),
        _ => ItemKeys {
            website: Some("website"),
            ..keys("title", "company")
        },
    }
}

fn item(entry: &Entry, kind: SectionKind) -> Item {
    let keys = item_keys(kind);
    let href = keys
        .website
        .map(|key| plain(entry, key))
        .filter(|website| !website.is_empty())
        .map(|website| with_https(&website));
    let (title_href, place_href) = if keys.links_title {
        (href, None)
    } else {
        (None, href)
    };
    Item {
        title: plain(entry, keys.title),
        title_href,
        place: plain(entry, keys.place),
        place_href,
        location: plain(entry, "location"),
        context: plain(entry, "companyContext"),
        start: plain(entry, "startDate"),
        end: plain(entry, "endDate"),
        body: blocks_of(entry.fields.rich(keys.body)),
    }
}

fn has_content(item: &Item, kind: SectionKind) -> bool {
    let named = !item.title.is_empty() || !item.place.is_empty();
    let only_named = matches!(kind, SectionKind::Education | SectionKind::Certifications);
    named || (!only_named && !is_empty(&item.body))
}

/// Whether the page has a place for an entry.
pub(crate) fn prints(entry: &Entry, kind: SectionKind) -> bool {
    has_content(&item(entry, kind), kind)
}

fn item_blocks(section: &Section, kind: SectionKind, words: &Labels) -> Vec<Block> {
    let mut items: Vec<_> = section
        .entries
        .iter()
        .map(|entry| (item(entry, kind), entry))
        .filter(|(item, _)| has_content(item, kind))
        .collect();
    // Certificates have no dates, and a custom list keeps its own order.
    if !matches!(kind, SectionKind::Certifications | SectionKind::Custom) {
        items.sort_by(|(a, _), (b, _)| by_recency((&a.start, &a.end), (&b.start, &b.end)));
    }
    for (item, _) in &mut items {
        item.start = localize(&item.start, words);
        item.end = localize(&item.end, words);
    }
    items
        .into_iter()
        .enumerate()
        .map(|(index, (item, entry))| Block {
            origin: Origin {
                section: section.id.clone(),
                entries: vec![entry.id.clone()],
                runs: run_places(entry.fields.rich(item_keys(kind).body)),
                fixed: false,
                dated: kind != SectionKind::Certifications,
            },
            kind: match kind {
                SectionKind::Education => BlockKind::Education(item),
                SectionKind::Certifications => BlockKind::Certificate(item),
                _ => BlockKind::Experience(item),
            },
            gap: if index == 0 { BODY_GAP } else { ENTRY_GAP },
            keep_with_next: false,
        })
        .collect()
}

fn grid_blocks(section: &Section, kind: SectionKind, words: &Labels) -> Vec<Block> {
    let shows = section.shows_proficiency();
    let printed = section
        .entries
        .iter()
        .filter(|entry| !plain(entry, "name").is_empty());
    let origin = Origin {
        section: section.id.clone(),
        entries: printed.clone().map(|entry| entry.id.clone()).collect(),
        dated: shows,
        ..Origin::default()
    };
    let items: Vec<_> = printed
        .map(|entry| {
            let level = if shows {
                words.level(kind, &plain(entry, "level"))
            } else {
                String::new()
            };
            (plain(entry, "name"), level)
        })
        .collect();
    if items.is_empty() {
        return Vec::new();
    }
    let kind = BlockKind::Grid {
        items,
        columns: section.column_count(),
    };
    vec![body(kind, origin)]
}

/// The blocks of a section with its heading, or nothing when it is empty.
fn section_blocks(section: &Section, words: &Labels) -> Vec<Block> {
    let Some(kind) = section.kind().filter(|_| !section.is_hidden()) else {
        return Vec::new();
    };
    let blocks = if section.is_body() {
        let first = section.entries.first();
        let rich = blocks_of(first.and_then(|entry| entry.fields.rich("body")));
        if is_empty(&rich) {
            Vec::new()
        } else {
            let origin = Origin {
                section: section.id.clone(),
                entries: first.map(|entry| entry.id.clone()).into_iter().collect(),
                runs: run_places(first.and_then(|entry| entry.fields.rich("body"))),
                ..Origin::default()
            };
            vec![body(BlockKind::Rich(rich), origin)]
        }
    } else if kind.is_grid() {
        grid_blocks(section, kind, words)
    } else {
        item_blocks(section, kind, words)
    };
    if blocks.is_empty() {
        return blocks;
    }
    let origin = Origin {
        section: section.id.clone(),
        fixed: kind != SectionKind::Custom,
        ..Origin::default()
    };
    std::iter::once(heading(heading_text(section, kind, words), origin))
        .chain(blocks)
        .collect()
}

fn contacts(resume: &Resume) -> Vec<(Contact, String)> {
    let field = |key: &str| js_trim(resume.header.fields.plain(key));
    let contact = |icon, address: String, href| Contact {
        icon,
        value: address.clone(),
        address,
        href,
    };
    let custom = usable_labels(resume.contact_labels.as_ref(), &resume.header);
    let labeled = |mut contact: Contact, id: &str| {
        if let Some(label) = custom.get(id).and_then(|label| label.as_str()) {
            contact.value = label.into();
        }
        contact
    };
    let mut out = Vec::new();
    let phone = field("phone");
    if !phone.is_empty() {
        let digits: String = phone.chars().filter(|c| !is_js_space(*c)).collect();
        let view = contact("phone", phone.into(), Some(format!("tel:{digits}")));
        out.push((view, "phone".into()));
    }
    let email = field("email");
    if !email.is_empty() {
        let view = contact("email", email.into(), Some(format!("mailto:{email}")));
        out.push((labeled(view, "email"), "email".into()));
    }
    for link in printed_links(&resume.header) {
        let url = with_https(&link.url);
        let view = contact(link.platform, url.clone(), Some(url));
        out.push((labeled(view, &link.id), link.id));
    }
    let location = join_present(&[field("city"), field("province"), field("country")], ", ");
    if !location.is_empty() {
        out.push((contact("location", location, None), "location".into()));
    }
    out
}

fn header_view(resume: &Resume, contacts: Vec<Contact>, words: &Labels) -> HeaderView {
    let field = |key: &str| js_trim(resume.header.fields.plain(key));
    let (first, last) = (field("firstName"), field("lastName"));
    HeaderView {
        name: if words.family_name_first {
            join_present(&[last, first], "")
        } else {
            join_present(&[first, last], " ")
        },
        headline: field("jobTitle").into(),
        photo: resume.header.photo.clone(),
        photo_size: number(resume.photo_size.as_ref(), 56.0).clamp(40.0, 96.0),
        photo_radius: number(resume.photo_radius.as_ref(), 0.0).clamp(0.0, 50.0),
        photo_align: match resume.photo_align.as_deref() {
            Some("center") => Align::Center,
            Some("bottom") => Align::Bottom,
            _ => Align::Top,
        },
        contacts,
        show_icons: resume.show_icons.unwrap_or(true),
    }
}

/// The first section of each type prints. A custom section always does.
fn printed_sections(resume: &Resume) -> impl Iterator<Item = &Section> {
    let is_first = |index: usize, section: &Section| {
        section.kind() == Some(SectionKind::Custom)
            || !resume.sections[..index]
                .iter()
                .any(|earlier| earlier.type_id == section.type_id)
    };
    resume
        .sections
        .iter()
        .enumerate()
        .filter(move |(index, section)| is_first(*index, section))
        .map(|(_, section)| section)
}

/// The header and the look of a résumé, with none of its sections. A cover
/// letter has the same ones.
pub(crate) fn frame_of(resume: &Resume) -> Page {
    let words = labels(&resume.language);
    let (contacts, keys) = contacts(resume).into_iter().unzip();
    let header = Block {
        kind: BlockKind::Header(header_view(resume, contacts, words)),
        origin: Origin {
            entries: keys,
            ..Origin::default()
        },
        gap: 0.0,
        keep_with_next: false,
    };
    let colors = allowed(resume.colors.as_ref());
    let ink = |part: &str| colors.get(part).and_then(|hex| hex.as_str()).map(rgb);
    let scale = |value: Option<&Number>| number(value, 1.0).clamp(0.8, 1.2);
    Page {
        blocks: vec![header],
        language: resume.language.clone(),
        font: resume.font.clone(),
        letter_spacing: number(resume.letter_spacing.as_ref(), 0.0).clamp(-0.5, 0.5),
        line_height: resume
            .line_height
            .as_ref()
            .map(|value| number(Some(value), 1.4).clamp(1.2, 2.0)),
        name_scale: scale(resume.name_scale.as_ref()),
        title_scale: scale(resume.title_scale.as_ref()),
        body_scale: scale(resume.body_scale.as_ref()),
        ink: Ink {
            name: ink("name"),
            heading: ink("heading"),
            rule: ink("rule"),
            link: ink("link"),
        },
    }
}

pub fn page_of(resume: &Resume) -> Page {
    let words = labels(&resume.language);
    let mut page = frame_of(resume);
    let is_summary = |section: &&Section| section.kind() == Some(SectionKind::Summary);
    let summary = printed_sections(resume).filter(is_summary);
    let others = printed_sections(resume).filter(|section| !is_summary(section));
    for section in summary.chain(others) {
        page.blocks.extend(section_blocks(section, words));
    }
    let spacing = number(resume.section_spacing.as_ref(), 0.0).clamp(-24.0, 60.0);
    for block in &mut page.blocks {
        if matches!(block.kind, BlockKind::Heading(_)) {
            block.gap = (block.gap + spacing).max(0.0);
        }
    }
    page
}
