//! A résumé as the Markdown of the code mode. `docs/markdown-dialect.md`
//! describes the text for people. The writer gives the text of
//! `packages/resume/src/interchange/resume-md-write.ts`, and the rules that it
//! shares with the reader (`resume_md_read.rs`) are those of
//! `resume-md-schema.ts`.

use std::sync::LazyLock;

use regex::Regex;
use serde_json::{Map, Value};

use crate::labels::{LANGUAGES, Labels, labels};
use crate::links::{PLATFORMS, platform_of};
use crate::markdown::parse_blocks;
use crate::registry::{
    CANONICAL_ORDER, CUSTOM_LIST_FIELDS, FieldKind, FieldSchema, HEADER_FIELDS, SectionKind,
};
use crate::rich::{RichBlock, Run};
use crate::text::{is_js_space, js_len, js_trim};

// --- The rules that the writer and the reader share --------------------------

/// Stands for an entry with no title, because an empty heading is no heading.
pub(crate) const EMPTY_HEADING: &str = "-";
const DATES_LABEL: &str = "Dates";

pub(crate) struct EntryShape {
    pub heading: &'static FieldSchema,
    /// The plain fields under the heading, in registry order.
    pub plain: Vec<&'static FieldSchema>,
    pub body: Option<&'static str>,
    pub has_dates: bool,
}

fn fields_of(kind: SectionKind) -> &'static [FieldSchema] {
    if kind == SectionKind::Custom {
        CUSTOM_LIST_FIELDS
    } else {
        kind.fields()
    }
}

/// The first field of each type is its heading.
pub(crate) fn entry_shape(kind: SectionKind) -> EntryShape {
    let fields = fields_of(kind);
    let plain: Vec<_> = fields[1..]
        .iter()
        .filter(|field| field.kind == FieldKind::Plain)
        .collect();
    EntryShape {
        heading: &fields[0],
        has_dates: plain.iter().any(|field| field.key == "startDate"),
        plain,
        body: fields
            .iter()
            .find(|field| field.kind == FieldKind::Rich)
            .map(|field| field.key),
    }
}

/// Lower case, with one space between words.
pub(crate) fn normalize_label(label: &str) -> String {
    label
        .split(is_js_space)
        .filter(|word| !word.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

/// The field that a label names, by its name in the editor or by its key.
fn field_named(fields: &'static [FieldSchema], label: &str) -> Option<&'static str> {
    let plain = || {
        fields
            .iter()
            .rev()
            .filter(|field| field.kind == FieldKind::Plain)
    };
    plain()
        .find(|field| normalize_label(field.label) == label)
        .or_else(|| plain().find(|field| normalize_label(field.key) == label))
        .map(|field| field.key)
}

pub(crate) fn header_field(label: &str) -> Option<&'static str> {
    field_named(HEADER_FIELDS, label)
}

pub(crate) fn entry_field(kind: SectionKind, label: &str) -> Option<&'static str> {
    field_named(fields_of(kind), label)
}

pub(crate) fn link_platform(label: &str) -> Option<&'static str> {
    PLATFORMS
        .iter()
        .rev()
        .find(|item| normalize_label(item.label) == label || item.id == label)
        .map(|item| item.id)
}

pub(crate) fn is_dates_label(label: &str) -> bool {
    label == "dates"
}

/// `Company: Acme` as its label and its value. A line of another shape gives
/// nothing.
pub(crate) fn read_label_line(line: &str) -> Option<(String, String)> {
    let (label, rest) = js_trim(line).split_once(':')?;
    if !(1..=40).contains(&js_len(label)) {
        return None;
    }
    if !rest.is_empty() && !rest.starts_with(is_js_space) {
        return None;
    }
    let value = js_trim(rest);
    if value.contains(['\n', '\r', '\u{2028}', '\u{2029}']) {
        return None;
    }
    Some((normalize_label(label), value.into()))
}

/// Whether a label names a field of the header or of any section, for the
/// syntax colors.
pub fn is_known_label(label: &str) -> bool {
    let label = normalize_label(label);
    is_dates_label(&label)
        || header_field(&label).is_some()
        || link_platform(&label).is_some()
        || CANONICAL_ORDER
            .iter()
            .filter(|kind| **kind != SectionKind::Summary)
            .any(|kind| entry_field(*kind, &label).is_some())
}

/// The first dash with a space on each side: its place and its length.
fn dates_dash(value: &str) -> Option<(usize, usize)> {
    [" - ", " – ", " — "]
        .iter()
        .filter_map(|dash| Some((value.find(dash)?, dash.len())))
        .min()
}

pub(crate) fn split_dates(value: &str) -> (&str, &str) {
    match dates_dash(value) {
        Some((at, length)) => (js_trim(&value[..at]), js_trim(&value[at + length..])),
        None => (js_trim(value), ""),
    }
}

