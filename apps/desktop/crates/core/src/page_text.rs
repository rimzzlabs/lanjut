//! The texts of the résumé page that a person edits in place: where each one
//! is stored, what the page shows of it while it is in use, and how a place on
//! the page leads to a place in the text. It mirrors `page-text.ts`,
//! `page-text-print.ts`, `page-text-nearest.ts`, and `page-text-stops.ts` of
//! the web app.

use std::ops::Range;

use serde_json::{Value, json};

use crate::edit;
use crate::labels::labels;
use crate::letter_view::field_at;
use crate::letter_words::LetterField;
use crate::model::{Entry, Resume, Section, empty_rich};
use crate::person_name::{PersonName, join_name, spaced};
use crate::registry::SectionKind;
use crate::rich::{blocks_of, is_empty, is_list, runs_of};
use crate::rich_edit::{RichText, Style};
use crate::spot::{Part, Place};
use crate::text::{join_present, js_trim};
use crate::view::{item_keys, prints};

/// Where a text of the résumé page is stored.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Address {
    Name,
    Header(&'static str),
    Link(String),
    SectionTitle(String),
    Entry {
        section: String,
        entry: String,
        key: &'static str,
    },
    /// A text of a cover letter. A résumé has none, so the functions here give
    /// nothing for it. `letter_view` reads it, and `ResolvedLetter` writes it.
    Letter(LetterField),
}

fn shown_section<'a>(resume: &'a Resume, id: &str) -> Option<&'a Section> {
    let section = resume.sections.iter().find(|section| section.id == id)?;
    (!section.is_hidden()).then_some(section)
}

fn entry_of<'a>(resume: &'a Resume, address: &Address) -> Option<(&'a Section, &'a Entry)> {
    let Address::Entry { section, entry, .. } = address else {
        return None;
    };
    let section = shown_section(resume, section)?;
    let entry = section.entries.iter().find(|other| other.id == *entry)?;
    Some((section, entry))
}

/// The kind of the section that holds a text.
pub fn kind_of(resume: &Resume, address: &Address) -> Option<SectionKind> {
    match address {
        Address::Entry { section, .. } | Address::SectionTitle(section) => {
            shown_section(resume, section)?.kind()
        }
        _ => None,
    }
}

fn entry_key(section: &Section, part: Part) -> Option<&'static str> {
    let kind = section.kind()?;
    if section.is_body() {
        return (part == Part::Body).then_some("body");
    }
    if kind.is_grid() {
        return match part {
            Part::ItemName => Some("name"),
            Part::Level if section.shows_proficiency() => Some("level"),
            _ => None,
        };
    }
    let keys = item_keys(kind);
    let is_job = matches!(kind, SectionKind::Experience | SectionKind::Internship);
    let is_certificate = kind == SectionKind::Certifications;
    match part {
        Part::Title => Some(keys.title),
        Part::Subtitle => Some(keys.place),
        Part::Body if !is_certificate => Some(keys.body),
        Part::Start if !is_certificate => Some("startDate"),
        Part::End if !is_certificate => Some("endDate"),
        Part::Location if is_job || kind == SectionKind::Education => Some("location"),
        Part::Context if is_job => Some("companyContext"),
        _ => None,
    }
}

/// The address of a text on the page. Nothing for a text that the app writes,
/// such as the heading of a core section, and for one that is gone. The
/// location of the header prints several fields and gives the first.
pub fn address_of(resume: &Resume, place: &Place) -> Option<Address> {
    if let Some(field) = field_at(place) {
        return Some(Address::Letter(field));
    }
    if place.section.is_empty() {
        return match (place.part, &*place.entry) {
            (Part::Name, _) => Some(Address::Name),
            (Part::Headline, _) => Some(Address::Header("jobTitle")),
            (Part::Contact, "phone") => Some(Address::Header("phone")),
            (Part::Contact, "email") => Some(Address::Header("email")),
            (Part::Contact, "location") => Some(Address::Header("city")),
            (Part::Contact, id) if !id.is_empty() => Some(Address::Link(id.into())),
            _ => None,
        };
    }
    let section = shown_section(resume, &place.section)?;
    if place.part == Part::Heading {
        let is_custom = section.kind() == Some(SectionKind::Custom);
        return is_custom.then(|| Address::SectionTitle(section.id.clone()));
    }
    let entry = section
        .entries
        .iter()
        .find(|entry| entry.id == *place.entry)?;
    Some(Address::Entry {
        section: section.id.clone(),
        entry: entry.id.clone(),
        key: entry_key(section, place.part)?,
    })
}

/// Whether a text has formatting. The others are one line.
pub fn is_rich(resume: &Resume, address: &Address) -> bool {
    read_rich(resume, address).is_some()
}

