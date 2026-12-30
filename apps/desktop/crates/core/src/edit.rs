//! The changes that the editor makes to a résumé, apart from its text fields.

use serde_json::Value;

use crate::links::{MAX_LINKS, new_link};
use crate::model::{Entry, Resume, Section};
use crate::registry::SectionKind;

fn is_summary(section: &Section) -> bool {
    section.kind() == Some(SectionKind::Summary)
}

/// Moves a section one place up or down among the sections that can move. The
/// Summary stays below the header. Entries and their content do not change.
pub fn move_section(resume: &mut Resume, id: &str, up: bool) {
    let movable: Vec<_> = (0..resume.sections.len())
        .filter(|index| !is_summary(&resume.sections[*index]))
        .collect();
    let Some(at) = movable
        .iter()
        .position(|index| resume.sections[*index].id == id)
    else {
        return;
    };
    let target = if up { at.checked_sub(1) } else { Some(at + 1) };
    if let Some(other) = target.and_then(|target| movable.get(target)) {
        resume.sections.swap(movable[at], *other);
    }
}

pub fn set_hidden(resume: &mut Resume, id: &str, hidden: bool) {
    if let Some(section) = resume.section_mut(id) {
        section.hidden = Some(hidden);
    }
}

/// Adds an empty entry, first for dated work and last for the rest, and gives
/// its id.
pub fn add_entry(resume: &mut Resume, section_id: &str) -> Option<String> {
    let section = resume.section_mut(section_id)?;
    let entry = Entry::empty(section.entry_fields());
    let id = entry.id.clone();
    let keeps_order = matches!(
        section.kind(),
        Some(SectionKind::Custom | SectionKind::Certifications)
    ) || section.kind().is_some_and(SectionKind::is_grid);
    if keeps_order {
        section.entries.push(entry);
    } else {
        section.entries.insert(0, entry);
    }
    Some(id)
}

pub fn remove_entry(resume: &mut Resume, section_id: &str, entry_id: &str) {
    if let Some(section) = resume.section_mut(section_id) {
        section.entries.retain(|entry| entry.id != entry_id);
    }
}

fn entry_mut<'a>(
    resume: &'a mut Resume,
    section_id: &str,
    entry_id: &str,
) -> Option<&'a mut Entry> {
    let section = resume.section_mut(section_id)?;
    section
        .entries
        .iter_mut()
        .find(|entry| entry.id == entry_id)
}

pub fn set_plain(resume: &mut Resume, ids: (&str, &str), key: &str, value: &str) {
    if let Some(entry) = entry_mut(resume, ids.0, ids.1) {
        entry.fields.set_plain(key, value);
    }
}

pub fn set_rich(resume: &mut Resume, ids: (&str, &str), key: &str, doc: Value) {
    if let Some(entry) = entry_mut(resume, ids.0, ids.1) {
        entry.fields.set_rich(key, doc);
    }
}

/// Edits rich text through its Markdown.
pub fn set_markdown(resume: &mut Resume, ids: (&str, &str), key: &str, text: &str) {
    if let Some(entry) = entry_mut(resume, ids.0, ids.1) {
        let next = crate::markdown::edit_markdown(entry.fields.rich(key), text);
        entry.fields.set_rich(key, next);
    }
}

/// Gives a section with one body its entry, when a file came without one.
pub fn ensure_body(resume: &mut Resume, section_id: &str) {
    if let Some(section) = resume.section_mut(section_id)
        && section.is_body()
        && section.entries.is_empty()
    {
        section.entries.push(Entry::empty(section.entry_fields()));
    }
}

pub fn add_custom_section(resume: &mut Resume, list: bool, title: &str) -> String {
    let section = Section::custom(list, title);
    let id = section.id.clone();
    resume.sections.push(section);
    id
}

/// Removes a custom section. The core sections can only be hidden.
pub fn remove_custom_section(resume: &mut Resume, id: &str) {
    resume
        .sections
        .retain(|section| section.id != id || section.kind() != Some(SectionKind::Custom));
}

/// Adds a link of the platform that a résumé most often misses.
pub fn add_next_link(resume: &mut Resume) {
    let links = crate::links::editable_links(&resume.header);
    let has = |id: &str| links.iter().any(|link| link.platform == id);
    let platform = if !has("linkedin") {
        "linkedin"
    } else if !has("website") {
        "website"
    } else {
        "other"
    };
    add_link(resume, platform);
}

pub fn add_link(resume: &mut Resume, platform: &str) {
    let links = resume.header.links.get_or_insert_default();
    if links.len() < MAX_LINKS {
        links.push(new_link(platform, ""));
    }
}

fn link_has_id(link: &Value, id: &str) -> bool {
    link.get("id").and_then(Value::as_str) == Some(id)
}

/// Sets `platform` or `url` of a link.
pub fn set_link(resume: &mut Resume, id: &str, key: &str, value: &str) {
    let links = resume.header.links.iter_mut().flatten();
    for link in links.filter(|link| link_has_id(link, id)) {
        link[key] = value.into();
    }
}

pub fn remove_link(resume: &mut Resume, id: &str) {
    if let Some(links) = &mut resume.header.links {
        links.retain(|link| !link_has_id(link, id));
    }
    // No label waits for a link that is gone.
    crate::styling::set_label(resume, id, "");
}

/// A new résumé with the header and the summary of the profile. An empty
/// profile changes nothing, so a sample keeps its own.
pub fn apply_profile(resume: &mut Resume, profile: &crate::backup::Profile) {
    if profile.is_empty() {
        return;
    }
    resume.header = profile.header.clone();
    for section in &mut resume.sections {
        if section.kind() == Some(crate::registry::SectionKind::Summary) {
            let mut entry = crate::model::Entry::empty(section.entry_fields());
            entry.fields.set_rich("body", profile.summary.clone());
            section.entries = vec![entry];
        }
    }
}
/// Puts what a file says in the open résumé: its header and its sections. The
/// look, the language, and the name stay.
pub fn replace_content(open: &mut Resume, imported: &Resume) {
    open.header.clone_from(&imported.header);
    open.sections.clone_from(&imported.sections);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::sample;

    #[test]
    fn an_import_in_place_brings_only_the_words() {
        let mut open = sample("en", "Mine");
        open.template_id = "ketat".into();
        open.colors = Some(serde_json::json!({ "name": "#123456" }));
        open.font = Some("lora".into());
        let imported = sample("de", "File");
        let before = open.clone();
        replace_content(&mut open, &imported);
        assert_eq!(open.header, imported.header);
        assert_eq!(open.sections, imported.sections);
        open.header = before.header.clone();
        open.sections.clone_from(&before.sections);
        assert_eq!(open, before);
    }
}
