//! The Markdown dialect of the interchange, and of the rich text fields in the
//! editor: bold, italic, lists, and links, and nothing else. It mirrors
//! `packages/resume/src/interchange/markdown.ts`, so a text that one app writes
//! reads the same in the other.

use serde_json::{Value, json};

use crate::links::safe_href;
use crate::list_lines::ListStyle;
use crate::list_read::read_blocks;
use crate::model::empty_rich;
use crate::rich::{RichBlock, Run, block_of, blocks_of};
use crate::text::{is_js_space, js_trim};

fn escape(text: &str, special: &[char]) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        if special.contains(&c) {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

fn run_markdown(run: &Run) -> String {
    // Emphasis markers must touch text, so the white space at the edges of a
    // run moves outside them.
    let core = js_trim(&run.text);
    if core.is_empty() {
        return run.text.clone();
    }
    let start = run.text.len() - run.text.trim_start_matches(is_js_space).len();
    let (lead, tail) = (&run.text[..start], &run.text[start + core.len()..]);
    let mut text = escape(core, &['\\', '*', '[', ']']);
    if run.italic {
        text = format!("*{text}*");
    }
    if run.bold {
        text = format!("**{text}**");
    }
    if let Some(href) = &run.href {
        text = format!("[{text}]({})", escape(href, &['\\', ')']));
    }
    format!("{lead}{text}{tail}")
}

fn runs_markdown(runs: &[Run]) -> String {
    let text: String = runs.iter().map(run_markdown).collect();
    js_trim(&text).to_owned()
}

/// Escapes the start of a paragraph that would read back as a list item.
fn guard_line_start(line: String) -> String {
    let mut chars = line.chars();
    if chars.next() == Some('-') && chars.next().is_some_and(is_js_space) {
        return format!("\\{line}");
    }
    let digits = line.bytes().take_while(u8::is_ascii_digit).count();
    let mut rest = line[digits..].chars();
    let marked = matches!(rest.next(), Some('.' | ')')) && rest.next().is_some_and(is_js_space);
    if digits > 0 && marked {
        return format!("{}\\{}", &line[..digits], &line[digits..]);
    }
    line
}

fn paragraph_markdown(runs: &[Run]) -> String {
    guard_line_start(runs_markdown(runs))
}

const LISTS: ListStyle = ListStyle {
    text: runs_markdown,
    paragraph: paragraph_markdown,
    alternates: false,
};

fn block_markdown(block: &RichBlock) -> String {
    match block {
        RichBlock::Paragraph(runs) => paragraph_markdown(runs),
        RichBlock::List(list) => LISTS.list(list, false).join("\n"),
    }
}

pub(crate) fn blocks_markdown(blocks: &[RichBlock]) -> String {
    let blocks: Vec<_> = blocks.iter().map(block_markdown).collect();
    blocks.join("\n\n")
}

pub fn to_markdown(doc: Option<&Value>) -> String {
    blocks_markdown(&blocks_of(doc))
}

#[derive(Clone, Default)]
struct Marks {
    bold: bool,
    italic: bool,
    href: Option<String>,
}

/// The first occurrence of `delimiter` at or after `from` with no backslash.
fn find(src: &[char], delimiter: &[char], from: usize) -> Option<usize> {
    let mut i = from;
    while i + delimiter.len() <= src.len() {
        if src[i] == '\\' {
            i += 2;
            continue;
        }
        if src[i..].starts_with(delimiter) {
            return Some(i);
        }
        i += 1;
    }
    None
}

fn unescape(src: &[char]) -> String {
    let mut out = String::new();
    let mut i = 0;
    while i < src.len() {
        if src[i] == '\\' && src.get(i + 1).is_some_and(char::is_ascii_punctuation) {
            i += 1;
        }
        out.push(src[i]);
        i += 1;
    }
    out
}

fn push_piece(runs: &mut Vec<Run>, text: &mut String, marks: &Marks) {
    if text.is_empty() {
        return;
    }
    let text = std::mem::take(text);
    let href = marks.href.clone().filter(|href| !href.is_empty());
    if let Some(last) = runs.last_mut()
        && last.bold == marks.bold
        && last.italic == marks.italic
        && last.href == href
    {
        last.text.push_str(&text);
        return;
    }
    runs.push(Run {
        text,
        bold: marks.bold,
        italic: marks.italic,
        href,
    });
}

/// The span an emphasis marker opens at `at`: the marker's length and where
/// its closing marker starts. The longest marker wins.
fn emphasis_at(src: &[char], at: usize) -> Option<(usize, usize)> {
    (1..=3).rev().find_map(|length| {
        let marker = ['*'; 3];
        let marker = &marker[..length];
        if !src[at..].starts_with(marker) {
            return None;
        }
        find(src, marker, at + length).map(|close| (length, close))
    })
}

fn link_at(src: &[char], at: usize) -> Option<(usize, usize)> {
    let close = find(src, &[']'], at + 1)?;
    if src.get(close + 1) != Some(&'(') {
        return None;
    }
    Some((close, find(src, &[')'], close + 2)?))
}

fn parse_segment(src: &[char], marks: &Marks, runs: &mut Vec<Run>) {
    let mut buffer = String::new();
    let mut i = 0;
    while i < src.len() {
        let c = src[i];
        if c == '\\' && src.get(i + 1).is_some_and(char::is_ascii_punctuation) {
            buffer.push(src[i + 1]);
            i += 2;
            continue;
        }
        if c == '*'
            && let Some((length, close)) = emphasis_at(src, i)
        {
            push_piece(runs, &mut buffer, marks);
            let inner = Marks {
                bold: marks.bold || length >= 2,
                italic: marks.italic || length != 2,
                href: marks.href.clone(),
            };
            parse_segment(&src[i + length..close], &inner, runs);
            i = close + length;
            continue;
        }
        if c == '['
            && let Some((close, end)) = link_at(src, i)
        {
            push_piece(runs, &mut buffer, marks);
            let inner = Marks {
                href: safe_href(&unescape(&src[close + 2..end])),
                ..marks.clone()
            };
            parse_segment(&src[i + 1..close], &inner, runs);
            i = end + 1;
            continue;
        }
        buffer.push(c);
        i += 1;
    }
    push_piece(runs, &mut buffer, marks);
}

fn parse_inline(text: &str) -> Vec<Run> {
    let src: Vec<char> = text.chars().collect();
    let mut runs = Vec::new();
    parse_segment(&src, &Marks::default(), &mut runs);
    runs
}

pub fn parse_blocks(text: &str) -> Vec<RichBlock> {
    read_blocks(text, parse_inline)
}

fn text_node(run: &Run) -> Value {
    let mut marks = Vec::new();
    if run.bold {
        marks.push(json!({ "type": "bold" }));
    }
    if run.italic {
        marks.push(json!({ "type": "italic" }));
    }
    if let Some(href) = &run.href {
        marks.push(json!({ "type": "link", "attrs": { "href": href } }));
    }
    if marks.is_empty() {
        return json!({ "type": "text", "text": run.text });
    }
    json!({ "type": "text", "text": run.text, "marks": marks })
}

pub(crate) fn paragraph_node(runs: &[Run]) -> Value {
    let content: Vec<_> = runs.iter().map(text_node).collect();
    json!({ "type": "paragraph", "content": content })
}

/// The editor of the web app starts each item with a paragraph, also an item
/// with no text.
fn item_node(item: &[RichBlock]) -> Value {
    let mut content: Vec<_> = item.iter().map(block_node).collect();
    if !matches!(item.first(), Some(RichBlock::Paragraph(_))) {
        content.insert(0, json!({ "type": "paragraph" }));
    }
    json!({ "type": "listItem", "content": content })
}

fn block_node(block: &RichBlock) -> Value {
    let list = match block {
        RichBlock::Paragraph(runs) => return paragraph_node(runs),
        RichBlock::List(list) => list,
    };
    let kind = if list.ordered {
        "orderedList"
    } else {
        "bulletList"
    };
    let items: Vec<_> = list.items.iter().map(|item| item_node(item)).collect();
    if list.start == 1 {
        return json!({ "type": kind, "content": items });
    }
    json!({ "type": kind, "attrs": { "start": list.start }, "content": items })
}

pub fn from_markdown(text: &str) -> Value {
    let content: Vec<_> = parse_blocks(text).iter().map(block_node).collect();
    if content.is_empty() {
        return empty_rich();
    }
    json!({ "type": "doc", "content": content })
}

/// The document that an edit of `current` as Markdown gives.
///
/// Blocks that read the same as before keep their own node, so an edit of one
/// paragraph never drops a mark or an attribute that the dialect cannot write
/// from the paragraphs around it.
pub fn edit_markdown(current: Option<&Value>, text: &str) -> Value {
    let mut next = from_markdown(text);
    let Some(old) = current
        .and_then(|doc| doc.get("content"))
        .and_then(Value::as_array)
    else {
        return next;
    };
    let old: Vec<_> = old.iter().filter(|node| block_of(node).is_some()).collect();
    if let Some(content) = next.get_mut("content").and_then(Value::as_array_mut) {
        keep_unchanged(&old, content);
    }
    next
}

/// Puts the old node back for each block at the start and at the end that
/// reads the same.
pub(crate) fn keep_unchanged(old: &[&Value], content: &mut [Value]) {
    let read = |node: &Value| block_of(node).as_ref().map(block_markdown);
    let before: Vec<_> = old.iter().map(|node| read(node)).collect();
    let new: Vec<_> = content.iter().map(read).collect();
    let shortest = new.len().min(old.len());
    let head = (0..shortest).take_while(|i| new[*i] == before[*i]).count();
    let tail = (0..shortest - head)
        .take_while(|i| new[new.len() - 1 - i] == before[old.len() - 1 - i])
        .count();
    for (new, old) in content.iter_mut().zip(old).take(head) {
        *new = (*old).clone();
    }
    for i in 0..tail {
        content[new.len() - 1 - i] = old[old.len() - 1 - i].clone();
    }
}