/// The stored rich text. Nothing when the page no longer has a place for it.
pub fn read_rich<'a>(resume: &'a Resume, address: &Address) -> Option<&'a Value> {
    let Address::Entry { key, .. } = address else {
        return None;
    };
    entry_of(resume, address)?.1.fields.rich(key)
}

pub fn read_name(resume: &Resume) -> PersonName {
    let fields = &resume.header.fields;
    PersonName {
        first: fields.plain("firstName").into(),
        last: fields.plain("lastName").into(),
    }
}

pub fn family_name_first(resume: &Resume) -> bool {
    labels(&resume.language).family_name_first
}

/// The stored plain value, as the person typed it. Nothing when its place is
/// gone.
pub fn read_line(resume: &Resume, address: &Address) -> Option<String> {
    let header = &resume.header.fields;
    match address {
        Address::Name => Some(join_name(&read_name(resume), family_name_first(resume))),
        // One field holds both, as in the side panel.
        Address::Header("city") if !js_trim(header.plain("province")).is_empty() => {
            let parts = ["city", "province"].map(|key| js_trim(header.plain(key)));
            Some(join_present(&parts, ", "))
        }
        Address::Header(key) => Some(header.plain(key).into()),
        Address::SectionTitle(id) => Some(shown_section(resume, id)?.title.clone()),
        Address::Link(id) => {
            let mut links = crate::links::editable_links(&resume.header).into_iter();
            links.find(|link| link.id == *id).map(|link| link.url)
        }
        Address::Entry { key, .. } => {
            let (_, entry) = entry_of(resume, address)?;
            let plain = entry.fields.rich(key).is_none();
            plain.then(|| entry.fields.plain(key).into())
        }
        Address::Letter(_) => None,
    }
}

/// Writes one plain text. A name goes through `write_name`.
pub fn write_line(resume: &mut Resume, address: &Address, value: &str) {
    match address {
        Address::Name => {
            let first = value.to_owned();
            write_name(
                resume,
                &PersonName {
                    first,
                    last: String::new(),
                },
            );
        }
        Address::Header(key) => {
            resume.header.fields.set_plain(key, value);
            if *key == "city" {
                resume.header.fields.set_plain("province", "");
            }
        }
        Address::Link(id) => edit::set_link(resume, id, "url", value),
        Address::SectionTitle(id) => {
            if let Some(section) = resume.section_mut(id) {
                value.clone_into(&mut section.title);
            }
        }
        Address::Entry {
            section,
            entry,
            key,
        } => {
            edit::set_plain(resume, (section, entry), key, value);
        }
        Address::Letter(_) => {}
    }
}

pub fn write_name(resume: &mut Resume, name: &PersonName) {
    if read_name(resume) != *name {
        resume.header.fields.set_plain("firstName", &name.first);
        resume.header.fields.set_plain("lastName", &name.last);
    }
}

pub fn write_rich(resume: &mut Resume, address: &Address, text: &RichText) {
    if let Address::Entry {
        section,
        entry,
        key,
    } = address
    {
        let doc = text.to_doc(read_rich(resume, address));
        edit::set_rich(resume, (section, entry), key, doc);
    }
}

/// Where the address behind a company, a project, or a certificate is stored.
pub fn link_behind(resume: &Resume, address: &Address) -> Option<Address> {
    let Address::Entry {
        section,
        entry,
        key,
    } = address
    else {
        return None;
    };
    let kind = kind_of(resume, address)?;
    let link = match (kind, *key) {
        (SectionKind::Experience | SectionKind::Internship, "company")
        | (SectionKind::Projects, "title") => "website",
        (SectionKind::Certifications, "name") => "url",
        _ => return None,
    };
    Some(Address::Entry {
        section: section.clone(),
        entry: entry.clone(),
        key: link,
    })
}

/// What a text belongs to, such as the job of a company: the texts that name
/// its entry, without the one that the text itself shows.
pub fn subject(resume: &Resume, address: &Address) -> String {
    let (Address::Entry { key, .. }, Some((section, entry))) = (address, entry_of(resume, address))
    else {
        return String::new();
    };
    let keys = match section.kind() {
        Some(kind) if !kind.is_grid() && !section.is_body() => {
            let keys = item_keys(kind);
            vec![keys.title, keys.place]
        }
        _ => vec!["name"],
    };
    let names = keys.into_iter().filter(|other| other != key);
    let names: Vec<_> = names.map(|key| js_trim(entry.fields.plain(key))).collect();
    join_present(&names, ", ")
}

/// Whether the text goes back to the value that the visit started with. A
/// résumé needs a name, so an emptied one never reaches the document.
pub fn goes_back(address: &Address, typed: &str) -> bool {
    *address == Address::Name && js_trim(typed).is_empty()
}