/// The core section that a title names: by its default title, or by its label
/// in any résumé language.
pub(crate) fn type_of_title(title: &str) -> Option<SectionKind> {
    let title = normalize_label(title);
    CANONICAL_ORDER
        .into_iter()
        .rev()
        .filter(|kind| *kind != SectionKind::Custom)
        .find(|kind| {
            normalize_label(kind.default_title()) == title
                || LANGUAGES
                    .iter()
                    .any(|labels| normalize_label(labels.heading(*kind)) == title)
        })
}

#[derive(Default)]
pub(crate) struct SectionHeading {
    pub title: String,
    pub kind: Option<SectionKind>,
    /// Whether a custom section is a list, when the heading says so.
    pub list: Option<bool>,
}

fn read_attribute(word: &str, heading: &mut SectionHeading) -> Option<()> {
    let (name, value) = word.split_once('=')?;
    let value = value
        .strip_prefix('"')
        .map_or(Some(value), |rest| rest.strip_suffix('"'))?;
    match (name, value) {
        ("type", _) => heading.kind = Some(SectionKind::parse(value)?),
        ("variant", "rich") => heading.list = Some(false),
        ("variant", "list") => heading.list = Some(true),
        _ => return None,
    }
    Some(())
}

/// `Work History {type=experience}` as its title and attributes. Braces with
/// any other word in them stay in the title.
pub(crate) fn read_section_heading(text: &str) -> SectionHeading {
    let whole = js_trim(text);
    let read = || {
        let inner = whole.strip_suffix('}')?;
        let open = inner.rfind(['{', '}'])?;
        let title = inner[..open].trim_end_matches(is_js_space);
        if !inner[open..].starts_with('{') || title.contains(['\n', '\r', '\u{2028}', '\u{2029}']) {
            return None;
        }
        let mut heading = SectionHeading {
            title: title.into(),
            ..SectionHeading::default()
        };
        let mut words = inner[open + 1..]
            .split(is_js_space)
            .filter(|word| !word.is_empty())
            .peekable();
        words.peek()?;
        for word in words {
            read_attribute(word, &mut heading)?;
        }
        Some(heading)
    };
    read().unwrap_or_else(|| SectionHeading {
        title: whole.into(),
        ..SectionHeading::default()
    })
}

/// The first name and the last name of a `#` heading: the last word is the
/// last name, and one word alone is the first name.
pub(crate) fn split_name(name: &str) -> (&str, &str) {
    let whole = js_trim(name);
    match whole.rfind(' ') {
        Some(cut) => (js_trim(&whole[..cut]), &whole[cut + 1..]),
        None => (whole, ""),
    }
}

// --- Inline text ------------------------------------------------------------

static WORD: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[\p{L}\p{N}]$").expect("a fixed pattern"));

fn is_word(c: Option<&char>) -> bool {
    // The web app looks at one UTF-16 unit, so a letter of two is no word.
    c.is_some_and(|c| c.len_utf16() == 1 && WORD.is_match(c.encode_utf8(&mut [0; 4])))
}

fn escape_inline(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    for (index, c) in chars.iter().enumerate() {
        let in_word = *c == '_'
            && index > 0
            && is_word(chars.get(index - 1))
            && is_word(chars.get(index + 1));
        if matches!(c, '\\' | '*' | '[' | ']' | '_') && !in_word {
            out.push('\\');
        }
        out.push(*c);
    }
    out
}

/// A line that would read as a heading or a list item gets its marker escaped.
fn guard_line_start(line: String) -> String {
    let ends = |rest: &str| rest.is_empty() || rest.starts_with(is_js_space);
    let hashes = line.bytes().take_while(|b| *b == b'#').count();
    let is_heading = (1..=6).contains(&hashes) && ends(&line[hashes..]);
    let is_bullet = line.strip_prefix(['-', '+']).is_some_and(ends);
    if is_heading || is_bullet {
        return format!("\\{line}");
    }
    let digits = line.bytes().take_while(u8::is_ascii_digit).count();
    let is_number =
        (1..=9).contains(&digits) && line[digits..].strip_prefix(['.', ')']).is_some_and(ends);
    if is_number {
        return format!("{}\\{}", &line[..digits], &line[digits..]);
    }
    line
}

/// A heading drops a closing run of `#`, so that run is escaped.
fn heading_text(text: &str) -> String {
    let text = escape_inline(text);
    let rest = text.trim_end_matches('#');
    if rest.len() < text.len() && (rest.is_empty() || rest.ends_with(is_js_space)) {
        return format!("{rest}\\{}", &text[rest.len()..]);
    }
    text
}

