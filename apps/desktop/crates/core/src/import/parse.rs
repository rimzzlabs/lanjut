//! Extracted text as a résumé: joins the wrapped lines, and splits them into
//! the header and the sections. It mirrors `packages/resume/src/import/parse.ts`.

use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;

use regex::Regex;

use super::entry_split::has_dates;
use super::header::{fill_header, is_contact_line};
use super::headings::{Heading, detect_heading};
use super::js::re;
use super::rich_lines::{LinkRules, SECTION_RULES, is_bullet, is_link_line};
use super::sections::{Block, Context, fill_block};
use super::{Extracted, Imported, Options};
use crate::model::Resume;
use crate::registry::SectionKind;
use crate::text::js_trim;

type Styles = HashMap<String, String>;

static WRAPPED_PERCENT: LazyLock<Regex> = LazyLock::new(|| re(r"^\d[\d\s.,]*%"));

// A line that ends in one of these words goes on, whatever comes next.
static JOINING_END: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"(?:^|\s)(?:and|or|of|the|to|for|with|in|on|by|dan|atau|untuk|dengan|di|ke|dari|yang|y|o|e|de|del|la|el|los|las|en|con|para|por|et|ou|du|des|le|les|und|oder|mit|für|von|der|die|das|den|zu|im|sowie|da|do|dos|no|na|em|com)$",
    )
});

static HAN: LazyLock<Regex> = LazyLock::new(|| re(r"\p{Script=Han}"));
static LOWER_START: LazyLock<Regex> = LazyLock::new(|| re(r"^\p{Ll}"));
static CAPITAL: LazyLock<Regex> = LazyLock::new(|| re(r"\p{Lu}"));

/// A Chinese character or full-width punctuation. The web app looks at one
/// UTF-16 unit, so a rare character of two units does not count.
fn is_cjk(c: Option<char>) -> bool {
    c.is_some_and(|c| {
        matches!(c, '\u{3000}'..='\u{303f}' | '\u{ff00}'..='\u{ffef}')
            || (c.len_utf16() == 1 && HAN.is_match(c.encode_utf8(&mut [0; 4])))
    })
}

/// A Chinese line with this many characters ran to the margin.
const CHINESE_FULL_LINE: usize = 30;

fn is_chinese_wrap(prev: &str, line: &str) -> bool {
    is_cjk(prev.chars().next_back())
        && !has_dates(prev)
        && (is_bullet(prev)
            || (is_cjk(line.chars().next()) && HAN.find_iter(prev).count() >= CHINESE_FULL_LINE))
        && detect_heading(line, false).is_none()
}

/// Section headings that only a German résumé uses.
const GERMAN_HEADINGS: [&str; 8] = [
    "berufserfahrung",
    "beruflicher werdegang",
    "ausbildung",
    "kenntnisse",
    "sprachen",
    "sprachkenntnisse",
    "praktika",
    "zertifikate",
];

fn is_german(lines: &[&str]) -> bool {
    lines
        .iter()
        .any(|line| GERMAN_HEADINGS.contains(&line.to_lowercase().as_str()))
}

fn style_of<'a>(styles: &'a Styles, line: &str) -> Option<&'a str> {
    let style = styles.get(line)?.as_str();
    (!style.is_empty()).then_some(style)
}

const DASHES: [char; 3] = ['-', '–', '—'];

struct Wrapping<'a> {
    labels: &'a HashSet<String>,
    styles: &'a Styles,
    /// German starts every noun with a capital, so a capital can go on.
    german: bool,
}

impl Wrapping<'_> {
    /// Whether a line goes on from the one before it. `above` is that line as
    /// the page prints it, before any join.
    fn continues(&self, prev: &str, above: &str, line: &str) -> bool {
        let is_heading = || detect_heading(line, false).is_some();
        if is_bullet(line)
            || has_dates(line)
            || is_contact_line(line)
            || is_link_line(line, &SECTION_RULES)
            || self.labels.contains(line)
            || detect_heading(prev, false).is_some()
            || prev.ends_with(['.', '!', '?', ':', '。', '！', '？', '：'])
        {
            return false;
        }
        // A bullet that wraps goes on in its own font and size.
        let same_style = || {
            style_of(self.styles, above).is_some_and(|own| style_of(self.styles, line) == Some(own))
        };
        LOWER_START.is_match(line)
            || is_chinese_wrap(prev, line)
            || WRAPPED_PERCENT.is_match(line)
            || (JOINING_END.is_match(prev) && !is_heading())
            || (is_bullet(prev)
                && (line.starts_with(|c: char| c.is_ascii_digit())
                    || ((self.german || same_style()) && !is_heading())))
            || prev.ends_with(DASHES)
    }
}

/// Rejoins the lines that a page wrapped.
fn reassemble(
    text: &str,
    labels: &HashSet<String>,
    keeps_hyphens: bool,
    styles: &Styles,
) -> Vec<String> {
    let lines: Vec<&str> = text
        .split('\n')
        .map(js_trim)
        .filter(|line| !line.is_empty())
        .collect();
    let wrapping = Wrapping {
        labels,
        styles,
        german: is_german(&lines),
    };
    let mut joined: Vec<String> = Vec::new();
    for (index, line) in lines.iter().enumerate() {
        let above = index.checked_sub(1).map_or("", |above| lines[above]);
        let previous = joined
            .last_mut()
            .filter(|prev| wrapping.continues(prev, above, line));
        let Some(prev) = previous else {
            joined.push((*line).into());
            continue;
        };
        if prev.ends_with(DASHES) {
            // A word split by hyphenation goes on in lowercase. Lanjut never
            // hyphenates, so in its PDFs every hyphen is text.
            let starts_capital = line.chars().next().is_some_and(is_capital);
            if !keeps_hyphens && !starts_capital {
                prev.pop();
            }
        } else if !(is_cjk(prev.chars().next_back()) && is_cjk(line.chars().next())) {
            prev.push(' ');
        }
        prev.push_str(line);
    }
    joined
}

