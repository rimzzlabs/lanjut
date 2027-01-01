//! What a cover letter says: the fixed words in the language of its résumé, the
//! template that a new letter shows, and the placeholders that are left in it.
//! It mirrors `packages/resume/src/letter`. The texts are in
//! `assets/letters.json`, which `scripts/generate-letter-fixtures.ts` writes
//! from the web code.

use std::cmp::{Ordering, Reverse};
use std::collections::BTreeMap;
use std::ops::Range;
use std::sync::LazyLock;

use serde::Deserialize;
use serde_json::{Value, json};

use crate::labels::labels;
use crate::letter::{Letter, is_day};
use crate::model::{Entry, Fields, Resume};
use crate::person_name::{PersonName, join_name};
use crate::readiness::{has_sample_line, is_sample_entry, own_header_value, plain};
use crate::registry::SectionKind;
use crate::rich::blocks_of;
use crate::rich_rows::plain_lines;
use crate::text::{is_js_space, join_present, js_trim};

/// The texts of one language. A name in braces is a slot.
#[derive(Deserialize)]
struct Texts {
    /// What the document is called, for its file name.
    document: String,
    greeting: String,
    closing: String,
    subject: String,
    /// What each paragraph is for. They show on the screen only.
    hints: Vec<String>,
    /// A long date of each month.
    months: Vec<String>,
    placeholders: BTreeMap<String, String>,
    opening: String,
    job: String,
    headline: String,
    proof: String,
    close: String,
}

static TEXTS: LazyLock<BTreeMap<String, Texts>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../assets/letters.json")).expect("the texts are JSON")
});

fn texts(language: &str) -> &'static Texts {
    TEXTS.get(language).unwrap_or_else(|| &TEXTS["en"])
}

/// Puts the values into the slots, in one pass: a value can hold braces too.
fn filled(text: &str, value: impl Fn(&str) -> String) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some((before, after)) = rest.split_once('{') {
        let Some((name, next)) = after.split_once('}') else {
            break;
        };
        out.push_str(before);
        out.push_str(&value(name));
        rest = next;
    }
    out + rest
}

/// What each paragraph of a letter can say, in the language of its résumé. The
/// page shows them, one under the other, where the body is empty.
pub fn hints(language: &str) -> &'static [String] {
    &texts(language).hints
}

/// The date as the letter prints it. Empty when the letter has none.
pub fn letter_date(language: &str, value: &str) -> String {
    if !is_day(value) {
        return String::new();
    }
    let number = |range: Range<usize>| value[range].parse::<usize>().unwrap_or(0);
    let (year, month, day) = (number(0..4), number(5..7), number(8..10));
    filled(&texts(language).months[month - 1], |name| match name {
        // French writes the first of a month as an ordinal.
        "day" if language == "fr" && day == 1 => "1er".into(),
        "day" => day.to_string(),
        // The year before the year 1 is 1 BC.
        _ => year.max(1).to_string(),
    })
}

/// The name as the header prints it, which is also how the person signs.
pub fn header_name(resume: &Resume) -> String {
    let fields = &resume.header.fields;
    let name = PersonName {
        first: plain(fields, "firstName").into(),
        last: plain(fields, "lastName").into(),
    };
    join_name(&name, labels(&resume.language).family_name_first)
}

/// The months of a stored date. No date, or "Present", is the newest.
fn month_count(value: &str) -> usize {
    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    let year = value.as_bytes().windows(4).find_map(|digits| {
        let digits = std::str::from_utf8(digits).ok()?;
        let is_year = digits.bytes().all(|digit| digit.is_ascii_digit());
        is_year.then(|| digits.parse::<usize>().ok())?
    });
    let month = MONTHS.iter().position(|name| value.starts_with(name));
    year.map_or(usize::MAX, |year| year * 12 + month.unwrap_or(0))
}

/// The order of the page: the last end first, then the last start.
fn by_newest(one: &Entry, two: &Entry) -> Ordering {
    let dates = |entry: &Entry| {
        ["endDate", "startDate"].map(|key| Reverse(month_count(plain(&entry.fields, key))))
    };
    dates(one).cmp(&dates(two))
}

/// The newest job that the person wrote. The text of a sample never counts.
fn newest_job(resume: &Resume) -> Option<&Fields> {
    let kind = SectionKind::Experience;
    let mut jobs: Vec<_> = resume
        .sections
        .iter()
        .filter(|section| section.kind() == Some(kind) && !section.is_hidden())
        .flat_map(|section| &section.entries)
        .filter(|entry| !is_sample_entry(kind, entry) && !has_sample_line(entry))
        .collect();
    jobs.sort_by(|one, two| by_newest(one, two));
    let mut jobs = jobs.into_iter().map(|entry| &entry.fields);
    jobs.find(|fields| !plain(fields, "title").is_empty())
}

