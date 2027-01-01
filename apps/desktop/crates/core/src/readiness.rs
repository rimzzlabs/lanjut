//! How ready a résumé is to send, as in `packages/resume/src/readiness.ts`. A
//! check passes only on the person's own words, so the text of a sample never
//! counts. It is measured from the document and never stored.

use std::collections::{BTreeMap, HashSet};
use std::sync::OnceLock;

use crate::links::{EMAIL_LABEL, usable_labels};
use crate::model::{Entry, Fields, Resume, Section};
use crate::registry::SectionKind::{
    self, Education, Experience, Internship, Organizations, Projects, Skills, Summary,
};
use crate::rich::blocks_of;
use crate::rich_rows::plain_lines;
use crate::text::{is_js_space, js_trim};

pub const SUMMARY_MIN_WORDS: usize = 15;
pub const BULLETS_MIN: usize = 3;
pub const SKILLS_MIN: usize = 5;
const BULLET_MIN_WORDS: usize = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Check {
    Name,
    JobTitle,
    Email,
    Location,
    Summary,
    Experience,
    Bullets,
    Education,
    Skills,
    ContactLabels,
}

/// Where the editor fixes a check.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    Personal,
    Section(SectionKind),
    Styling,
}

impl Check {
    pub const fn id(self) -> &'static str {
        match self {
            Self::Name => "name",
            Self::JobTitle => "jobTitle",
            Self::Email => "email",
            Self::Location => "location",
            Self::Summary => "summary",
            Self::Experience => "experience",
            Self::Bullets => "bullets",
            Self::Education => "education",
            Self::Skills => "skills",
            Self::ContactLabels => "contactLabels",
        }
    }

    pub const fn target(self) -> Target {
        match self {
            Self::Name | Self::JobTitle | Self::Email | Self::Location => Target::Personal,
            Self::Summary => Target::Section(Summary),
            Self::Experience | Self::Bullets => Target::Section(Experience),
            Self::Education => Target::Section(Education),
            Self::Skills => Target::Section(Skills),
            Self::ContactLabels => Target::Styling,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Readiness {
    /// The share of the checks that pass, from 0 to 100.
    pub percent: u32,
    pub checks: Vec<(Check, bool)>,
}

impl Readiness {
    /// Whether every check of a part passes, or nothing when it has none.
    pub fn of(&self, target: Target) -> Option<bool> {
        let mut checks = self
            .checks
            .iter()
            .filter(|(check, _)| check.target() == target)
            .peekable();
        checks.peek()?;
        Some(checks.all(|(_, done)| *done))
    }
}

struct Samples {
    resumes: Vec<Resume>,
    lines: HashSet<String>,
}

fn samples() -> &'static Samples {
    static SAMPLES: OnceLock<Samples> = OnceLock::new();
    SAMPLES.get_or_init(|| {
        let resumes: Vec<_> = crate::presets::field_samples()
            .values()
            .flat_map(BTreeMap::values)
            .cloned()
            .collect();
        let lines = resumes
            .iter()
            .flat_map(|resume| &resume.sections)
            .flat_map(|section| &section.entries)
            .flat_map(entry_lines)
            .map(|line| normalize(&line))
            .collect();
        Samples { resumes, lines }
    })
}

fn normalize(text: &str) -> String {
    text.to_lowercase()
        .split(is_js_space)
        .filter(|word| !word.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

pub(crate) fn plain<'a>(fields: &'a Fields, key: &str) -> &'a str {
    js_trim(fields.plain(key))
}

/// Each paragraph and list item of the rich fields of an entry.
fn entry_lines(entry: &Entry) -> Vec<String> {
    entry
        .fields
        .0
        .keys()
        .flat_map(|key| plain_lines(&blocks_of(entry.fields.rich(key))))
        .map(|line| js_trim(&line).to_owned())
        .filter(|line| !line.is_empty())
        .collect()
}

fn same(fields: &Fields, seed: &Fields, key: &str) -> bool {
    let value = normalize(plain(fields, key));
    !value.is_empty() && value == normalize(plain(seed, key))
}

/// A header value that the person wrote, or an empty text for a sample's.
pub(crate) fn own_header_value<'a>(resume: &'a Resume, key: &str) -> &'a str {
    let fields = &resume.header.fields;
    let sample = samples().resumes.iter().any(|sample| {
        let seed = &sample.header.fields;
        let same_person = same(fields, seed, "email")
            || (same(fields, seed, "firstName") && same(fields, seed, "lastName"));
        same_person && same(fields, seed, key)
    });
    if sample { "" } else { plain(fields, key) }
}

fn seed_entries(sample: &Resume, kind: SectionKind) -> impl Iterator<Item = &Entry> {
    sample
        .sections
        .iter()
        .filter(move |section| section.kind() == Some(kind))
        .flat_map(|section| &section.entries)
}

