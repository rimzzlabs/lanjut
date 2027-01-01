//! The text of the résumé that one input edits.

pub mod phone;

use lanjut_core::links::{self, Link};
use lanjut_core::model::{Entry, Resume};
use lanjut_core::registry::FieldKind;
use lanjut_core::styling::{self, Hex};
use lanjut_core::text::join_present;
use lanjut_core::{edit, markdown};
use serde_json::Value;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Field {
    Header(&'static str),
    LinkUrl(String),
    /// What shows in place of an address: `email` or the id of a link.
    ContactLabel(String),
    /// The color of a part, as a person types it.
    Color(&'static str),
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

/// The fields that show `https://` before them, so nobody types it.
pub fn is_url(key: &str) -> bool {
    matches!(key, "website" | "url")
}

fn without_scheme(address: &str) -> &str {
    ["https://", "http://"]
        .into_iter()
        .find_map(|scheme| {
            let start = address.get(..scheme.len())?;
            start
                .eq_ignore_ascii_case(scheme)
                .then(|| &address[scheme.len()..])
        })
        .unwrap_or(address)
}

pub fn link_of(resume: &Resume, id: &str) -> Option<Link> {
    links::editable_links(&resume.header)
        .into_iter()
        .find(|link| link.id == id)
}

/// A phone number as the web app stores it: a "+" and digits. A number with no
/// "+" gets one, because every number holds its country code.
fn digits(text: &str) -> String {
    let number: String = text.chars().filter(char::is_ascii_digit).collect();
    if number.is_empty() && !text.contains('+') {
        return number;
    }
    format!("+{number}")
}

impl Field {
    /// The text to edit, or nothing when the résumé no longer has this field.
    pub fn read(&self, resume: &Resume) -> Option<String> {
        match self {
            Self::Header("city") => Some(join_present(
                &[
                    resume.header.fields.plain("city"),
                    resume.header.fields.plain("province"),
                ],
                ", ",
            )),
            Self::Header("phone") => Some(phone::shown(resume.header.fields.plain("phone"))),
            Self::Header(key) => Some(resume.header.fields.plain(key).into()),
            Self::LinkUrl(id) => {
                let link = link_of(resume, id)?;
                Some(links::handle(link.platform, &link.url).into())
            }
            Self::ContactLabel(key) => Some(styling::label_of(resume, key)),
            Self::Color(part) => Some(styling::color_of(resume, part).unwrap_or_default()),
            Self::Entry {
                section,
                entry,
                key,
                kind,
            } => {
                let fields = &entry_of(resume, section, entry)?.fields;
                Some(match kind {
                    FieldKind::Plain if is_url(key) => without_scheme(fields.plain(key)).into(),
                    FieldKind::Plain => fields.plain(key).into(),
                    FieldKind::Rich => markdown::to_markdown(fields.rich(key)),
                })
            }
        }
    }

    /// Whether the résumé still has what the field belongs to.
    pub fn is_in(&self, resume: &Resume) -> bool {
        match self {
            Self::Header(_) | Self::ContactLabel(_) | Self::Color(_) => true,
            Self::LinkUrl(id) => link_of(resume, id).is_some(),
            Self::Entry { section, entry, .. } => entry_of(resume, section, entry).is_some(),
        }
    }

    /// The document of a rich text field.
    pub fn doc<'a>(&self, resume: &'a Resume) -> Option<&'a Value> {
        let Self::Entry {
            section,
            entry,
            key,
            ..
        } = self
        else {
            return None;
        };
        entry_of(resume, section, entry)?.fields.rich(key)
    }

    pub fn write(&self, resume: &mut Resume, text: &str) {
        match self {
            Self::Header("phone") => resume.header.fields.set_plain("phone", &digits(text)),
            Self::Header(key) => {
                resume.header.fields.set_plain(key, text);
                // One field holds both, as in the web app.
                if *key == "city" {
                    resume.header.fields.set_plain("province", "");
                }
            }
            Self::LinkUrl(id) => {
                if let Some(link) = link_of(resume, id) {
                    let (platform, url) = links::typed(&link, text);
                    edit::set_link(resume, id, "platform", platform);
                    edit::set_link(resume, id, "url", &url);
                }
            }
            Self::ContactLabel(key) => styling::set_label(resume, key, text),
            // The last good color stays until this one is whole. An empty field
            // takes no color away: the swatch of the template does.
            Self::Color(part) => {
                if let Hex::Fine(hex) = styling::read_hex(part, text) {
                    styling::set_color(resume, part, Some(&hex));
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
        let stored = self.read(resume);
        if stored.as_deref() == Some(text) {
            return true;
        }
        // The field shows the number in its groups.
        if matches!(self, Self::Header("phone")) {
            return false;
        }
        let mut written = resume.clone();
        self.write(&mut written, text);
        self.read(&written) == stored
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lanjut_core::links::editable_links;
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
            (Field::Header("firstName"), "Ada"),
            (field("title", FieldKind::Plain), "Lead"),
            (field("description", FieldKind::Rich), "- **One**\n- Two"),
        ];
        for (field, text) in fields {
            field.write(&mut resume, text);
            assert_eq!(field.read(&resume).as_deref(), Some(text), "{field:?}");
        }
    }

    #[test]
    fn an_empty_color_field_keeps_the_color() {
        let mut resume = Resume::blank("Blank");
        let field = Field::Color("name");
        field.write(&mut resume, "#1d4ed8");
        for draft in ["", " ", "#", "#1d", "#ffffff", "blue"] {
            field.write(&mut resume, draft);
            assert_eq!(field.read(&resume).as_deref(), Some("#1d4ed8"), "{draft}");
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
        assert!(!field.is_in(&Resume::blank("Blank")));
    }

    #[test]
    fn a_phone_number_keeps_its_digits_and_one_plus() {
        assert_eq!(digits("+62 812-345 (678)"), "+62812345678");
        assert_eq!(digits("62a812"), "+62812");
        assert_eq!(digits("+"), "+");
        assert_eq!(digits("abc"), "");
    }
}
