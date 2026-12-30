//! The lines of each section as entries. It mirrors
//! `packages/resume/src/import/parse-sections.ts`.

use std::collections::HashSet;
use std::sync::LazyLock;

use regex::{NoExpand, Regex, RegexBuilder};
use unicode_normalization::UnicodeNormalization;

use super::entry_fields::{
    CUSTOM_LIST_KEYS, DatedKeys, EDUCATION_KEYS, dated_entry, experience_keys, is_subject_dated,
    set_present,
};
use super::entry_split::{find_dates, split_entries, split_items};
use super::headings::Heading;
use super::js::{re, unique_by, word_count, words};
use super::rich_lines::{
    SECTION_RULES, is_bullet, is_link_line, non_empty, rich_from_lines, without_bullet,
};
use super::urls::{PdfLink, find_urls, url_key};
use crate::labels::{LANGUAGE_LEVELS, LANGUAGES, SKILL_LEVELS};
use crate::model::{Entry, Fields, Resume, Section};
use crate::registry::SectionKind;
use crate::text::{is_js_space, js_trim};

pub(super) struct Context<'a> {
    pub links: &'a [PdfLink],
    /// The keys of the addresses that the header holds already.
    pub header_urls: HashSet<String>,
    /// The template that made the PDF, when Lanjut made it.
    pub source: Option<&'a str>,
}

/// A heading with the lines under it. The first block has no heading.
pub(super) struct Block {
    pub heading: Option<Heading>,
    pub lines: Vec<String>,
}

struct LinkSplit {
    lines: Vec<String>,
    urls: Vec<String>,
}

/// Takes the lines that hold only links out of a block, so an address never
/// shows as text. One that the header holds is dropped.
fn split_link_lines(lines: &[String], context: &Context) -> LinkSplit {
    let (links, lines): (Vec<String>, Vec<String>) = lines
        .iter()
        .cloned()
        .partition(|line| is_link_line(line, &SECTION_RULES));
    let urls = links
        .iter()
        .flat_map(|line| find_urls(line))
        .filter(|url| !context.header_urls.contains(&url_key(url)));
    LinkSplit {
        lines,
        urls: unique_by(urls, url_key),
    }
}

fn value<'a>(fields: &'a Fields, key: &str) -> &'a str {
    js_trim(fields.plain(key))
}

/// The target of a link drawn on exactly this text, such as a project's name.
fn label_target<'a>(text: &str, links: &'a [PdfLink]) -> Option<&'a str> {
    if text.is_empty() {
        return None;
    }
    let link = links.iter().find(|link| js_trim(&link.label) == text)?;
    Some(&link.url)
}

/// The target of a link that sits on one of the lines above the first bullet.
fn heading_line_target<'a>(lines: &[String], context: &'a Context) -> Option<&'a str> {
    let heading: Vec<&str> = lines
        .iter()
        .take_while(|line| !is_bullet(line))
        .map(|line| js_trim(line))
        .collect();
    let link = context.links.iter().find(|link| {
        !link.line.is_empty()
            && heading.contains(&link.line.as_str())
            && !context.header_urls.contains(&url_key(&link.url))
    })?;
    Some(&link.url)
}

fn fill_dated(
    section: &mut Section,
    lines: &[String],
    keys: &DatedKeys,
    context: &Context,
) -> Vec<String> {
    let subject_dated =
        |line: &str, above: &str| is_subject_dated(keys, context.source, line, above);
    let has_website = section
        .kind()
        .is_some_and(|kind| kind.fields().iter().any(|field| field.key == "website"));
    let mut leftovers = Vec::new();
    for lines in split_entries(lines, &subject_dated) {
        let mut split = split_link_lines(&lines, context);
        if non_empty(&split.lines).next().is_none() {
            leftovers.append(&mut split.urls);
            continue;
        }
        let mut entry = dated_entry(section, keys, context.links, context.source, &split.lines);
        if has_website {
            let fields = &entry.fields;
            let website = split
                .urls
                .first()
                .map(String::as_str)
                .or_else(|| label_target(value(fields, keys.title), context.links))
                .or_else(|| label_target(value(fields, keys.subject), context.links))
                .or_else(|| heading_line_target(&split.lines, context))
                .map(str::to_owned);
            if let Some(website) = website {
                entry.fields.set_plain("website", js_trim(&website));
                split.urls.retain(|url| *url != website);
            }
        }
        section.entries.push(entry);
        leftovers.append(&mut split.urls);
    }
    leftovers
}

/// Words that end a skill or language item, beside the printed levels.
const PROFICIENCY_WORDS: [&str; 23] = [
    "expert",
    "advanced",
    "intermediate",
    "beginner",
    "proficient",
    "fluent",
    "native",
    "professional",
    "conversational",
    "competent",
    "familiar",
    "basic",
    "elementary",
    "working",
    "ahli",
    "mahir",
    "menengah",
    "pemula",
    "lancar",
    "fasih",
    "dasar",
    "aktif",
    "pasif",
];

