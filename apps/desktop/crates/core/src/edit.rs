//! The changes that the editor makes to a résumé, apart from its text fields.

use serde_json::Value;

use crate::links::{MAX_LINKS, new_link};
use crate::model::{Entry, Resume, Section};
use crate::registry::SectionKind;
use crate::sections::sort_by_date;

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

/// Adds an empty entry and gives its id. It comes first, and in a custom
/// section last.
pub fn add_entry(resume: &mut Resume, section_id: &str) -> Option<String> {
    let section = resume.section_mut(section_id)?;
    let entry = Entry::empty(section.entry_fields());
    let id = entry.id.clone();
    if section.kind() == Some(SectionKind::Custom) {
        section.entries.push(entry);
    } else {
        section.entries.insert(0, entry);
        sort_by_date(section);
    }
    Some(id)
}

pub fn remove_entry(resume: &mut Resume, section_id: &str, entry_id: &str) {
    if let Some(section) = resume.section_mut(section_id) {
        section.entries.retain(|entry| entry.id != entry_id);
    }
}

/// Changes one entry. The form shows a dated section by date, and an edit in
/// it saves that order, as in the web app.
fn change_entry(resume: &mut Resume, ids: (&str, &str), change: impl FnOnce(&mut Entry)) {
    let Some(section) = resume.section_mut(ids.0) else {
        return;
    };
    if let Some(entry) = section.entries.iter_mut().find(|entry| entry.id == ids.1) {
        change(entry);
        sort_by_date(section);
    }
}

pub fn set_plain(resume: &mut Resume, ids: (&str, &str), key: &str, value: &str) {
    change_entry(resume, ids, |entry| entry.fields.set_plain(key, value));
}

pub fn set_rich(resume: &mut Resume, ids: (&str, &str), key: &str, doc: Value) {
    change_entry(resume, ids, |entry| entry.fields.set_rich(key, doc));
}

/// Edits rich text through its Markdown.
pub fn set_markdown(resume: &mut Resume, ids: (&str, &str), key: &str, text: &str) {
    change_entry(resume, ids, |entry| {
        let next = crate::markdown::edit_markdown(entry.fields.rich(key), text);
        entry.fields.set_rich(key, next);
    });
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
    fn a_new_entry_comes_first_and_in_a_custom_section_last() {
        let mut resume = sample("en", "Mine");
        let custom = add_custom_section(&mut resume, true, "More");
        for section in resume.sections.clone() {
            if section.is_body() {
                continue;
            }
            add_entry(&mut resume, &section.id);
            let id = add_entry(&mut resume, &section.id).unwrap();
            let entries = &resume.section_mut(&section.id).unwrap().entries;
            let at = entries.iter().position(|entry| entry.id == id).unwrap();
            let last = entries.len() - 1;
            assert_eq!(at, if section.id == custom { last } else { 0 });
        }
    }

    #[test]
    fn an_edit_puts_the_dated_entries_in_order() {
        let mut resume = sample("en", "Mine");
        let jobs = resume.sections.iter_mut();
        let jobs = jobs
            .into_iter()
            .find(|section| section.type_id == "experience");
        let jobs = jobs.unwrap();
        jobs.entries.reverse();
        let section = jobs.id.clone();
        let ids: Vec<_> = jobs.entries.iter().map(|entry| entry.id.clone()).collect();
        assert!(ids.len() > 1);
        set_plain(&mut resume, (&section, &ids[0]), "title", "Lead");
        let order = |resume: &mut Resume| -> Vec<_> {
            let entries = &resume.section_mut(&section).unwrap().entries;
            entries.iter().map(|entry| entry.id.clone()).collect()
        };
        let newest: Vec<_> = ids.iter().rev().cloned().collect();
        assert_eq!(order(&mut resume), newest);
        set_plain(&mut resume, (&section, &ids[0]), "startDate", "Dec 2090");
        set_plain(&mut resume, (&section, &ids[0]), "endDate", "Present");
        assert_eq!(order(&mut resume)[0], ids[0]);
    }

    #[test]
    fn an_entry_goes_before_the_ones_with_the_same_dates_only_when_it_is_placed() {
        let mut resume = sample("en", "Mine");
        let jobs = resume.sections.iter();
        let mut jobs = jobs.filter(|section| section.type_id == "experience");
        let jobs = jobs.next().unwrap().clone();
        let ids: Vec<_> = jobs.entries.iter().map(|entry| entry.id.clone()).collect();
        for id in &ids {
            set_plain(&mut resume, (&jobs.id, id), "startDate", "Jan 2020");
            set_plain(&mut resume, (&jobs.id, id), "endDate", "Jan 2021");
        }
        let order = |resume: &mut Resume| -> Vec<_> {
            let entries = &resume.section_mut(&jobs.id).unwrap().entries;
            entries.iter().map(|entry| entry.id.clone()).collect()
        };
        let before = order(&mut resume);
        let last = before.last().unwrap().clone();
        set_plain(&mut resume, (&jobs.id, &last), "title", "Lead");
        assert_eq!(order(&mut resume), before);
        crate::sections::place_by_date(&mut resume, &jobs.id, &last);
        assert_eq!(order(&mut resume)[0], last);
    }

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