/// White space with a line break in it becomes one space.
pub(crate) fn one_line(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find(is_js_space) {
        let space = &rest[start..];
        let length = space.find(|c| !is_js_space(c)).unwrap_or(space.len());
        out.push_str(&rest[..start]);
        if space[..length].contains('\n') {
            out.push(' ');
        } else {
            out.push_str(&space[..length]);
        }
        rest = &space[length..];
    }
    out.push_str(rest);
    out
}

fn escape_with(text: &str, special: &[char]) -> String {
    text.chars().fold(String::new(), |mut out, c| {
        if special.contains(&c) {
            out.push('\\');
        }
        out.push(c);
        out
    })
}

fn link_target(href: &str) -> String {
    if href.contains(is_js_space) {
        format!("<{}>", escape_with(href, &['\\', '<', '>']))
    } else {
        escape_with(href, &['\\', '(', ')'])
    }
}

fn run_text(run: &Run) -> String {
    // Emphasis must touch its text, so the white space at the edges of a run
    // goes outside it.
    let core = js_trim(&run.text);
    if core.is_empty() {
        return run.text.clone();
    }
    let start = run.text.len() - run.text.trim_start_matches(is_js_space).len();
    let stars = "*".repeat(usize::from(run.italic) + 2 * usize::from(run.bold));
    let mut text = format!("{stars}{}{stars}", escape_inline(core));
    if let Some(href) = &run.href {
        text = format!("[{text}]({})", link_target(href));
    }
    let (lead, tail) = (&run.text[..start], &run.text[start + core.len()..]);
    format!("{lead}{text}{tail}")
}

fn inline_text(runs: &[Run]) -> String {
    let text: String = runs.iter().map(run_text).collect();
    guard_line_start(js_trim(&text).into())
}

/// The blocks of a rich text field, one text each.
fn rich_texts(blocks: &[RichBlock]) -> Vec<String> {
    let mut before = None;
    let mut alternate = false;
    let write = |block: &RichBlock| {
        let RichBlock::List { ordered, items } = block else {
            before = None;
            let RichBlock::Paragraph(runs) = block else {
                return String::new();
            };
            return inline_text(runs);
        };
        // Two lists of one kind in a row would read back as one. A change of
        // marker keeps them apart.
        alternate = before == Some(*ordered) && !alternate;
        before = Some(*ordered);
        let lines: Vec<_> = items
            .iter()
            .enumerate()
            .map(|(index, runs)| {
                let text = inline_text(runs);
                match (*ordered, alternate) {
                    (true, false) => format!("{}. {text}", index + 1),
                    (true, true) => format!("{}) {text}", index + 1),
                    (false, false) => format!("- {text}"),
                    (false, true) => format!("+ {text}"),
                }
            })
            .collect();
        lines.join("\n")
    };
    blocks.iter().map(write).collect()
}

// --- The header and the sections --------------------------------------------

fn text_of<'a>(values: &'a Value, key: &str) -> &'a str {
    values.get(key).and_then(Value::as_str).unwrap_or("")
}

fn field_value(values: &Value, key: &str) -> String {
    js_trim(&one_line(text_of(values, key))).into()
}

fn label_line(label: &str, value: &str) -> String {
    if value.is_empty() {
        return format!("{label}:");
    }
    format!("{label}: {}", escape_inline(value))
}

fn filled_line(label: &str, value: &str) -> Option<String> {
    (!value.is_empty()).then(|| label_line(label, value))
}

fn label_lines(values: &Value, shape: &EntryShape) -> Vec<String> {
    let start = field_value(values, "startDate");
    let end = field_value(values, "endDate");
    // One line holds both dates only when it reads back as these two.
    let joins = !start.is_empty() && !end.is_empty() && dates_dash(&start).is_none();
    shape
        .plain
        .iter()
        .filter_map(|field| match field.key {
            "startDate" if joins => Some(label_line(DATES_LABEL, &format!("{start} - {end}"))),
            "endDate" if joins => None,
            key => filled_line(field.label, &field_value(values, key)),
        })
        .collect()
}

/// Whether the reader would take the first paragraph of the body for a label.
fn starts_like_label(body: &[RichBlock], kind: SectionKind) -> bool {
    let Some(RichBlock::Paragraph(runs)) = body.first() else {
        return false;
    };
    let text: String = runs.iter().map(|run| run.text.as_str()).collect();
    read_label_line(&text)
        .is_some_and(|(label, _)| is_dates_label(&label) || entry_field(kind, &label).is_some())
}

