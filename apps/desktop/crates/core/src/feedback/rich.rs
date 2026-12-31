//! A long answer as the Markdown that the web's form sends, as
//! `feedback-markdown.ts` writes it.

use std::sync::LazyLock;

use regex::Regex;

use crate::rich_edit::{Kind, RichText, Style};
use crate::text::js_trim;

const INDENT: &str = "   ";

/// A paragraph that starts like the item of a list.
static ITEM_START: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(?:([-+])|([0-9]+)([.)]))([\t-\r \x{a0}\x{1680}\x{2000}-\x{200a}\x{2028}\x{2029}\x{202f}\x{205f}\x{3000}\x{feff}])")
        .expect("the pattern is valid")
});

fn escaped(text: &str) -> String {
    let mut written = String::with_capacity(text.len());
    for c in text.chars() {
        if "\\`*_[]<>#|~".contains(c) {
            written.push('\\');
        }
        written.push(c);
    }
    written
}

fn piece(text: &str, style: &Style) -> String {
    let mut text = escaped(text);
    if style.bold {
        text = format!("**{text}**");
    }
    if style.italic {
        text = format!("_{text}_");
    }
    // Markdown has no underline. GitHub keeps this tag.
    if style.underline {
        text = format!("<ins>{text}</ins>");
    }
    match &style.href {
        Some(href) => format!("[{text}](<{href}>)"),
        None => text,
    }
}

/// Escapes the marker of a line that only looks like the item of a list.
fn literal_start(text: String) -> String {
    let Some(found) = ITEM_START.captures(&text) else {
        return text;
    };
    // The sign stands right before the space.
    let at = found[0].len() - found[4].len() - 1;
    format!("{}\\{}", &text[..at], &text[at..])
}

/// The answer in the few marks that `read_marked` reads. One with no words is
/// empty, also when it has the item of a list.
pub fn write_marked(rich: &RichText) -> String {
    if js_trim(rich.text()).is_empty() {
        return String::new();
    }
    let mut blocks: Vec<String> = Vec::new();
    // The lists around the line, each with the number of its last item.
    let mut open: Vec<(Kind, usize)> = Vec::new();
    for (range, line) in rich.lines() {
        let pieces = rich.stretches(range.clone());
        let text: String = pieces
            .map(|(range, style)| piece(&rich.text()[range], style))
            .collect();
        let text = literal_start(text);
        let around = line.level.saturating_sub(usize::from(line.is_item()));
        let before = open.get(around).copied();
        open.truncate(around);
        let text = if line.is_item() {
            let before = before.filter(|(kind, _)| *kind == line.kind && line.opens.is_none());
            let number = before.map_or_else(|| line.start(), |(_, number)| number + 1);
            open.push((line.kind, number));
            let marker = if line.kind == Kind::Bullet {
                "-".into()
            } else {
                format!("{number}.")
            };
            if around == 0 && before.is_none() {
                blocks.push(format!("{marker} {text}"));
                continue;
            }
            format!("{marker} {text}")
        } else if around == 0 {
            if !js_trim(&text).is_empty() {
                blocks.push(text);
            }
            continue;
        } else {
            text
        };
        let indent = if text.is_empty() {
            String::new()
        } else {
            INDENT.repeat(around)
        };
        match blocks.last_mut() {
            Some(block) => *block += &format!("\n{indent}{text}"),
            None => blocks.push(text),
        }
    }
    blocks.join("\n\n")
}
