//! The dates of an extracted résumé, and where each entry of a section
//! starts. It mirrors `packages/resume/src/import/parse-entry-split.ts`.

use std::sync::LazyLock;

use regex::Regex;
use unicode_normalization::UnicodeNormalization;

use super::js::{js_pattern, re, word_count};
use super::rich_lines::{SECTION_RULES, is_bullet, is_link_line, without_bullet};
use crate::text::{is_js_space, js_len, js_trim};

/// Every month word that a résumé prints: the short forms and the full names
/// in each document language, with and without accents.
const MONTH_WORDS: &str = "jan|feb|mar|apr|may|jun|jul|aug|sep|sept|oct|nov|dec|mei|agu|okt|des|janv|f[ée]vr|avr|juil|ao[uû]|d[ée]c|ene|abr|ago|dic|m[äa]r|mrz|dez|fev|set|out|january|february|march|april|june|july|august|september|october|november|december|januari|februari|maret|juni|juli|agustus|oktober|desember|janvier|f[ée]vrier|mars|avril|mai|juin|juillet|ao[uû]t|septembre|octobre|novembre|d[ée]cembre|enero|febrero|marzo|abril|mayo|junio|julio|agosto|septiembre|setiembre|octubre|noviembre|diciembre|januar|februar|m[äa]rz|maerz|dezember|janeiro|fevereiro|mar[çc]o|maio|junho|julho|setembro|outubro|novembro|dezembro";

const ONGOING: &str = "present|sekarang|current|now|kini|présent|aujourd'hui|presente|actualidad|actual|heute|aktuell|atual|atualmente|至今|现在|目前";

/// The dates of a line: the start, a dash, and the end. It needs to look
/// around a word, which the `regex` crate cannot do.
static DATE_RANGE: LazyLock<fancy_regex::Regex> = LazyLock::new(|| {
    // A month is a whole word, so "mantenedora 2020" holds no month.
    let month = format!(r"(?<!\p{{L}})(?:{MONTH_WORDS})\.?(?!\p{{L}})");
    // Chinese writes the year first: "2019年8月", "2019年", or "2019.08".
    let chinese = r"\d{4}(?:年(?:\d{1,2}月)?|[./]\d{1,2}(?!\d))";
    let token = format!(r"(?:{chinese}|(?:{month}\s*)?\d{{4}})");
    let end = format!(
        "(?:{token}|presente|present|sekarang|current|now|kini|présent|aujourd'hui|actualidad|actual|heute|aktuell|atual|atualmente|至今|现在|目前)"
    );
    let pattern = js_pattern(&format!(r"(?i)({token})\s*[-–—]{{1,2}}\s*({end})"));
    fancy_regex::Regex::new(&pattern).expect("a fixed pattern")
});

struct DateRange<'a> {
    start: &'a str,
    end: &'a str,
    /// Where the range stands in its line.
    at: std::ops::Range<usize>,
}

fn date_range(line: &str) -> Option<DateRange<'_>> {
    // Most lines hold no year or no dash, and this look is cheap.
    if !line.contains(['-', '–', '—']) || !line.contains(|c: char| c.is_ascii_digit()) {
        return None;
    }
    // A line that takes the search too long is one that holds no dates.
    let found = DATE_RANGE.captures(line).ok()??;
    Some(DateRange {
        start: found.get(1)?.as_str(),
        end: found.get(2)?.as_str(),
        at: found.get(0)?.range(),
    })
}

pub(super) fn has_dates(line: &str) -> bool {
    date_range(line).is_some()
}

static ONGOING_WORD: LazyLock<Regex> = LazyLock::new(|| re(&format!("(?i)^(?:{ONGOING})$")));
static CHINESE_DATE: LazyLock<Regex> =
    LazyLock::new(|| re(r"^(\d{4})(?:年(?:(\d{1,2})月)?|[./](\d{1,2}))$"));
static MONTH_AND_YEAR: LazyLock<Regex> = LazyLock::new(|| re(r"^(\p{L}+)\.?\s*(\d{4})$"));

const MONTH_NAMES: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

/// The stored month of a printed one in any document language.
fn stored_month(name: &str) -> Option<&'static str> {
    let key: String = name
        .to_lowercase()
        .nfd()
        .filter(|c| !matches!(c, '\u{300}'..='\u{36f}'))
        .take(4)
        .collect();
    // French "juin" and "juil" share three letters.
    match key.as_str() {
        "juin" => return Some("Jun"),
        "juil" => return Some("Jul"),
        _ => {}
    }
    let end = key.char_indices().nth(3).map_or(key.len(), |(at, _)| at);
    let index = match &key[..end] {
        "jan" | "ene" => 0,
        "feb" | "fev" => 1,
        "mar" => 2,
        "apr" | "avr" | "abr" => 3,
        "may" | "mei" | "mai" => 4,
        "jun" => 5,
        "jul" => 6,
        "aug" | "agu" | "aou" | "ago" => 7,
        "sep" | "set" => 8,
        "oct" | "okt" | "out" => 9,
        "nov" => 10,
        "dec" | "des" | "dic" | "dez" => 11,
        _ => return None,
    };
    Some(MONTH_NAMES[index])
}

