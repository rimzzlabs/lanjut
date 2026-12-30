//! The names of the texts on the page, in the words of the side panel, so one
//! field has one name. The rest is `editor.pageText` of the web's `en.json`.

use lanjut_core::model::Resume;
use lanjut_core::page_text::{Address, kind_of, read_line, subject};
use lanjut_core::registry::SectionKind;
use lanjut_core::spot::{Part, Place};
use lanjut_core::words::{self, fill};

use crate::copy::editor::{self as copy, dates, personal};
use crate::word::Word::{self, Key, Own};

pub const FULL_NAME: Word = Key("editor.pageText.fullName");
pub const SHOWN_TEXT: Word = Key("editor.pageText.shownText");
pub const ADD_LINK: Word = Key("editor.pageText.addLink");
pub const MOVE_HINT: Word = Key("editor.pageText.moveHint");
const SUMMARY: Word = Key("editor.pageText.summary");
const CUSTOM: Word = Key("editor.pageText.custom");
const SECTION_TITLE: Word = Key("editor.pageText.sectionTitle");

/// What a text is, such as "Company".
pub fn kind(resume: &Resume, part: Part, address: &Address) -> String {
    let key = match address {
        Address::Name => return FULL_NAME.into(),
        Address::SectionTitle(_) => return SECTION_TITLE.into(),
        Address::Letter(field) => return Key(field.label_key()).into(),
        Address::Header("city") => return Key("editor.personal.location").into(),
        Address::Header("email") => return personal::field("email").0.into(),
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
            kind.map_or(Own(""), |kind| copy::field(kind, key).0).into()
        }
    }
}

/// What a text is and what it belongs to, such as "Company, Senior Engineer".
pub fn label(resume: &Resume, part: Part, address: &Address) -> String {
    if let Address::Letter(field) = address {
        return Key(field.label_key()).into();
    }
    let subject = subject(resume, address);
    if part != Part::Body {
        let kind = kind(resume, part, address);
        if subject.is_empty() {
            return kind;
        }
        return fill(
            "editor.pageText.of",
            &[("label", &kind), ("subject", &subject)],
        );
    }
    let Address::Entry { section, key, .. } = address else {
        return String::new();
    };
    let name = match (kind_of(resume, address), *key) {
        (Some(SectionKind::Summary), _) => return SUMMARY.into(),
        (Some(SectionKind::Custom), "body") => {
            let title = resume.sections.iter().find(|other| other.id == *section);
            let title = title.map_or("", |section| section.title.trim());
            return if title.is_empty() {
                CUSTOM.text()
            } else {
                title
            }
            .into();
        }
        (_, "details") => ("editor.pageText.details", "editor.pageText.detailsOf"),
        _ => (
            "editor.pageText.description",
            "editor.pageText.descriptionOf",
        ),
    };
    if subject.is_empty() {
        return words::word(name.0).into();
    }
    fill(name.1, &[("subject", &subject)])
}

/// A name with what it is now, such as "Start date: Mar 2022".
pub fn value(label: &str, value: &str) -> String {
    fill(
        "editor.pageText.value",
        &[("label", &label), ("value", &value)],
    )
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
        Part::Level => Key("editor.pageText.addLevel"),
        _ if !has_date(resume, address) => Key("editor.pageText.addDate"),
        Part::End => Key("editor.pageText.addEndDate"),
        _ => Key("editor.pageText.addStartDate"),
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
        assert_eq!(names[0].0, FULL_NAME.text());
    }
}
