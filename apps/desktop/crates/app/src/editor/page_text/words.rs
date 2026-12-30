//! The names of the texts on the page, in the words of the side panel, so one
//! field has one name. The rest is `editor.pageText` of the web's `en.json`.

use lanjut_core::model::Resume;
use lanjut_core::page_text::{Address, kind_of, read_line, subject};
use lanjut_core::registry::SectionKind;
use lanjut_core::spot::{Part, Place};

use crate::copy::editor::{self as copy, dates, personal};

pub const FULL_NAME: &str = "Full name";
pub const SHOWN_TEXT: &str = "Text on the page";
pub const ADD_LINK: &str = "Add link";
pub const MOVE_HINT: &str =
    "Use the arrow keys to move between the texts of this part. Press Enter to edit.";
const SUMMARY: &str = "Summary";
const CUSTOM: &str = "Custom section";
const SECTION_TITLE: &str = "Title of custom section";

/// What a text is, such as "Company".
pub fn kind(resume: &Resume, part: Part, address: &Address) -> String {
    let key = match address {
        Address::Name => return FULL_NAME.into(),
        Address::SectionTitle(_) => return SECTION_TITLE.into(),
        Address::Header("city") => return "Location".into(),
        Address::Header("email") => return "Email address".into(),
        Address::Header(key) => return personal::field(key).0.into(),
        Address::Link(id) => {
            let link = crate::field::link_of(resume, id);
            let platform = link.and_then(|link| lanjut_core::links::platform_of(link.platform));
            return platform.map_or_else(
                || copy::rich::LINK.into(),
                |platform| personal::platform(platform.id, platform.label).into(),
            );
        }
        Address::Entry { key, .. } => *key,
    };
    match part {
        Part::Start => dates::START.into(),
        Part::End => dates::END.into(),
        Part::Level => copy::PROFICIENCY.into(),
        _ => {
            let kind = kind_of(resume, address);
            kind.map_or("", |kind| copy::field(kind, key).0).into()
        }
    }
}

/// What a text is and what it belongs to, such as "Company, Senior Engineer".
pub fn label(resume: &Resume, part: Part, address: &Address) -> String {
    let subject = subject(resume, address);
    if part != Part::Body {
        let kind = kind(resume, part, address);
        if subject.is_empty() {
            return kind;
        }
        return format!("{kind}, {subject}");
    }
    let Address::Entry { section, key, .. } = address else {
        return String::new();
    };
    let name = match (kind_of(resume, address), *key) {
        (Some(SectionKind::Summary), _) => return SUMMARY.into(),
        (Some(SectionKind::Custom), "body") => {
            let title = resume.sections.iter().find(|other| other.id == *section);
            let title = title.map_or("", |section| section.title.trim());
            return if title.is_empty() { CUSTOM } else { title }.into();
        }
        (_, "details") => "Details",
        _ => "Description",
    };
    if subject.is_empty() {
        return name.into();
    }
    format!("{name}, {subject}")
}

/// A name with what it is now, such as "Start date: Mar 2022".
pub fn value(label: &str, value: &str) -> String {
    format!("{label}: {value}")
}

/// Whether the entry of a date has one of its two dates.
pub fn has_date(resume: &Resume, address: &Address) -> bool {
    let Address::Entry { section, entry, .. } = address else {
        return false;
    };
    ["startDate", "endDate"].into_iter().any(|key| {
        let date = Address::Entry {
            section: section.clone(),
            entry: entry.clone(),
            key,
        };
        read_line(resume, &date).is_some_and(|date| !date.trim().is_empty())
    })
}

/// The words of the control that adds what an entry does not have.
pub fn add(resume: &Resume, place: &Place, address: &Address) -> String {
    match place.part {
        Part::Level => "Add level",
        _ if !has_date(resume, address) => "Add date",
        Part::End => "Add end date",
        _ => "Add start date",
    }
    .into()
}

#[cfg(test)]
mod tests {
    use lanjut_core::layout::pages_to_edit;
    use lanjut_core::model::sample;
    use lanjut_core::page_text::address_of;
    use lanjut_core::templates::Template;

    use super::*;

    #[test]
    fn every_text_of_a_page_has_a_name() {
        let resume = sample("en", "Sample");
        let pages = pages_to_edit(&resume, Template::ALL[0]);
        let names: Vec<_> = pages
            .iter()
            .flat_map(|page| &page.spots)
            .map(|spot| {
                let address = address_of(&resume, &spot.place).unwrap();
                (
                    kind(&resume, spot.place.part, &address),
                    label(&resume, spot.place.part, &address),
                )
            })
            .collect();
        assert!(
            names.iter().all(|(kind, label)| {
                !label.is_empty()
                    && (label.contains(kind.as_str())
                        || label.contains("Desc")
                        || label == "Summary"
                        || label.contains("Details"))
            }),
            "{names:?}"
        );
        assert_eq!(names[0].0, FULL_NAME);
    }
}