fn entry_blocks(values: &Value, kind: SectionKind) -> Vec<String> {
    let shape = entry_shape(kind);
    let body = shape
        .body
        .map(|key| parse_blocks(text_of(values, key)))
        .unwrap_or_default();
    let title = field_value(values, shape.heading.key);
    let mut head = Vec::new();
    if title.is_empty() {
        head.push(format!("### {EMPTY_HEADING}"));
    } else {
        head.push(format!("### {}", heading_text(&title)));
    }
    if title == EMPTY_HEADING {
        // "-" as a real title needs its label, or it reads back as no title.
        head.push(label_line(shape.heading.label, &title));
    }
    head.extend(label_lines(values, &shape));
    if head.len() == 1 && starts_like_label(&body, kind) {
        // An empty label, so the reader does not take the body for the labels.
        head.extend(shape.plain.first().map(|field| label_line(field.label, "")));
    }
    let mut blocks = vec![head.join("\n")];
    blocks.extend(rich_texts(&body));
    blocks
}

/// Skills and languages take one line each. A name that a line cannot hold
/// takes the form of the other entries.
fn grid_blocks(entries: &[Value], kind: SectionKind) -> Vec<String> {
    let mut blocks = Vec::new();
    let mut lines: Vec<String> = Vec::new();
    for values in entries {
        let name = field_value(values, "name");
        if name.is_empty() || name.contains(": ") {
            if !lines.is_empty() {
                blocks.push(std::mem::take(&mut lines).join("\n"));
            }
            blocks.extend(entry_blocks(values, kind));
            continue;
        }
        let level = field_value(values, "level");
        let text = if level.is_empty() {
            name
        } else {
            format!("{name}: {level}")
        };
        lines.push(format!("- {}", guard_line_start(escape_inline(&text))));
    }
    if !lines.is_empty() {
        blocks.push(lines.join("\n"));
    }
    blocks
}

fn heading_attributes(title: &str, kind: SectionKind, is_empty_list: bool) -> &'static str {
    // The fixed heading of a core section always names its type.
    if kind != SectionKind::Custom {
        return "";
    }
    // Braces at the end of a title that read as attributes need real ones
    // after them.
    let is_ambiguous = read_section_heading(title).title != title;
    let named = type_of_title(title);
    match (named.is_some() || is_ambiguous, is_empty_list) {
        (true, true) => " {type=custom variant=list}",
        (true, false) => " {type=custom}",
        (false, true) => " {variant=list}",
        (false, false) => "",
    }
}

fn section_blocks(section: &Value, words: &Labels) -> Vec<String> {
    let Some(kind) = SectionKind::parse(text_of(section, "type")) else {
        return Vec::new();
    };
    let title = match text_of(section, "title") {
        _ if kind != SectionKind::Custom => words.heading(kind),
        "" => kind.default_title(),
        title => title,
    };
    let is_list = text_of(section, "variant") == "list";
    let entries = section
        .get("entries")
        .and_then(Value::as_array)
        .map_or(&[][..], Vec::as_slice);
    let attributes = heading_attributes(title, kind, is_list && entries.is_empty());
    let mut blocks = vec![format!("## {}{attributes}", heading_text(title))];
    if kind == SectionKind::Summary || (kind == SectionKind::Custom && !is_list) {
        blocks.extend(rich_texts(&parse_blocks(text_of(section, "body"))));
    } else if kind.is_grid() {
        blocks.extend(grid_blocks(entries, kind));
    } else {
        blocks.extend(entries.iter().flat_map(|values| entry_blocks(values, kind)));
    }
    blocks
}

fn header_block(header: &Value) -> Option<String> {
    let first = field_value(header, "firstName");
    let last = field_value(header, "lastName");
    let name = format!("{first} {last}");
    let name = js_trim(&name);
    let mut lines = Vec::new();
    if !name.is_empty() {
        lines.push(format!("# {}", heading_text(name)));
    }
    let splits_back = split_name(name) == (first.as_str(), last.as_str());
    let links = header.get("links").and_then(Value::as_array);
    for field in HEADER_FIELDS {
        let value = field_value(header, field.key);
        if matches!(field.key, "firstName" | "lastName") {
            if !splits_back {
                lines.push(label_line(field.label, &value));
            }
            continue;
        }
        if field.key == "city" {
            lines.extend(links.into_iter().flatten().filter_map(|link| {
                let platform = platform_of(text_of(link, "platform"))?;
                filled_line(platform.label, &field_value(link, "url"))
            }));
        }
        lines.extend(filled_line(field.label, &value));
    }
    (!lines.is_empty()).then(|| lines.join("\n"))
}

/// The header and the sections of an interchange document as Markdown. The
/// settings are not part of the text.
pub fn write(document: &Value) -> String {
    let empty = Value::Object(Map::new());
    let header = document.get("header").unwrap_or(&empty);
    let sections = document.get("sections").and_then(Value::as_array);
    let sections = sections.into_iter().flatten();
    let words = labels(document["language"].as_str().unwrap_or("en"));
    let blocks: Vec<_> = header_block(header)
        .into_iter()
        .chain(sections.flat_map(|section| section_blocks(section, words)))
        .collect();
    if blocks.is_empty() {
        return String::new();
    }
    format!("{}\n", blocks.join("\n\n"))
}
