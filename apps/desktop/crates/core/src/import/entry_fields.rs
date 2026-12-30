//! The title, the subject, the place, the dates, and the text of one dated
//! entry. It mirrors `packages/resume/src/import/parse-entry-fields.ts`.

use std::sync::LazyLock;

use regex::Regex;

use super::entry_split::{find_dates, has_dates, strip_dates};
use super::js::{re, word_count};
use super::rich_lines::{is_bullet, rich_from_lines};
use super::urls::PdfLink;
use crate::model::{Entry, Fields, Section};
use crate::registry::SectionKind;
use crate::text::js_trim;

/// The field keys of a dated section.
pub(super) struct DatedKeys {
    pub title: &'static str,
    pub subject: &'static str,
    pub body: &'static str,
    /// The subject can carry a location, which marks the subject line.
    pub with_location: bool,
    /// The plain line between the heading and the bullets, if there is one.
    pub context: Option<&'static str>,
}

pub(super) fn experience_keys(kind: SectionKind) -> DatedKeys {
    if kind == SectionKind::Organizations {
        return DatedKeys {
            title: "role",
            subject: "organization",
            body: "description",
            with_location: false,
            context: None,
        };
    }
    let employer = matches!(kind, SectionKind::Experience | SectionKind::Internship);
    DatedKeys {
        title: "title",
        subject: "company",
        body: "description",
        with_location: employer,
        context: employer.then_some("companyContext"),
    }
}

pub(super) const CUSTOM_LIST_KEYS: DatedKeys = DatedKeys {
    title: "title",
    subject: "subtitle",
    body: "description",
    with_location: false,
    context: None,
};

pub(super) const EDUCATION_KEYS: DatedKeys = DatedKeys {
    title: "degree",
    subject: "institution",
    body: "details",
    with_location: true,
    context: None,
};

static SENTENCE_END: LazyLock<Regex> = LazyLock::new(|| re(r"[.!?。！？]$"));

fn is_subtitle_line(line: &str) -> bool {
    if is_bullet(line) || has_dates(line) {
        return false;
    }
    let stripped = strip_dates(line);
    let words = word_count(&stripped);
    // A long name still reads as a name, such as a school with its place.
    !stripped.is_empty()
        && (words <= 7
            || (words <= 12 && (has_location_tail(&stripped) || !SENTENCE_END.is_match(&stripped))))
}

fn is_title_line(line: &str) -> bool {
    !js_trim(line).is_empty() && !is_bullet(line) && !has_dates(line)
}

/// The template that prints the dates on the subject line, under the title.
const DATES_ON_SUBJECT: &str = "ketat";

fn has_location_tail(text: &str) -> bool {
    split_location(text, false).1.is_some()
}

/// Whether a dated line is the subject line under its title: the template
/// prints dates there, or the line ends in a place and the one above does not.
pub(super) fn is_subject_dated(
    keys: &DatedKeys,
    source: Option<&str>,
    line: &str,
    above: &str,
) -> bool {
    let stripped = strip_dates(line);
    if stripped.is_empty() {
        return false;
    }
    if source == Some(DATES_ON_SUBJECT) {
        return is_title_line(above);
    }
    is_subtitle_line(above)
        && keys.with_location
        && has_location_tail(&stripped)
        && !has_location_tail(js_trim(above))
}

#[derive(Default)]
struct EntryHeader {
    title: Option<String>,
    subtitle: Option<String>,
    rest: Vec<String>,
}

/// The lines without the ones at these places.
fn without(lines: &[String], used: &[usize]) -> Vec<String> {
    let kept = lines.iter().enumerate();
    kept.filter(|(index, _)| !used.contains(index))
        .map(|(_, line)| line.clone())
        .collect()
}

