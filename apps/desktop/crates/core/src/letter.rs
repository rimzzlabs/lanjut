//! A cover letter: its own document, with the content only. It belongs to one
//! résumé and prints with the header and the look of that résumé. It mirrors
//! `packages/resume/src/letter/letter.ts`.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::application::Application;
use crate::model::{Extra, new_id, now_iso};
use crate::store::Problem;
use crate::text::js_trim;

/// The shape version of a letter. It is not the one of the résumé.
pub const LETTER_VERSION: u64 = 1;

/// Who the letter goes to. Every part is empty when it is not set.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Recipient {
    pub name: String,
    pub role: String,
    pub company: String,
    /// A street address, or only a city, on one line.
    pub address: String,
    #[serde(flatten)]
    pub extra: Extra,
}

/// The texts that are options are the person's own words. While one is not
/// there, Lanjut writes it in the language of the résumé. An empty text is the
/// person's own choice too, and it stays empty.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Letter {
    pub id: String,
    pub schema_version: u64,
    pub resume_id: String,
    /// What the person calls it, or empty. It never prints.
    pub title: String,
    /// The day on the letter as `YYYY-MM-DD`, or empty.
    pub date: String,
    pub recipient: Recipient,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subject: Option<String>,
    /// The role in the subject line that Lanjut writes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subject_role: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub greeting: Option<String>,
    /// Rich text. While it is not there, the letter shows the template.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub body: Option<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub closing: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub signature: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub revision: Option<u64>,
    pub created_at: String,
    pub updated_at: String,
    #[serde(flatten)]
    pub extra: Extra,
}

impl Letter {
    /// A new letter. It holds only what is true: the company and the role that
    /// the tracker knows. It has no body of its own, so it shows the template.
    pub fn new(resume_id: &str, date: &str, job: Option<&Application>) -> Self {
        let now = now_iso();
        let role = job.map_or("", |job| js_trim(&job.role));
        Self {
            id: new_id(),
            schema_version: LETTER_VERSION,
            resume_id: resume_id.into(),
            title: String::new(),
            date: date.into(),
            recipient: Recipient {
                company: job.map_or("", |job| js_trim(&job.company)).into(),
                ..Recipient::default()
            },
            subject: None,
            subject_role: (!role.is_empty()).then(|| role.into()),
            greeting: None,
            body: None,
            closing: None,
            signature: None,
            revision: None,
            created_at: now.clone(),
            updated_at: now,
            extra: Extra::default(),
        }
    }

    /// What the person calls it, else its company. Nothing when it has neither.
    pub fn name(&self) -> Option<&str> {
        let names = [&self.title, &self.recipient.company];
        let mut names = names.into_iter().map(|name| js_trim(name));
        names.find(|name| !name.is_empty())
    }

    /// A copy with an id of its own and all of the text.
    pub fn duplicate(&self, title: &str) -> Self {
        let now = now_iso();
        Self {
            id: new_id(),
            title: title.into(),
            revision: None,
            created_at: now.clone(),
            updated_at: now,
            ..self.clone()
        }
    }

    /// A copy for another company. The body, the closing, and the signature
    /// stay. Everything that can name the old job goes: the name of the letter,
    /// the recipient, the subject, and the greeting.
    pub fn duplicate_for_company(&self, date: &str) -> Self {
        Self {
            date: date.into(),
            recipient: Recipient::default(),
            subject: None,
            subject_role: None,
            greeting: None,
            ..self.duplicate("")
        }
    }
}

/// The day on this computer, as a letter stores it. It is not the one of UTC.
pub fn today() -> String {
    jiff::ZonedDateTime::now().strftime("%Y-%m-%d").to_string()
}

/// Reads a stored letter, and refuses one of another schema version.
pub fn parse_letter(text: &str) -> Result<Letter, Problem> {
    let unreadable = |error: serde_json::Error| Problem::Unreadable(error.to_string());
    let value: Value = serde_json::from_str(text).map_err(unreadable)?;
    match value.get("schemaVersion").and_then(Value::as_u64) {
        Some(LETTER_VERSION) => serde_json::from_value(value).map_err(unreadable),
        Some(version) if version > LETTER_VERSION => Err(Problem::Newer(version)),
        _ => Err(Problem::Unreadable("no schemaVersion".into())),
    }
}

/// Whether a text is a real day, written as `YYYY-MM-DD`.
pub fn is_day(text: &str) -> bool {
    let bytes = text.as_bytes();
    let is_shaped = bytes.len() == 10
        && bytes.iter().enumerate().all(|(at, byte)| match at {
            4 | 7 => *byte == b'-',
            _ => byte.is_ascii_digit(),
        });
    if !is_shaped {
        return false;
    }
    let number = |digits: &[u8]| {
        digits
            .iter()
            .fold(0_u32, |sum, digit| sum * 10 + u32::from(digit - b'0'))
    };
    let (year, month, day) = (
        number(&bytes[..4]),
        number(&bytes[5..7]),
        number(&bytes[8..]),
    );
    let is_leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let last = match month {
        2 if is_leap => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        1..=12 => 31,
        _ => 0,
    };
    (1..=last).contains(&day)
}