static MARK: LazyLock<Regex> = LazyLock::new(|| re(r"\p{M}"));
static NOT_LETTER: LazyLock<Regex> = LazyLock::new(|| re(r"[^\p{L}]"));

/// Lower case without accents, so "Avancé" and "avance" compare equal.
fn fold_level(text: &str) -> String {
    let split: String = text.nfd().collect();
    MARK.replace_all(&split, "").to_lowercase()
}

/// Each printed level of every language but English, with its stored value.
fn level_pairs(kind: SectionKind) -> impl Iterator<Item = (&'static str, String)> {
    let levels: &[&str] = if kind == SectionKind::Skills {
        &SKILL_LEVELS
    } else {
        &LANGUAGE_LEVELS
    };
    LANGUAGES
        .iter()
        .filter(|labels| labels.id != "en")
        .flat_map(move |labels| {
            levels
                .iter()
                .map(move |level| (*level, labels.level(kind, level)))
        })
}

static PRINTED_LEVELS: LazyLock<HashSet<String>> = LazyLock::new(|| {
    level_pairs(SectionKind::Skills)
        .chain(level_pairs(SectionKind::Languages))
        .map(|(_, printed)| printed)
        .filter(|printed| !printed.contains(' '))
        .map(|printed| fold_level(&printed))
        .collect()
});

fn level_value(kind: SectionKind, label: &str) -> String {
    let folded = fold_level(label);
    level_pairs(kind)
        .find(|(_, printed)| fold_level(printed) == folded)
        .map_or(label, |(level, _)| level)
        .into()
}

fn is_proficiency(word: &str) -> bool {
    let folded = fold_level(word);
    let bare = NOT_LETTER.replace_all(&folded, "");
    PROFICIENCY_WORDS.contains(&bare.as_ref()) || PRINTED_LEVELS.contains(bare.as_ref())
}

/// A level of two words becomes its stored one, so the split below still ends
/// an item on it.
fn join_phrase_levels(text: String, kind: SectionKind) -> String {
    level_pairs(kind)
        .filter(|(_, printed)| printed.contains(' '))
        .fold(text, |text, (level, printed)| {
            let phrase = RegexBuilder::new(&regex::escape(&printed))
                .case_insensitive(true)
                .build();
            match phrase {
                Ok(phrase) => phrase.replace_all(&text, NoExpand(level)).into_owned(),
                Err(_) => text,
            }
        })
}

fn clean_name(words: &[&str]) -> String {
    let name = words.join(" ");
    let end = |c: char| is_js_space(c) || matches!(c, '-' | '–' | '—' | ':' | ',' | '|' | '•');
    js_trim(name.trim_end_matches(end)).into()
}

/// "Name Level Name Level" as pairs, which is how a skills grid reads once its
/// columns are on one line.
fn proficiency_pairs(text: &str) -> Vec<(String, String)> {
    let mut pairs = Vec::new();
    let mut name: Vec<&str> = Vec::new();
    for word in words(text) {
        if is_proficiency(word) && !name.is_empty() {
            let level = word.trim_end_matches(['.', ',', ';', ':']);
            pairs.push((clean_name(&name), level.into()));
            name.clear();
        } else {
            name.push(word);
        }
    }
    let trailing = clean_name(&name);
    if !trailing.is_empty() {
        pairs.push((trailing, String::new()));
    }
    pairs
}

fn fill_named_list(section: &mut Section, kind: SectionKind, lines: &[String]) {
    let joined: Vec<&str> = lines
        .iter()
        .map(|line| js_trim(without_bullet(line)))
        .filter(|line| !line.is_empty())
        .collect();
    let text = join_phrase_levels(joined.join(" "), kind);
    let items = if words(&text).any(is_proficiency) {
        proficiency_pairs(&text)
    } else {
        let items = split_items(lines).into_iter();
        items.map(|item| (item, String::new())).collect()
    };
    for (name, level) in items {
        let mut entry = Entry::empty(section.entry_fields());
        entry.fields.set_plain("name", js_trim(&name));
        let level = level_value(kind, &level);
        set_present(&mut entry.fields, "level", Some(&level));
        section.entries.push(entry);
    }
}

fn certificate_name(line: &str) -> String {
    let name = find_urls(line)
        .iter()
        .fold(without_bullet(line).to_owned(), |text, url| {
            text.replace(url.as_str(), "")
        });
    let end = |c: char| {
        is_js_space(c) || matches!(c, '-' | '–' | '—' | ':' | '|' | '•' | '·' | ',' | ';' | '(')
    };
    js_trim(name.trim_end_matches(end)).into()
}