/// Whether the page has a place for a text, and prints nothing there.
pub fn is_printed_empty(resume: &Resume, address: &Address) -> bool {
    if let Some(doc) = read_rich(resume, address) {
        return is_empty(&blocks_of(Some(doc)));
    }
    read_line(resume, address).is_some_and(|line| js_trim(&line).is_empty())
}

/// Whether an entry has nothing left that the page prints, so the page leaves
/// the whole entry out. Dates, a location, and a level do not keep it.
pub fn is_entry_blank(resume: &Resume, address: &Address) -> bool {
    let Some((section, entry)) = entry_of(resume, address) else {
        return false;
    };
    let Some(kind) = section.kind().filter(|_| !section.is_body()) else {
        return false;
    };
    if kind.is_grid() {
        return js_trim(entry.fields.plain("name")).is_empty();
    }
    !prints(entry, kind)
}

fn has_text(node: &Value) -> bool {
    let text: String = runs_of(node).into_iter().map(|run| run.text).collect();
    !js_trim(&text).is_empty()
}

/// The nodes that hold text. An item starts with a paragraph, so one over a
/// lone sub-list stays.
fn keep_printed(nodes: &mut Vec<Value>) {
    nodes.retain(has_text);
    for list in nodes.iter_mut().filter(|node| is_list(node)) {
        let Some(items) = list.get_mut("content").and_then(Value::as_array_mut) else {
            continue;
        };
        items.retain(has_text);
        for item in items {
            let Some(content) = item.get_mut("content").and_then(Value::as_array_mut) else {
                continue;
            };
            keep_printed(content);
            if content.first().is_some_and(is_list) {
                content.insert(0, json!({ "type": "paragraph" }));
            }
        }
    }
}

/// What the page prints of a stored text. The page leaves out empty lines, so
/// the editor starts without them too, and no line moves when a text opens.
pub fn printed_text(doc: Option<&Value>) -> RichText {
    let mut doc = doc.cloned().unwrap_or_else(empty_rich);
    if let Some(blocks) = doc.get_mut("content").and_then(Value::as_array_mut) {
        keep_printed(blocks);
    }
    RichText::from_doc(Some(&doc))
}

/// The text of an address as an editor opens it.
pub fn opened(resume: &Resume, address: &Address) -> Option<RichText> {
    if let Some(doc) = read_rich(resume, address) {
        return Some(printed_text(Some(doc)));
    }
    let line = read_line(resume, address)?;
    Some(one_line(js_trim(&line)))
}

/// A text of one line with no formatting.
pub fn one_line(text: &str) -> RichText {
    let mut rich = RichText::default();
    rich.replace(0..0, &single_line(text), &Style::default());
    rich
}

/// A pasted text as one line of plain text.
pub fn single_line(text: &str) -> String {
    if text.contains(['\n', '\r', '\t']) {
        return spaced(text);
    }
    text.into()
}

/// It has the height of a line, prints nothing, and `js_trim` keeps it.
pub(crate) const HOLD: &str = "\u{200b}";

/// Whether the page has nothing to show for a text but the line it holds.
pub fn is_held(page: &Resume, address: &Address) -> bool {
    let shown = opened(page, address).unwrap_or_default();
    js_trim(&shown.text().replace(HOLD, "")).is_empty()
}

pub(crate) fn with_held_lines(text: &RichText) -> RichText {
    let mut held = text.clone();
    let blank: Vec<Range<usize>> = text
        .lines()
        .map(|(range, _)| range)
        .filter(|range| js_trim(&text.text()[range.clone()]).is_empty())
        .collect();
    for range in blank.into_iter().rev() {
        held.replace(range, HOLD, &Style::default());
    }
    held
}

fn hold(resume: &mut Resume, address: &Address) {
    if !is_printed_empty(resume, address) || matches!(address, Address::Link(_)) {
        return;
    }
    if is_rich(resume, address) {
        write_rich(resume, address, &with_held_lines(&RichText::default()));
    } else {
        write_line(resume, address, HOLD);
    }
}