fn undated_header(lines: &[String]) -> EntryHeader {
    let mut header = EntryHeader::default();
    let mut next = 0;
    while let Some(line) = lines.get(next).filter(|line| !is_bullet(line)) {
        next += 1;
        let stripped = js_trim(line);
        if !stripped.is_empty() {
            header.title = (word_count(stripped) <= 10).then(|| stripped.into());
            break;
        }
    }
    if let Some(line) = lines.get(next).filter(|line| is_subtitle_line(line)) {
        header.subtitle = Some(js_trim(line).into());
        next += 1;
    }
    header.rest = lines[next..].to_vec();
    header
}

/// The title and the subtitle of an entry. The line with the dates is the
/// title, and the short line beside it the subtitle, except where the dates
/// sit on the subject line.
fn entry_header(lines: &[String], keys: &DatedKeys, source: Option<&str>) -> EntryHeader {
    let Some(dated) = lines.iter().position(|line| has_dates(line)) else {
        return undated_header(lines);
    };
    let title = Some(strip_dates(&lines[dated])).filter(|title| !title.is_empty());
    let before = dated.checked_sub(1).map(|index| (index, &lines[index]));
    let after = lines.get(dated + 1).map(|line| (dated + 1, line));
    let subtitle_of = |line: Option<(usize, &String)>| {
        line.filter(|(_, line)| is_subtitle_line(line))
            .map(|(index, line)| (index, js_trim(line).to_owned()))
    };

    if let Some((above, line)) = before {
        // A title that wraps pushes its dates onto a line of their own.
        if title.is_none() && is_title_line(line) {
            let subtitle = subtitle_of(after);
            let mut used = vec![above, dated];
            used.extend(subtitle.iter().map(|(index, _)| *index));
            return EntryHeader {
                title: Some(js_trim(line).into()),
                subtitle: subtitle.map(|(_, text)| text),
                rest: without(lines, &used),
            };
        }
        if title.is_some() && is_subject_dated(keys, source, &lines[dated], line) {
            return EntryHeader {
                title: Some(js_trim(line).into()),
                subtitle: title,
                rest: without(lines, &[above, dated]),
            };
        }
    }
    let subtitle = subtitle_of(before).or_else(|| subtitle_of(after));
    let mut used = vec![dated];
    used.extend(subtitle.iter().map(|(index, _)| *index));
    EntryHeader {
        title,
        subtitle: subtitle.map(|(_, text)| text),
        rest: without(lines, &used),
    }
}

/// Legal forms that mark the text after a comma as part of a company's name.
const COMPANY_SUFFIXES: [&str; 16] = [
    "inc", "llc", "llp", "ltd", "corp", "co", "gmbh", "plc", "pte", "pt", "tbk", "cv", "bv", "sa",
    "ag", "ab",
];

const WORKPLACE_WORDS: [&str; 15] = [
    "remote",
    "hybrid",
    "onsite",
    "on-site",
    "télétravail",
    "hybride",
    "sur site",
    "remoto",
    "en remoto",
    "híbrido",
    "presencial",
    "vor ort",
    "远程",
    "混合办公",
    "现场办公",
];

// A Chinese place name, alone or with its province: "广州，广东".
static CHINESE_PLACE: LazyLock<Regex> =
    LazyLock::new(|| re(r"^\p{Script=Han}{2,4}(?:，\p{Script=Han}{2,4})*$"));
static REGION_CODE: LazyLock<Regex> = LazyLock::new(|| re(r"^[A-Z]{2,3}$"));
static CAPITAL: LazyLock<Regex> = LazyLock::new(|| re(r"^\p{Lu}"));
pub(super) static PLACE_START: LazyLock<Regex> = LazyLock::new(|| re(r"^[\p{Lu}\p{Script=Han}]"));

// Words of an institution or its part, never of a place.
static INSTITUTION: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"(?i)\b(?:institute|instituto|institut|department|departamento|departement|faculty|facultad|faculdade|fakultät|faculté|school|escuela|escola|schule|university|universidad|universidade|universität|université|college|laboratory|laboratorio|labor|hospital|klinik|clinic|clínica)\b",
    )
});