/// A printed date in the stored form: "Present", "MMM YYYY", or "YYYY".
fn stored_date(printed: &str) -> String {
    if ONGOING_WORD.is_match(printed) {
        return "Present".into();
    }
    if let Some(date) = CHINESE_DATE.captures(printed) {
        let month = date
            .get(2)
            .or_else(|| date.get(3))
            .and_then(|month| month.as_str().parse::<usize>().ok())
            .and_then(|month| MONTH_NAMES.get(month.checked_sub(1)?));
        let year = &date[1];
        return month.map_or_else(|| year.into(), |month| format!("{month} {year}"));
    }
    MONTH_AND_YEAR
        .captures(printed)
        .and_then(|date| Some(format!("{} {}", stored_month(&date[1])?, &date[2])))
        .unwrap_or_else(|| printed.into())
}

/// The stored start and end of the first line that holds a date range.
pub(super) fn find_dates(lines: &[String]) -> Option<(String, String)> {
    let range = lines.iter().find_map(|line| date_range(line))?;
    Some((
        stored_date(js_trim(range.start)),
        stored_date(js_trim(range.end)),
    ))
}

pub(super) fn strip_dates(line: &str) -> String {
    let rest = match date_range(line) {
        Some(range) => format!("{}{}", &line[..range.at.start], &line[range.at.end..]),
        None => line.into(),
    };
    let edge = |c: char| is_js_space(c) || matches!(c, '|' | ',' | '·' | '•' | '–' | '—' | '-');
    rest.trim_matches(edge).into()
}

/// Whether a dated line is its entry's subject, so its title sits above it.
pub(super) type SubjectDated<'a> = &'a dyn Fn(&str, &str) -> bool;

type EntryLines = Vec<Vec<String>>;

fn close(entries: &mut EntryLines, current: Vec<String>) {
    if !current.is_empty() {
        entries.push(current);
    }
}

/// A title that wraps pushes its dates onto a line of their own.
fn is_date_only(line: &str) -> bool {
    has_dates(line) && js_trim(&strip_dates(line)).is_empty()
}

/// Splits a section without bullets. Each of several dated lines starts an
/// entry, or one line above it when the dates sit under the title.
fn split_dated(lines: Vec<String>, subject_dated: SubjectDated) -> EntryLines {
    let mut entries = EntryLines::new();
    if lines.iter().filter(|line| has_dates(line)).count() < 2 {
        close(&mut entries, lines);
        return entries;
    }
    let mut current: Vec<String> = Vec::new();
    for line in lines {
        if has_dates(&line) {
            let above = current.last();
            let titled =
                above.is_some_and(|above| is_date_only(&line) || subject_dated(&line, above));
            let title = if titled { current.pop() } else { None };
            close(&mut entries, std::mem::take(&mut current));
            current.extend(title);
        }
        current.push(line);
    }
    close(&mut entries, current);
    entries
}

/// A Chinese title or employer is short, and has no spaces to count words by.
const CHINESE_HEADER_LENGTH: usize = 20;

static HAN_START: LazyLock<Regex> = LazyLock::new(|| re(r"^\p{Script=Han}"));

/// A short capitalized line, or one with dates: a header of an entry and not
/// a wrapped sentence.
fn looks_like_entry_header(line: &str) -> bool {
    let trimmed = js_trim(line);
    if is_link_line(trimmed, &SECTION_RULES) {
        return false;
    }
    has_dates(trimmed)
        || (trimmed.starts_with(|c: char| c.is_ascii_uppercase() || c.is_ascii_digit())
            && word_count(trimmed) <= 8)
        || (HAN_START.is_match(trimmed) && js_len(trimmed) <= CHINESE_HEADER_LENGTH)
}

/// Splits an experience or education section into entries. With bullets, an
/// entry starts at each header line that follows them.
pub(super) fn split_entries(lines: &[String], subject_dated: SubjectDated) -> EntryLines {
    let lines: Vec<String> = lines
        .iter()
        .filter(|line| !js_trim(line).is_empty())
        .cloned()
        .collect();
    if !lines.iter().any(|line| is_bullet(line)) {
        return split_dated(lines, subject_dated);
    }
    let mut entries = EntryLines::new();
    let mut current: Vec<String> = Vec::new();
    let mut seen_bullet = false;
    for line in lines {
        let bullet = is_bullet(&line);
        if !bullet && seen_bullet && !current.is_empty() && looks_like_entry_header(&line) {
            let titled =
                is_date_only(&line) && current.last().is_some_and(|above| !is_bullet(above));
            let title = if titled { current.pop() } else { None };
            close(&mut entries, std::mem::take(&mut current));
            current.extend(title);
            seen_bullet = false;
        }
        seen_bullet |= bullet;
        current.push(line);
    }
    close(&mut entries, current);
    entries
}

/// The items of a list that commas or bullets part.
pub(super) fn split_items(lines: &[String]) -> Vec<String> {
    lines
        .iter()
        .flat_map(|line| line.split([',', ';', '•', '·', '|']))
        .map(|item| js_trim(without_bullet(item)))
        .filter(|item| !item.is_empty())
        .map(str::to_owned)
        .collect()
}
