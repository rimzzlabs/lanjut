//! An answer goes from the reporter to a public issue that carries the
//! maintainer's name. So it is never passed on as Markdown: it is read into the
//! lines below and written again from them. As `feedback-safe-text.ts` does it.

use std::sync::LazyLock;

use regex::Regex;

use super::inline::{Chunk, Segment, chunks_of, clean_text, line_markdown, line_text};
use crate::text::js_trim;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SafeLine {
    /// "-" or "1." for a list item.
    pub marker: Option<String>,
    /// How many list items the line sits in.
    pub depth: usize,
    pub segments: Vec<Segment>,
}

#[derive(Clone, Copy, Default, PartialEq)]
struct Marks {
    bold: bool,
    italic: bool,
    underline: bool,
}

struct Run {
    marks: Marks,
    text: String,
    is_address: bool,
}

const MAX_DEPTH: usize = 5;
/// The web form indents a nested block by three spaces.
const INDENT: usize = 3;

static ITEM: LazyLock<Regex> = LazyLock::new(|| {
    let source = r"^( *)(-|[0-9]{1,9}\.) +([^\t-\r \x{a0}\x{1680}\x{2000}-\x{200a}\x{2028}\x{2029}\x{202f}\x{205f}\x{3000}\x{feff}].*)$";
    Regex::new(source).expect("the pattern is valid")
});

/// In order: an escaped character, a link, a mark, and any other text.
static TOKENS: LazyLock<Regex> = LazyLock::new(|| {
    let source = r"(?s)\\([!-/:-@\[-`{-~])|\[((?:\\.|[^\\\[\]])*)\]\(<([^<>]*)>\)|(\*\*|_|</?ins>)|[^\\*_<\[]+|.";
    Regex::new(source).expect("the pattern is valid")
});

/// A label cannot hide an address: the address follows it, as text.
fn push_link(runs: &mut Vec<Run>, label: &str, address: &str, marks: Marks) {
    let shown = runs_of(label, marks);
    let text: String = shown.iter().map(|run| run.text.as_str()).collect();
    let text = js_trim(&text);
    let link = |marks| Run {
        marks,
        text: address.into(),
        is_address: true,
    };
    if text.is_empty() || text == address {
        runs.push(link(marks));
        return;
    }
    let plain = |text: &str| Run {
        marks: Marks::default(),
        text: text.into(),
        is_address: false,
    };
    runs.extend(shown);
    runs.extend([plain(" ("), link(Marks::default()), plain(")")]);
}

fn runs_of(line: &str, mut marks: Marks) -> Vec<Run> {
    let mut runs = Vec::new();
    for token in TOKENS.captures_iter(line) {
        if let Some(mark) = token.get(4) {
            match mark.as_str() {
                "**" => marks.bold = !marks.bold,
                "_" => marks.italic = !marks.italic,
                tag => marks.underline = tag == "<ins>",
            }
        } else if let (Some(label), Some(address)) = (token.get(2), token.get(3)) {
            push_link(&mut runs, label.as_str(), js_trim(address.as_str()), marks);
        } else {
            let text = token.get(1).map_or(&token[0], |escaped| escaped.as_str());
            runs.push(Run {
                marks,
                text: text.into(),
                is_address: false,
            });
        }
    }
    runs
}

/// Neighbours with one look become one run. Without this, `\@name` would be two
/// runs, and neither would look like a mention.
fn segments_of(line: &str) -> Vec<Segment> {
    let mut joined: Vec<Run> = Vec::new();
    for run in runs_of(line, Marks::default()) {
        match joined.last_mut() {
            Some(last) if last.marks == run.marks && !last.is_address && !run.is_address => {
                last.text.push_str(&run.text);
            }
            _ => joined.push(run),
        }
    }
    let segments = joined.into_iter().map(|run| Segment {
        bold: run.marks.bold,
        italic: run.marks.italic,
        underline: run.marks.underline,
        chunks: if run.is_address && !run.text.is_empty() {
            vec![Chunk::code(&run.text)]
        } else {
            chunks_of(&run.text)
        },
    });
    segments
        .filter(|segment| !segment.text().is_empty())
        .collect()
}

fn read_line(line: &str) -> SafeLine {
    let depth = |spaces: usize| (spaces / INDENT).min(MAX_DEPTH);
    match ITEM.captures(line) {
        Some(item) => SafeLine {
            marker: Some(item[2].into()),
            depth: depth(item[1].len()),
            segments: segments_of(&item[3]),
        },
        None => SafeLine {
            marker: None,
            depth: depth(line.len() - line.trim_start_matches(' ').len()),
            segments: segments_of(js_trim(line)),
        },
    }
}

fn read_lines(text: &str, read: impl Fn(&str) -> SafeLine) -> Vec<SafeLine> {
    let clean = clean_text(text);
    let lines = js_trim(&clean).split('\n').map(read);
    // An item with no text goes: under a paragraph it would make a heading.
    lines
        .filter(|line| line.marker.is_none() || !line_text(&line.segments).is_empty())
        .collect()
}

/// An answer in the few marks that the web's rich-text field writes.
pub fn read_marked(markdown: &str) -> Vec<SafeLine> {
    read_lines(markdown, read_line)
}

/// An answer of a plain text field: nothing in it is formatting.
pub fn read_plain(text: &str) -> Vec<SafeLine> {
    read_lines(text, |line| {
        let line = js_trim(line);
        SafeLine {
            segments: if line.is_empty() {
                Vec::new()
            } else {
                vec![Segment::plain(line)]
            },
            ..SafeLine::default()
        }
    })
}

/// The lines as GitHub Markdown.
pub fn lines_to_markdown(lines: &[SafeLine]) -> String {
    let mut written: Vec<String> = Vec::new();
    // The width of each open list marker, from the outside in.
    let mut open: Vec<usize> = Vec::new();
    let mut previous: Option<(usize, bool)> = None;
    let mut is_blank = false;
    for line in lines {
        let text = line_markdown(&line.segments);
        if text.is_empty() {
            is_blank = previous.is_some();
            continue;
        }
        let depth = line.depth.min(open.len());
        open.truncate(depth);
        let indent = " ".repeat(open.iter().sum());
        // Without a blank line, Markdown would join the two in one paragraph.
        let is_apart = match (&line.marker, previous) {
            (_, None) => false,
            (None, Some((level, _))) => level != depth,
            (Some(_), Some((level, was_paragraph))) => was_paragraph && level == depth,
        };
        if is_blank || is_apart {
            written.push(String::new());
        }
        match &line.marker {
            None => written.push(format!("{indent}{text}")),
            Some(marker) => {
                written.push(format!("{indent}{marker} {text}"));
                open.push(marker.len() + 1);
            }
        }
        previous = Some((open.len(), line.marker.is_none()));
        is_blank = false;
    }
    written.join("\n")
}

/// The lines as plain text.
pub fn lines_to_text(lines: &[SafeLine]) -> String {
    let lines = lines.iter().map(|line| {
        let marker = line.marker.as_ref().map(|marker| format!("{marker} "));
        let text = format!(
            "{}{}{}",
            "  ".repeat(line.depth),
            marker.unwrap_or_default(),
            line_text(&line.segments)
        );
        text.trim_end_matches(crate::text::is_js_space).to_owned()
    });
    js_trim(&lines.collect::<Vec<_>>().join("\n")).into()
}