/// A name such as "Acme Inc." brings the period of its sentence along.
fn paragraph(text: &str) -> Value {
    let mut out = String::new();
    let mut rest = text;
    while let Some(at) = rest.find("..") {
        let next = &rest[at + 2..];
        let ends = next.chars().next().is_none_or(is_js_space);
        out.push_str(&rest[..=at]);
        rest = if ends { next } else { &rest[at + 1..] };
    }
    out.push_str(rest);
    json!({"type": "paragraph", "content": [{"type": "text", "text": out}]})
}

/// The text of a letter that the person has not edited: the template in the
/// language of the résumé, with the facts that are known.
fn template_body(letter: &Letter, resume: &Resume) -> Value {
    let texts = texts(&resume.language);
    let headline = own_header_value(resume, "jobTitle");
    let job = newest_job(resume);
    let of_job = |key| job.map_or("", |fields| plain(fields, key));
    let word = |name: &str| {
        let known = match name {
            "role" => js_trim(letter.subject_role.as_deref().unwrap_or("")),
            "company" => js_trim(&letter.recipient.company),
            "jobTitle" => of_job("title"),
            "employer" => of_job("company"),
            _ => "",
        };
        if known.is_empty() {
            texts.placeholders.get(name).cloned().unwrap_or_default()
        } else {
            known.into()
        }
    };
    let background = if of_job("title").is_empty() && !headline.is_empty() {
        filled(&texts.headline, |_| headline.into())
    } else {
        filled(&texts.job, word)
    };
    let space = if resume.language == "zh" { "" } else { " " };
    let proof = filled(&texts.proof, word);
    json!({
        "type": "doc",
        "content": [
            paragraph(&filled(&texts.opening, word)),
            paragraph(&format!("{background}{space}{proof}")),
            paragraph(&texts.close),
        ],
    })
}

/// Where a text still holds a placeholder of Lanjut, in bytes. It can be one of
/// every language, because a text can outlive a change of language. Brackets
/// that the person types around other words are theirs.
pub fn placeholder_spans(text: &str) -> Vec<Range<usize>> {
    let known = || TEXTS.values().flat_map(|texts| texts.placeholders.values());
    text.match_indices('[')
        .filter_map(|(at, _)| {
            let found = known().find(|placeholder| text[at..].starts_with(*placeholder))?;
            Some(at..at + found.len())
        })
        .collect()
}

/// How many placeholders the person still has to fill in or delete. The app
/// asks before a download while there is one.
pub fn count_placeholders(body: &Value) -> usize {
    let lines = plain_lines(&blocks_of(Some(body)));
    lines.iter().map(|line| placeholder_spans(line).len()).sum()
}

/// A text of a letter under its header, in the order of the page.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LetterField {
    Date,
    Name,
    Role,
    Company,
    Address,
    Subject,
    Greeting,
    /// Rich text. The others are one line.
    Body,
    Closing,
    Signature,
}

impl LetterField {
    pub const RECIPIENT: [Self; 4] = [Self::Name, Self::Role, Self::Company, Self::Address];

    /// The message with its name, such as the label of its input.
    pub const fn label_key(self) -> &'static str {
        match self {
            Self::Date => "letter.fields.date",
            Self::Name => "letter.fields.recipientName",
            Self::Role => "letter.fields.recipientRole",
            Self::Company => "letter.fields.recipientCompany",
            Self::Address => "letter.fields.recipientAddress",
            Self::Subject => "letter.fields.subject",
            Self::Greeting => "letter.fields.greeting",
            Self::Body => "letter.fields.body",
            Self::Closing => "letter.fields.closing",
            Self::Signature => "letter.fields.signature",
        }
    }

    /// Whether the page shows the name of the text where it is empty. The date
    /// opens a calendar, and an empty body shows the hints.
    pub const fn has_placeholder(self) -> bool {
        !matches!(self, Self::Date | Self::Body)
    }
}

/// The words that Lanjut writes where the person wrote nothing of their own.
#[derive(Clone, Debug, PartialEq, Eq)]
struct FixedWords {
    subject: String,
    greeting: String,
    closing: String,
    signature: String,
}