/// "Co." ends a company name, but "CO" in capitals is Colorado.
fn is_company_suffix(segment: &str) -> bool {
    let word = segment.to_lowercase().replace('.', "");
    if word == "co" {
        return segment != "CO";
    }
    COMPANY_SUFFIXES.contains(&word.as_str())
}

fn is_location_segment(segment: &str) -> bool {
    !INSTITUTION.is_match(segment)
        && PLACE_START.is_match(segment)
        && !segment.contains(|c: char| c.is_ascii_digit() || c == '&')
        && word_count(segment) <= 3
        && !is_company_suffix(segment)
}

/// A city alone after the company: one or two words, each capitalized.
fn is_city(segment: &str) -> bool {
    word_count(segment) <= 2 && super::js::words(segment).all(|word| CAPITAL.is_match(word))
}

fn is_place_alone(segment: &str, takes_city: bool) -> bool {
    WORKPLACE_WORDS.contains(&segment.to_lowercase().as_str())
        || REGION_CODE.is_match(segment)
        || CHINESE_PLACE.is_match(segment)
        || (takes_city && is_city(segment))
}

/// Splits "Acme Corp, San Francisco, CA" into the subject and its place. Both
/// can hold commas, so only a tail that clearly reads as a place counts.
fn split_location(subtitle: &str, takes_city: bool) -> (String, Option<String>) {
    let segments: Vec<&str> = subtitle
        .split(',')
        .map(js_trim)
        .filter(|segment| !segment.is_empty())
        .collect();
    let longest = segments.len().saturating_sub(1).min(3);
    for take in (1..=longest).rev() {
        let (subject, tail) = segments.split_at(segments.len() - take);
        let is_place = tail.iter().all(|segment| is_location_segment(segment))
            && (take > 1 || is_place_alone(tail[0], takes_city));
        if is_place {
            return (subject.join(", "), Some(tail.join(", ")));
        }
    }
    (subtitle.into(), None)
}

pub(super) fn set_present(fields: &mut Fields, key: &str, value: Option<&str>) {
    if let Some(value) = value.filter(|value| !value.is_empty()) {
        fields.set_plain(key, js_trim(value));
    }
}

/// One or two plain lines before the bullets are the company's context. A
/// longer paragraph stays the description.
fn split_context(lines: &[String]) -> (Option<String>, &[String]) {
    let lead = lines.iter().take_while(|line| !is_bullet(line)).count();
    if lead == 0 || lead > 2 || lead == lines.len() {
        return (None, lines);
    }
    let context: Vec<&str> = lines[..lead].iter().map(|line| js_trim(line)).collect();
    (Some(context.join(" ")), &lines[lead..])
}

pub(super) fn dated_entry(
    section: &Section,
    keys: &DatedKeys,
    links: &[PdfLink],
    source: Option<&str>,
    lines: &[String],
) -> Entry {
    let mut entry = Entry::empty(section.entry_fields());
    let fields = &mut entry.fields;
    let header = entry_header(lines, keys, source);
    if let Some((start, end)) = find_dates(lines) {
        fields.set_plain("startDate", js_trim(&start));
        fields.set_plain("endDate", js_trim(&end));
    }
    set_present(fields, keys.title, header.title.as_deref());
    if let Some(subtitle) = header.subtitle.filter(|subtitle| !subtitle.is_empty()) {
        // The subject is known here, so a city alone after it is its place.
        let (subject, location) = if keys.with_location {
            split_location(&subtitle, true)
        } else {
            (subtitle, None)
        };
        fields.set_plain(keys.subject, js_trim(&subject));
        set_present(fields, "location", location.as_deref());
    }
    let mut body = header.rest.as_slice();
    if let Some(key) = keys.context {
        let (context, rest) = split_context(body);
        set_present(fields, key, context.as_deref());
        body = rest;
    }
    fields.set_rich(keys.body, rich_from_lines(body, links));
    entry
}