pub(crate) fn is_sample_entry(kind: SectionKind, entry: &Entry) -> bool {
    let (title, subject) = match kind {
        Experience | Internship | Projects => ("title", "company"),
        Organizations => ("role", "organization"),
        Education => ("degree", "institution"),
        _ => return false,
    };
    samples()
        .resumes
        .iter()
        .flat_map(|sample| seed_entries(sample, kind))
        .any(|seed| {
            same(&entry.fields, &seed.fields, title) && same(&entry.fields, &seed.fields, subject)
        })
}

/// Whether a paragraph or a list item of an entry is the text of a sample.
pub(crate) fn has_sample_line(entry: &Entry) -> bool {
    let lines = entry_lines(entry);
    let sample = &samples().lines;
    lines.iter().any(|line| sample.contains(&normalize(line)))
}

/// The names of a list that the person wrote. While it keeps at least half of
/// a sample's names, only the names that the sample does not have count.
fn own_names(section: &Section) -> Vec<String> {
    let mut names: Vec<_> = section
        .entries
        .iter()
        .map(|entry| normalize(plain(&entry.fields, "name")))
        .filter(|name| !name.is_empty())
        .collect();
    let Some(kind) = section.kind() else {
        return names;
    };
    for sample in &samples().resumes {
        let seed: HashSet<_> = seed_entries(sample, kind)
            .map(|entry| normalize(plain(&entry.fields, "name")))
            .collect();
        let shared = names.iter().filter(|name| seed.contains(*name)).count();
        if !seed.is_empty() && shared * 2 >= seed.len() {
            names.retain(|name| !seed.contains(name));
        }
    }
    names
}

fn shown<'a>(resume: &'a Resume, kinds: &[SectionKind]) -> Option<Vec<&'a Section>> {
    let sections: Vec<_> = resume
        .sections
        .iter()
        .filter(|section| !section.is_hidden())
        .filter(|section| section.kind().is_some_and(|kind| kinds.contains(&kind)))
        .collect();
    (!sections.is_empty()).then_some(sections)
}

fn own_lines(sections: &[&Section]) -> Vec<String> {
    sections
        .iter()
        .flat_map(|section| &section.entries)
        .flat_map(entry_lines)
        .filter(|line| !samples().lines.contains(&normalize(line)))
        .collect()
}

fn has_own_entry(sections: &[&Section], test: impl Fn(&Fields) -> bool) -> bool {
    sections.iter().any(|section| {
        section.kind().is_some_and(|kind| {
            section
                .entries
                .iter()
                .any(|entry| !is_sample_entry(kind, entry) && test(&entry.fields))
        })
    })
}

fn words(line: &str) -> usize {
    line.split_whitespace().count()
}

fn hides_an_address(resume: &Resume) -> bool {
    usable_labels(resume.contact_labels.as_ref(), &resume.header)
        .keys()
        .any(|key| key != EMAIL_LABEL || !plain(&resume.header.fields, EMAIL_LABEL).is_empty())
}

pub fn measure(resume: &Resume) -> Readiness {
    let header = |keys: &[&str]| {
        keys.iter()
            .any(|key| !own_header_value(resume, key).is_empty())
    };
    let any =
        |fields: &Fields, keys: [&str; 2]| keys.iter().any(|key| !plain(fields, key).is_empty());
    let mut checks = vec![
        (Check::Name, header(&["firstName", "lastName"])),
        (Check::JobTitle, header(&["jobTitle"])),
        (Check::Email, header(&["email"])),
        (Check::Location, header(&["city", "province", "country"])),
    ];
    if let Some(sections) = shown(resume, &[Summary]) {
        let count: usize = own_lines(&sections).iter().map(|line| words(line)).sum();
        checks.push((Check::Summary, count >= SUMMARY_MIN_WORDS));
    }
    if let Some(sections) = shown(resume, &[Experience, Internship]) {
        let done = has_own_entry(&sections, |fields| {
            any(fields, ["title", "company"]) && !plain(fields, "startDate").is_empty()
        });
        checks.push((Check::Experience, done));
    }
    if let Some(sections) = shown(resume, &[Experience, Internship, Projects, Organizations]) {
        let bullets = own_lines(&sections)
            .iter()
            .filter(|line| words(line) >= BULLET_MIN_WORDS)
            .count();
        checks.push((Check::Bullets, bullets >= BULLETS_MIN));
    }
    if let Some(sections) = shown(resume, &[Education]) {
        let done = has_own_entry(&sections, |fields| any(fields, ["degree", "institution"]));
        checks.push((Check::Education, done));
    }
    if let Some(sections) = shown(resume, &[Skills]) {
        let count: usize = sections
            .iter()
            .map(|section| own_names(section).len())
            .sum();
        checks.push((Check::Skills, count >= SKILLS_MIN));
    }
    if hides_an_address(resume) {
        checks.push((Check::ContactLabels, false));
    }
    let done = checks.iter().filter(|(_, done)| *done).count();
    Readiness {
        percent: (done as f64 / checks.len() as f64 * 100.0).round() as u32,
        checks,
    }
}
