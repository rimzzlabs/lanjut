//! Lines of text as plain and rich field values, with their links. It mirrors
//! `packages/resume/src/import/parse-rich-lines.ts`.

use std::collections::HashSet;
use std::sync::LazyLock;

use regex::Regex;
use serde_json::{Value, json};

use super::js::{re, words};
use super::urls::{PdfLink, find_urls, is_url_token};
use crate::links::safe_href;
use crate::model::empty_rich;
use crate::text::{js_len, js_trim};

pub(super) static BULLET: LazyLock<Regex> = LazyLock::new(|| re(r"^\s*[•·▪◦●*\-–—]\s+"));
static LABEL_PREFIX: LazyLock<Regex> = LazyLock::new(|| re(r"^\p{L}[\p{L} ]{0,23}:\s*"));
static SEPARATOR: LazyLock<Regex> = LazyLock::new(|| re(r"\s*[|•·,;]\s*"));
static TOKEN_GAP: LazyLock<Regex> = LazyLock::new(|| re(r"[\s|•·,;]+"));

pub(super) fn is_bullet(line: &str) -> bool {
    BULLET.is_match(line)
}

pub(super) fn without_bullet(line: &str) -> &str {
    BULLET.find(line).map_or(line, |found| &line[found.end()..])
}

/// What counts as a link in a line. In the header, a link label alone and a
/// bare domain stand for links. In a section they do not.
#[derive(Default)]
pub(super) struct LinkRules {
    pub labels: HashSet<String>,
    pub bare_domains: bool,
}

pub(super) static SECTION_RULES: LazyLock<LinkRules> = LazyLock::new(LinkRules::default);

fn parts<'a>(text: &'a str, separator: &'a Regex) -> impl Iterator<Item = &'a str> {
    separator
        .split(text)
        .map(js_trim)
        .filter(|part| !part.is_empty())
}

pub(super) fn tokens(line: &str) -> impl Iterator<Item = &str> {
    parts(line, &TOKEN_GAP)
}

/// Whether a line holds only links, so that it is never text to show.
pub(super) fn is_link_line(line: &str, rules: &LinkRules) -> bool {
    let line = js_trim(without_bullet(line));
    let body = LABEL_PREFIX
        .find(line)
        .map_or(line, |prefix| &line[prefix.end()..]);
    let is_url = |token: &str| is_url_token(token, rules.bare_domains);
    if tokens(body).next().is_none() {
        return false;
    }
    tokens(body).all(is_url)
        || parts(body, &SEPARATOR).all(|part| rules.labels.contains(part) || is_url(part))
}

struct Span {
    start: usize,
    end: usize,
    href: String,
}

fn span_of(text: &str, words: &str, url: &str) -> Option<Span> {
    let start = text.find(words)?;
    let href = safe_href(url)?;
    Some(Span {
        start,
        end: start + words.len(),
        href,
    })
}

/// A longer label is the whole line read as one run, not the linked words.
const MAX_LABEL_WORDS: usize = 5;

fn label_span(text: &str, link: &PdfLink) -> Option<Span> {
    let count = words(&link.label).count();
    let fits = (1..=MAX_LABEL_WORDS).contains(&count)
        // A piece of an address, which the address itself already links.
        && !link.label.contains(['/', ':', '@'])
        && js_len(&link.label) < js_len(text);
    fits.then(|| span_of(text, &link.label, &link.url))?
}

/// Spans in reading order without overlaps: the first one to start wins.
fn link_spans(text: &str, links: &[PdfLink]) -> Vec<Span> {
    let urls = find_urls(text);
    let mut spans: Vec<Span> = urls
        .iter()
        .filter_map(|url| span_of(text, url, url))
        .chain(links.iter().filter_map(|link| label_span(text, link)))
        .collect();
    spans.sort_by_key(|span| span.start);
    let mut end = 0;
    spans.retain(|span| {
        let free = span.start >= end;
        if free {
            end = span.end;
        }
        free
    });
    spans
}

fn inline_runs(text: &str, links: &[PdfLink]) -> Vec<Value> {
    let mut nodes = Vec::new();
    let mut from = 0;
    let push_text = |nodes: &mut Vec<Value>, piece: &str| {
        if !piece.is_empty() {
            nodes.push(json!({ "type": "text", "text": piece }));
        }
    };
    for span in link_spans(text, links) {
        push_text(&mut nodes, &text[from..span.start]);
        nodes.push(json!({
            "type": "text",
            "text": text[span.start..span.end],
            "marks": [{ "type": "link", "attrs": { "href": span.href } }],
        }));
        from = span.end;
    }
    push_text(&mut nodes, &text[from..]);
    nodes
}

fn paragraph(text: &str, links: &[PdfLink]) -> Value {
    json!({ "type": "paragraph", "content": inline_runs(js_trim(text), links) })
}

/// Bulleted lines one after another become one list, and each other line a
/// paragraph. Addresses and the labels of the PDF's links keep their link.
pub(super) fn rich_from_lines(lines: &[String], links: &[PdfLink]) -> Value {
    fn flush(content: &mut Vec<Value>, items: &mut Vec<Value>) {
        if !items.is_empty() {
            content.push(json!({ "type": "bulletList", "content": std::mem::take(items) }));
        }
    }
    let mut content = Vec::new();
    let mut items = Vec::new();
    for line in non_empty(lines) {
        if is_bullet(line) {
            let item = paragraph(without_bullet(line), links);
            items.push(json!({ "type": "listItem", "content": [item] }));
        } else {
            flush(&mut content, &mut items);
            content.push(paragraph(line, links));
        }
    }
    flush(&mut content, &mut items);
    if content.is_empty() {
        return empty_rich();
    }
    json!({ "type": "doc", "content": content })
}

/// The lines trimmed, without the empty ones.
pub(super) fn non_empty(lines: &[String]) -> impl Iterator<Item = &str> {
    lines
        .iter()
        .map(|line| js_trim(line))
        .filter(|line| !line.is_empty())
}