fn fixed_words(letter: &Letter, resume: &Resume) -> FixedWords {
    let texts = texts(&resume.language);
    let role = letter.subject_role.as_deref().unwrap_or("");
    FixedWords {
        subject: if role.is_empty() {
            String::new()
        } else {
            filled(&texts.subject, |_| role.into())
        },
        greeting: texts.greeting.clone(),
        closing: texts.closing.clone(),
        signature: header_name(resume),
    }
}

/// A letter as it reads: its content, with the words of Lanjut where the person
/// wrote none. The header and the look are the ones of the résumé.
#[derive(Clone, Debug, PartialEq)]
pub struct ResolvedLetter {
    letter: Letter,
    fixed: FixedWords,
    pub subject: String,
    pub greeting: String,
    pub closing: String,
    pub signature: String,
    body: Value,
    /// The body is the template, which the person has not edited.
    is_template: bool,
}

impl ResolvedLetter {
    pub fn of(letter: &Letter, resume: &Resume) -> Self {
        let fixed = fixed_words(letter, resume);
        let word = |own: &Option<String>, fixed: &String| own.as_ref().unwrap_or(fixed).clone();
        Self {
            subject: word(&letter.subject, &fixed.subject),
            greeting: word(&letter.greeting, &fixed.greeting),
            closing: word(&letter.closing, &fixed.closing),
            signature: word(&letter.signature, &fixed.signature),
            is_template: letter.body.is_none(),
            body: match &letter.body {
                Some(body) => body.clone(),
                None => template_body(letter, resume),
            },
            letter: letter.clone(),
            fixed,
        }
    }

    pub fn body(&self) -> &Value {
        &self.body
    }

    /// The stored text of a line. Nothing for the body, which is rich text.
    pub fn line(&self, field: LetterField) -> Option<&str> {
        let recipient = &self.letter.recipient;
        Some(match field {
            LetterField::Date => &self.letter.date,
            LetterField::Name => &recipient.name,
            LetterField::Role => &recipient.role,
            LetterField::Company => &recipient.company,
            LetterField::Address => &recipient.address,
            LetterField::Subject => &self.subject,
            LetterField::Greeting => &self.greeting,
            LetterField::Body => return None,
            LetterField::Closing => &self.closing,
            LetterField::Signature => &self.signature,
        })
    }

    /// Writes a line. The body is no line, so it stays as it is.
    pub fn set_line(&mut self, field: LetterField, text: &str) {
        let recipient = &mut self.letter.recipient;
        let line = match field {
            LetterField::Date => &mut self.letter.date,
            LetterField::Name => &mut recipient.name,
            LetterField::Role => &mut recipient.role,
            LetterField::Company => &mut recipient.company,
            LetterField::Address => &mut recipient.address,
            LetterField::Subject => &mut self.subject,
            LetterField::Greeting => &mut self.greeting,
            LetterField::Body => return,
            LetterField::Closing => &mut self.closing,
            LetterField::Signature => &mut self.signature,
        };
        text.clone_into(line);
    }

    /// Writes the body. It is the person's from the first edit on, whatever it
    /// says, and it does not follow the résumé any more.
    pub fn set_body(&mut self, body: Value) {
        self.body = body;
        self.is_template = false;
    }

    /// The part that is stored. A word that equals what Lanjut writes there is
    /// Lanjut's again, so it follows the résumé.
    pub fn content(self) -> Letter {
        let fixed = self.fixed;
        let own = |word: String, fixed: String| (word != fixed).then_some(word);
        Letter {
            subject: own(self.subject, fixed.subject),
            greeting: own(self.greeting, fixed.greeting),
            closing: own(self.closing, fixed.closing),
            signature: own(self.signature, fixed.signature),
            body: (!self.is_template).then_some(self.body),
            ..self.letter
        }
    }

    /// "John Doe - Cover Letter - Northwind", without a file extension.
    pub fn file_name(&self, resume: &Resume) -> String {
        let name = header_name(resume);
        let name = if name.is_empty() {
            js_trim(&self.signature)
        } else {
            &name
        };
        let document = &texts(&resume.language).document;
        let company = js_trim(&self.letter.recipient.company);
        join_present(&[name, document, company], " - ")
    }
}

/// An edit of the letter as it reads, for `Session::edit` and `take_back`:
/// `session.edit(now, changed(&resume, |letter| letter.set_line(field, text)))`.
pub fn changed(
    resume: &Resume,
    change: impl FnOnce(&mut ResolvedLetter),
) -> impl FnOnce(&mut Letter) {
    move |letter| {
        let mut resolved = ResolvedLetter::of(letter, resume);
        change(&mut resolved);
        *letter = resolved.content();
    }
}