fn is_capital(c: char) -> bool {
    CAPITAL.is_match(c.encode_utf8(&mut [0; 4]))
}

struct BlockRules<'a> {
    links: LinkRules,
    styles: &'a Styles,
    /// The font and size of the headings that the dictionary knows.
    known_style: Option<String>,
    /// The same, when it marks a heading by itself.
    heading_style: Option<String>,
}

/// The most common value, and the first one of several.
fn most_common<'a>(values: impl Iterator<Item = &'a str>) -> Option<&'a str> {
    let mut counts: Vec<(&str, usize)> = Vec::new();
    for value in values {
        match counts.iter_mut().find(|(known, _)| *known == value) {
            Some((_, count)) => *count += 1,
            None => counts.push((value, 1)),
        }
    }
    let most = counts.iter().map(|(_, count)| *count).max()?;
    let first = counts.into_iter().find(|(_, count)| *count == most)?;
    Some(first.0)
}

fn size_of(style: &str) -> f64 {
    let size = style.rsplit(' ').next().unwrap_or("");
    size.parse().unwrap_or(0.0)
}

impl<'a> BlockRules<'a> {
    fn new(lines: &[String], labels: HashSet<String>, styles: &'a Styles) -> Self {
        let headings: Vec<&str> = lines
            .iter()
            .map(String::as_str)
            .filter(|line| {
                detect_heading(line, false)
                    .is_some_and(|heading| heading.kind != SectionKind::Custom && !heading.partial)
            })
            .collect();
        let style = |line: &str| styles.get(js_trim(line)).map(String::as_str);
        let known = headings.iter().filter_map(|line| style(line));
        let known_style = most_common(known.filter(|style| !style.is_empty()));
        // Headings in capitals need no style, because an unknown one is in
        // capitals too. Only a style larger than the body text counts.
        let in_capitals = headings
            .iter()
            .all(|line| CAPITAL.is_match(line) && line.to_uppercase() == **line);
        let body = most_common(lines.iter().filter_map(|line| style(line)));
        let heading_style = most_common(headings.iter().filter_map(|line| style(line)))
            .filter(|_| !in_capitals)
            .filter(|style| body.is_some_and(|body| size_of(style) > size_of(body)));
        Self {
            links: LinkRules {
                labels,
                bare_domains: true,
            },
            styles,
            known_style: known_style.map(str::to_owned),
            heading_style: heading_style.map(str::to_owned),
        }
    }

    /// The heading that a line is in its place. A line of contacts, one with
    /// dates, or one that is all a link's text is an entry and no heading.
    fn heading_of(&self, line: &str, seen_known: bool) -> Option<Heading> {
        if is_contact_line(line) || is_link_line(line, &self.links) {
            return None;
        }
        let own = self.styles.get(js_trim(line));
        let styled = self.heading_style.is_some() && own == self.heading_style.as_ref();
        let heading = detect_heading(line, styled)?;
        // A heading word in a longer line is a heading only when the line is
        // set like the known headings.
        let own_style = own.filter(|style| !style.is_empty());
        let set_apart = self.known_style.is_some()
            && own_style.is_some()
            && own_style != self.known_style.as_ref();
        if heading.partial && set_apart {
            return None;
        }
        if heading.kind != SectionKind::Custom {
            return Some(heading);
        }
        // Before the first known section, a line in capitals is the name.
        let is_entry = has_dates(line) || self.links.labels.contains(js_trim(line));
        (seen_known && !is_entry).then_some(heading)
    }
}

fn split_blocks(lines: &[String], rules: &BlockRules) -> Vec<Block> {
    let mut done = Vec::new();
    let mut open = Block {
        heading: None,
        lines: Vec::new(),
    };
    let mut seen_known = false;
    for line in lines {
        let open_kind = open.heading.as_ref().map(|heading| heading.kind);
        // "Bahasa Jepang" in a languages list only repeats the heading word.
        let heading = rules
            .heading_of(line, seen_known)
            .filter(|heading| !(heading.partial && open_kind == Some(heading.kind)));
        let Some(heading) = heading else {
            open.lines.push(line.clone());
            continue;
        };
        seen_known |= heading.kind != SectionKind::Custom;
        let next = Block {
            heading: Some(heading),
            lines: Vec::new(),
        };
        done.push(std::mem::replace(&mut open, next));
    }
    done.push(open);
    done
}

/// The text that a PDF gave as a résumé. What finds no place is a leftover,
/// never a guess.
pub fn parse_text(extracted: &Extracted, options: &Options) -> Imported {
    let mut resume = Resume::blank(&options.title);
    resume.language.clone_from(&options.language);
    resume.template_id.clone_from(&options.template_id);
    let links = &extracted.links;
    let labels: HashSet<String> = links
        .iter()
        .filter(|link| !link.label.is_empty())
        .map(|link| link.label.clone())
        .collect();
    let styles = &extracted.line_styles;
    let lines = reassemble(&extracted.text, &labels, extracted.source.is_some(), styles);
    let blocks = split_blocks(&lines, &BlockRules::new(&lines, labels, styles));
    let preamble = blocks.first().map_or(&[][..], |block| &block.lines);
    let header = fill_header(&mut resume.header, preamble, &extracted.text, links);
    let context = Context {
        links,
        header_urls: header.urls,
        source: extracted.source,
    };
    let mut leftovers = header.leftovers;
    for block in &blocks {
        fill_block(&mut resume, &mut leftovers, block, &context);
    }
    Imported { resume, leftovers }
}
