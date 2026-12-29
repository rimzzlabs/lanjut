//! The text of the résumé that one input edits.

use lanjut_core::links::{detect_platform, editable_links, platform_of};
use lanjut_core::model::{Entry, Resume};
use lanjut_core::registry::FieldKind;
use lanjut_core::{edit, markdown};

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Field {
    Title,
    Header(&'static str),
    LinkUrl(String),
    SectionTitle(String),
    Entry {
        section: String,
        entry: String,
        key: &'static str,
        kind: FieldKind,
    },
}

fn entry_of<'a>(resume: &'a Resume, section: &str, entry: &str) -> Option<&'a Entry> {
    resume
        .sections
        .iter()
        .find(|candidate| candidate.id == section)?
        .entries
        .iter()
        .find(|candidate| candidate.id == entry)
}

impl Field {
    /// The text to edit, or nothing when the résumé no longer has this field.
    pub fn read(&self, resume: &Resume) -> Option<String> {
        match self {
            Self::Title => Some(resume.title.clone()),
            Self::Header(key) => Some(resume.header.fields.plain(key).into()),
            Self::LinkUrl(id) => editable_links(&resume.header)
                .into_iter()
                .find(|link| link.id == *id)
                .map(|link| link.url),
            Self::SectionTitle(id) => resume
                .sections
                .iter()
                .find(|section| section.id == *id)
                .map(|section| section.title.clone()),
            Self::Entry {
                section,
                entry,
                key,
                kind,
            } => {
                let fields = &entry_of(resume, section, entry)?.fields;
                Some(match kind {
                    FieldKind::Plain => fields.plain(key).into(),
                    FieldKind::Rich => markdown::to_markdown(fields.rich(key)),
                })
            }
        }
    }

    pub fn write(&self, resume: &mut Resume, text: &str) {
        match self {
            Self::Title => resume.title = text.into(),
            Self::Header(key) => resume.header.fields.set_plain(key, text),
            Self::LinkUrl(id) => {
                let current = editable_links(&resume.header)
                    .into_iter()
                    .find(|link| link.id == *id)
                    .and_then(|link| platform_of(link.platform))
                    .map_or("other", |platform| platform.id);
                edit::set_link(resume, id, "url", text);
                edit::set_link(resume, id, "platform", detect_platform(text, current));
            }
            Self::SectionTitle(id) => {
                if let Some(section) = resume.section_mut(id) {
                    section.title = text.into();
                }
            }
            Self::Entry {
                section,
                entry,
                key,
                kind,
            } => match kind {
                FieldKind::Plain => edit::set_plain(resume, (section, entry), key, text),
                FieldKind::Rich => edit::set_markdown(resume, (section, entry), key, text),
            },
        }
    }

    /// Whether `text` stands for what the résumé holds. Markdown has more than
    /// one way to write the same text, and the person's own way stays.
    pub fn agrees(&self, resume: &Resume, text: &str) -> bool {
        let mut written = resume.clone();
        self.write(&mut written, text);
        self.read(&written) == self.read(resume)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lanjut_core::model::sample;

    #[test]
    fn a_field_reads_back_what_it_writes() {
        let mut resume = sample("en", "Sample");
        let section = resume.sections[1].clone();
        let field = |key, kind| Field::Entry {
            section: section.id.clone(),
            entry: section.entries[0].id.clone(),
            key,
            kind,
        };
        let fields = [
            (Field::Title, "New name"),
            (Field::Header("firstName"), "Ada"),
            (Field::SectionTitle(section.id.clone()), "Work"),
            (field("title", FieldKind::Plain), "Lead"),
            (field("description", FieldKind::Rich), "- **One**\n- Two"),
        ];
        for (field, text) in fields {
            field.write(&mut resume, text);
            assert_eq!(field.read(&resume).as_deref(), Some(text), "{field:?}");
        }
    }

    #[test]
    fn a_link_takes_the_platform_of_its_address() {
        let mut resume = Resume::blank("Blank");
        edit::add_link(&mut resume, "website");
        let id = editable_links(&resume.header)[0].id.clone();
        Field::LinkUrl(id).write(&mut resume, "github.com/ada");
        assert_eq!(editable_links(&resume.header)[0].platform, "github");
    }

    #[test]
    fn unfinished_markdown_agrees_with_the_text_that_it_wrote() {
        let mut resume = sample("en", "Sample");
        let summary = resume.sections[0].clone();
        let field = Field::Entry {
            section: summary.id.clone(),
            entry: summary.entries[0].id.clone(),
            key: "body",
            kind: FieldKind::Rich,
        };
        let text = "One  \n\n- ";
        field.write(&mut resume, text);
        assert!(field.agrees(&resume, text));
        assert!(!field.agrees(&resume, "Another text"));
    }

    #[test]
    fn a_removed_entry_has_no_text() {
        let field = Field::Entry {
            section: "gone".into(),
            entry: "gone".into(),
            key: "title",
            kind: FieldKind::Plain,
        };
        assert_eq!(field.read(&Resume::blank("Blank")), None);
    }
}