// Words of a certificate's name, never of the body that issues it.
static CERTIFICATE: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"(?i)\b(?:certified|certificate|certification|associate|professional|specialist|developer|engineer|architect|administrator|practitioner|fundamentals|expert)\b",
    )
});

// Words of a body that issues certificates. They win over the words above.
static ISSUER: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"(?i)\b(?:program|programme|programa|programm|institute|instituto|institut|board|council|academy|association|asociación|society|sociedad|colegio|foundation|alliance|department|ministry|authority)\b|项目|协会|学会",
    )
});

fn looks_like_issuer(text: &str) -> bool {
    if text.contains(|c: char| c.is_ascii_digit()) {
        return false;
    }
    if ISSUER.is_match(text) {
        return word_count(text) <= 10;
    }
    !CERTIFICATE.is_match(text) && word_count(text) <= 6
}

/// A line is the issuer of the certificate above it only with evidence:
/// Lanjut made the PDF, or the name above has a link of its own.
fn wants_issuer(section: &Section, line: &str, name: &str, context: &Context) -> bool {
    section.entries.last().is_some_and(|entry| {
        value(&entry.fields, "issuer").is_empty()
            && (context.source.is_some() || !value(&entry.fields, "url").is_empty())
    }) && label_target(name, context.links).is_none()
        && find_urls(line).is_empty()
        && looks_like_issuer(name)
}

fn fill_certifications(section: &mut Section, lines: &[String], context: &Context) -> Vec<String> {
    let mut leftovers = Vec::new();
    for line in non_empty(lines) {
        let name = certificate_name(line);
        let mut urls = find_urls(line);
        if is_link_line(line, &SECTION_RULES) || name.is_empty() {
            // The verification link of the certificate above.
            let free = section
                .entries
                .last_mut()
                .filter(|entry| value(&entry.fields, "url").is_empty());
            if let (Some(entry), Some(url)) = (free, urls.first()) {
                entry.fields.set_plain("url", js_trim(url));
                urls.remove(0);
            }
            leftovers.append(&mut urls);
            continue;
        }
        if wants_issuer(section, line, &name, context) {
            if let Some(entry) = section.entries.last_mut() {
                entry.fields.set_plain("issuer", &name);
            }
            continue;
        }
        let mut entry = Entry::empty(section.entry_fields());
        entry.fields.set_plain("name", &name);
        let url = urls
            .first()
            .map(String::as_str)
            .or_else(|| label_target(&name, context.links));
        set_present(&mut entry.fields, "url", url);
        section.entries.push(entry);
    }
    leftovers
}

/// Fills a section that every résumé has. It gives the addresses that found
/// no field.
fn fill_section(
    section: &mut Section,
    kind: SectionKind,
    lines: &[String],
    context: &Context,
) -> Vec<String> {
    match kind {
        SectionKind::Summary => {
            let split = split_link_lines(lines, context);
            let mut entry = Entry::empty(section.entry_fields());
            let body = rich_from_lines(&split.lines, context.links);
            entry.fields.set_rich("body", body);
            section.entries.push(entry);
            split.urls
        }
        SectionKind::Education => fill_dated(section, lines, &EDUCATION_KEYS, context),
        SectionKind::Certifications => fill_certifications(section, lines, context),
        SectionKind::Skills | SectionKind::Languages => {
            let split = split_link_lines(lines, context);
            fill_named_list(section, kind, &split.lines);
            split.urls
        }
        SectionKind::Custom => Vec::new(),
        _ => fill_dated(section, lines, &experience_keys(kind), context),
    }
}

/// A custom section with dates is a list of entries, and one without them
/// stays one block of text, link lines included.
fn custom_section(title: &str, lines: &[String], context: &Context) -> (Section, Vec<String>) {
    if find_dates(lines).is_none() {
        let mut section = Section::custom(false, title);
        if let Some(entry) = section.entries.first_mut() {
            let body = rich_from_lines(lines, context.links);
            entry.fields.set_rich("body", body);
        }
        return (section, Vec::new());
    }
    let mut section = Section::custom(true, title);
    section.entries.clear();
    let leftovers = fill_dated(&mut section, lines, &CUSTOM_LIST_KEYS, context);
    (section, leftovers)
}

/// Puts a block in the résumé, and what finds no place in the leftovers.
pub(super) fn fill_block(
    resume: &mut Resume,
    leftovers: &mut Vec<String>,
    block: &Block,
    context: &Context,
) {
    let Some(heading) = &block.heading else {
        return;
    };
    if heading.kind == SectionKind::Custom {
        let (section, mut rest) = custom_section(&heading.title, &block.lines, context);
        resume.sections.push(section);
        leftovers.append(&mut rest);
        return;
    }
    let mut sections = resume.sections.iter_mut();
    if let Some(section) = sections.find(|section| section.kind() == Some(heading.kind)) {
        leftovers.append(&mut fill_section(
            section,
            heading.kind,
            &block.lines,
            context,
        ));
    }
}