/// The résumé as the page draws it while a person edits there. An empty line
/// of the text in use keeps its height, and a text that becomes empty keeps its
/// place. The empty texts that show a placeholder have a line too. For the
/// screen only: never save it.
pub fn on_page(resume: &Resume, held: &[Address], open: Option<(&Address, &RichText)>) -> Resume {
    let mut page = resume.clone();
    for address in held {
        hold(&mut page, address);
    }
    if let Some((address, text)) = open {
        if is_rich(&page, address) {
            write_rich(&mut page, address, &with_held_lines(text));
        } else {
            // An emptied name never reaches the document, and shows as empty.
            write_line(&mut page, address, text.text());
            hold(&mut page, address);
        }
    }
    hold(&mut page, &Address::Name);
    hold(&mut page, &Address::Header("jobTitle"));
    for section in &mut page.sections {
        let Some(kind) = section.kind() else {
            continue;
        };
        if kind == SectionKind::Custom && js_trim(&section.title).is_empty() {
            section.title = HOLD.into();
        }
        if section.is_body() || kind.is_grid() {
            continue;
        }
        let title = item_keys(kind).title;
        for entry in &mut section.entries {
            if js_trim(entry.fields.plain(title)).is_empty() && prints(entry, kind) {
                entry.fields.set_plain(title, HOLD);
            }
        }
    }
    page
}

/// The one place where two versions of a text differ. The page shows the older
/// one until its new layout is there.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shift {
    start: usize,
    old_end: usize,
    new_end: usize,
}

impl Shift {
    /// `caret` is the caret in the new text. What was just typed stands before
    /// it, which tells one of two same letters from the other.
    pub fn between(old: &str, new: &str, caret: usize) -> Self {
        let room = old.len().min(new.len());
        let shared = |pairs: &mut dyn Iterator<Item = (char, char)>, most: usize| {
            let mut size = 0;
            for (one, other) in pairs {
                if one != other || size + one.len_utf8() > most {
                    break;
                }
                size += one.len_utf8();
            }
            size
        };
        let after = new.len() - caret.min(new.len());
        let mut back = old.chars().rev().zip(new.chars().rev());
        let tail = shared(&mut back, room.min(after));
        let start = shared(&mut old.chars().zip(new.chars()), room - tail);
        let mut back = old.chars().rev().zip(new.chars().rev());
        let tail = shared(&mut back, room - start);
        Self {
            start,
            old_end: old.len() - tail,
            new_end: new.len() - tail,
        }
    }

    /// The place in the new text of a place in the old one.
    pub fn to_new(&self, old: usize) -> usize {
        if old >= self.old_end {
            old - self.old_end + self.new_end
        } else if old <= self.start {
            old
        } else {
            old.min(self.new_end)
        }
    }

    /// The same for the start of a line: what was typed there stands after it.
    pub fn to_new_start(&self, old: usize) -> usize {
        if old <= self.start {
            old
        } else {
            self.to_new(old)
        }
    }

    pub fn to_old(&self, new: usize) -> usize {
        // After an erased part, the caret stands where that part began.
        if new <= self.start {
            new
        } else if new >= self.new_end {
            new - self.new_end + self.old_end
        } else {
            new.min(self.old_end)
        }
    }
}

/// A printed line of a text, or the part of it that one format covers.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TextLine {
    pub left: f32,
    pub right: f32,
    pub top: f32,
    pub bottom: f32,
}

fn outside(value: f32, from: f32, to: f32) -> f32 {
    (from - value).max(value - to).max(0.0)
}

/// Whether two lines stand side by side, also in letters of another size.
fn is_same_row(one: &TextLine, other: &TextLine) -> bool {
    let shared = one.bottom.min(other.bottom) - one.top.max(other.top);
    let lower = (one.bottom - one.top).min(other.bottom - other.top);
    shared > lower / 2.0
}

/// The line that a click beside the texts goes to. The row at the height of
/// the click wins, or else the closest row above or below. In that row, the
/// text with the smallest distance to the side wins.
pub fn nearest(at: (f32, f32), lines: &[TextLine]) -> Option<usize> {
    let aside = |line: &TextLine| outside(at.0, line.left, line.right);
    let away = |line: &TextLine| outside(at.1, line.top, line.bottom);
    // Tight lines overlap a little, so the closer middle decides between two.
    let middle = |line: &TextLine| (at.1 - f32::midpoint(line.top, line.bottom)).abs();
    let closest = lines.iter().min_by(|one, other| {
        away(one)
            .total_cmp(&away(other))
            .then(middle(one).total_cmp(&middle(other)))
            .then(aside(one).total_cmp(&aside(other)))
    })?;
    let row = lines
        .iter()
        .enumerate()
        .filter(|(_, line)| is_same_row(closest, line));
    row.min_by(|(_, one), (_, other)| aside(one).total_cmp(&aside(other)))
        .map(|(index, _)| index)
}

/// The place of the text that a key goes to among the texts of a block, or
/// nothing for another key. The first and the last one stop it.
pub fn block_stop(key: &str, count: usize, current: usize) -> Option<usize> {
    let last = count.saturating_sub(1);
    match key {
        "home" => Some(0),
        "end" => Some(last),
        "left" | "up" => Some(current.saturating_sub(1)),
        "right" | "down" => Some(last.min(current + 1)),
        _ => None,
    }
}
