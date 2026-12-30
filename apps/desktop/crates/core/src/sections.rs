//! The order of the sections and the two layouts of a custom section, from
//! `schema-registry.ts` and `custom-section.ts` of `packages/resume`.

use serde_json::{Value, json};

use crate::dates::by_recency;
use crate::model::{Entry, Resume, Section, empty_rich};
use crate::registry::{CANONICAL_ORDER, SectionKind};
use crate::text::{join_present, js_trim};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Order {
    ExperienceFirst,
    SkillsFirst,
}

impl Order {
    pub const ALL: [Self; 2] = [Self::ExperienceFirst, Self::SkillsFirst];

    fn place(self, section: &Section) -> usize {
        let last = CANONICAL_ORDER.len();
        let Some(kind) = section.kind() else {
            return last;
        };
        let place = CANONICAL_ORDER
            .iter()
            .position(|known| *known == kind)
            .unwrap_or(last);
        match (self, kind) {
            (Self::ExperienceFirst, _) | (Self::SkillsFirst, SectionKind::Summary) => place,
            (Self::SkillsFirst, SectionKind::Skills) => 1,
            // Skills went before the sections that it followed.
            (Self::SkillsFirst, _) if place < 7 => place + 1,
            (Self::SkillsFirst, _) => place,
        }
    }

    pub fn apply(self, resume: &mut Resume) {
        resume.sections.sort_by_key(|section| self.place(section));
    }

    /// The order that the sections follow now, or none after a drag.
    pub fn of(resume: &Resume) -> Option<Self> {
        Self::ALL.into_iter().find(|order| {
            resume
                .sections
                .iter()
                .filter(|section| is_movable(section))
                .is_sorted_by_key(|section| order.place(section))
        })
    }
}

/// The Summary stays below the header. Every other section can move.
pub fn is_movable(section: &Section) -> bool {
    section.kind() != Some(SectionKind::Summary)
}

/// Puts a section in the place of another one, as a drop does.
pub fn move_to(resume: &mut Resume, id: &str, target: &str) {
    let place = |id: &str| {
        let found = resume.sections.iter().position(|section| section.id == id);
        found.filter(|at| is_movable(&resume.sections[*at]))
    };
    if let (Some(from), Some(to)) = (place(id), place(target)) {
        let section = resume.sections.remove(from);
        resume.sections.insert(to, section);
    }
}

/// Puts an entry in the place of another one of the same section.
pub fn move_entry(resume: &mut Resume, section: &str, id: &str, target: &str) {
    let Some(section) = resume.section_mut(section) else {
        return;
    };
    let place = |id: &str| section.entries.iter().position(|entry| entry.id == id);
    if let (Some(from), Some(to)) = (place(id), place(target)) {
        let entry = section.entries.remove(from);
        section.entries.insert(to, entry);
    }
}

fn dates(entry: &Entry) -> (&str, &str) {
    (
        entry.fields.plain("startDate"),
        entry.fields.plain("endDate"),
    )
}

/// Moves an entry to its place after its dates changed. It goes before the
/// entries with the same dates, as in the web app.
pub fn place_by_date(resume: &mut Resume, section: &str, id: &str) {
    let Some(section) = resume.section_mut(section) else {
        return;
    };
    let Some(from) = section.entries.iter().position(|entry| entry.id == id) else {
        return;
    };
    if section.kind() != Some(SectionKind::Custom) {
        let entry = section.entries.remove(from);
        section.entries.insert(0, entry);
        sort_by_date(section);
    }
}

/// Puts the entries of a dated section in the order that the page prints them.
/// A custom section keeps the order that its person gave it.
pub fn sort_by_date(section: &mut Section) {
    let dated = section.kind() != Some(SectionKind::Custom)
        && section
            .entry_fields()
            .iter()
            .any(|field| field.key == "startDate");
    if dated {
        section
            .entries
            .sort_by(|a, b| by_recency(dates(a), dates(b)));
    }
}

fn text_of(node: &Value) -> String {
    let own = node.get("text").and_then(Value::as_str).unwrap_or("");
    let children = node.get("content").and_then(Value::as_array);
    children
        .into_iter()
        .flatten()
        .fold(own.to_owned(), |text, child| text + &text_of(child))
}

/// The bold title of an entry, then what else it says about itself.
fn heading(entry: &Entry) -> Option<Value> {
    let field = |key: &str| js_trim(entry.fields.plain(key));
    let title = field("title");
    let dates = join_present(&[field("startDate"), field("endDate")], " - ");
    let meta = join_present(&[field("subtitle"), &dates], ", ");
    let mut runs = Vec::new();
    if !title.is_empty() {
        runs.push(json!({ "type": "text", "text": title, "marks": [{ "type": "bold" }] }));
    }
    if !meta.is_empty() {
        let text = if title.is_empty() {
            meta
        } else {
            format!(" {meta}")
        };
        runs.push(json!({ "type": "text", "text": text }));
    }
    (!runs.is_empty()).then(|| json!({ "type": "paragraph", "content": runs }))
}

/// Turns a custom section into a list of entries, or into one text. The words
/// stay, but a text holds no fields.
pub fn set_variant(resume: &mut Resume, id: &str, list: bool) {
    let Some(section) = resume.section_mut(id) else {
        return;
    };
    if section.kind() != Some(SectionKind::Custom) || section.is_list_variant() == list {
        return;
    }
    let old = std::mem::take(&mut section.entries);
    section.variant = Some(if list { "list" } else { "rich" }.into());
    let mut entry = Entry::empty(section.entry_fields());
    if list {
        let body = old.first().and_then(|entry| entry.fields.rich("body"));
        let body = body.cloned().unwrap_or_else(empty_rich);
        entry.fields.set_rich("description", body);
    } else {
        let mut blocks = Vec::new();
        for entry in &old {
            blocks.extend(heading(entry));
            let description = entry.fields.rich("description");
            let content = description.and_then(|doc| doc.get("content")?.as_array());
            let filled = |block: &&Value| !js_trim(&text_of(block)).is_empty();
            blocks.extend(content.into_iter().flatten().filter(filled).cloned());
        }
        if !blocks.is_empty() {
            entry
                .fields
                .set_rich("body", json!({ "type": "doc", "content": blocks }));
        }
    }
    section.entries = vec![entry];
}
