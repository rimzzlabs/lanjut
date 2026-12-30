//! The syntax colors of the code: which part of a text has which color. They
//! only color, and never change the text.

use std::ops::Range;

use lanjut_core::code_edit::CodeFormat;
use lanjut_core::resume_md::is_known_label;

/// A longer text stays in one color, so that a key never waits for the colors.
const LONGEST: usize = 200_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Key,
    Text,
    Number,
    Literal,
    /// Marks such as braces and list markers.
    Quiet,
}

type Spans = Vec<(Range<usize>, Kind)>;

pub fn spans(text: &str, format: CodeFormat) -> Spans {
    if text.len() > LONGEST {
        return Vec::new();
    }
    let mut spans = match format {
        CodeFormat::Markdown => by_line(text, markdown_line),
        CodeFormat::Yaml => yaml(text),
        CodeFormat::Json => json(text),
    };
    spans.retain(|(range, _)| !range.is_empty());
    spans
}

fn by_line(text: &str, line_spans: impl Fn(&str, usize, &mut Spans)) -> Spans {
    let mut spans = Vec::new();
    let mut at = 0;
    for line in text.split('\n') {
        line_spans(line, at, &mut spans);
        at += line.len() + 1;
    }
    spans
}

/// The length of a list marker with the space after it, or nothing.
fn marker(line: &str) -> Option<usize> {
    let start = line.len() - line.trim_start().len();
    let rest = &line[start..];
    let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
    let mark = match rest.as_bytes().get(digits)? {
        b'-' | b'+' | b'*' if digits == 0 => 1,
        b'.' | b')' if (1..=9).contains(&digits) => digits + 1,
        _ => return None,
    };
    let space = rest[mark..].chars().next()?;
    space
        .is_whitespace()
        .then(|| start + mark + space.len_utf8())
}

fn markdown_line(line: &str, at: usize, spans: &mut Spans) {
    let hashes = line.bytes().take_while(|byte| *byte == b'#').count();
    let title = line[hashes..].trim_start();
    if (1..=6).contains(&hashes) && title.len() < line.len() - hashes {
        let from = line.len() - title.len();
        let attributes = title
            .ends_with('}')
            .then(|| title.rfind('{'))
            .flatten()
            .map_or(line.len(), |brace| from + brace);
        spans.push((at..at + from, Kind::Quiet));
        spans.push((at + from..at + attributes, Kind::Key));
        spans.push((at + attributes..at + line.len(), Kind::Literal));
    } else if let Some(colon) = line
        .find(':')
        .filter(|colon| !line.starts_with(char::is_whitespace) && is_known_label(&line[..*colon]))
    {
        spans.push((at..at + colon + 1, Kind::Text));
    } else if let Some(end) = marker(line) {
        spans.push((at..at + end, Kind::Quiet));
    }
}

/// The end of the key that a line of YAML starts with, which is its colon.
fn yaml_key(line: &str) -> Option<usize> {
    if let Some(quote) = line.chars().next().filter(|first| "\"'".contains(*first)) {
        let end = line[1..].find(quote)? + 2;
        return line[end..].starts_with(':').then_some(end);
    }
    line.match_indices(':')
        .map(|(at, _)| at)
        .find(|at| line[at + 1..].is_empty() || line[at + 1..].starts_with(' '))
}

fn yaml(text: &str) -> Spans {
    let mut spans = Vec::new();
    // The indent of the key whose block of text the lines are in.
    let mut block: Option<usize> = None;
    let mut at = 0;
    for line in text.split('\n') {
        let start = at;
        at += line.len() + 1;
        let mut from = line.len() - line.trim_start().len();
        if let Some(indent) = block {
            if from > indent || line.trim().is_empty() {
                spans.push((start + from..start + line.len(), Kind::Text));
                continue;
            }
            block = None;
        }
        if line[from..].starts_with('#') {
            spans.push((start + from..start + line.len(), Kind::Quiet));
            continue;
        }
        while line[from..].starts_with("- ") || &line[from..] == "-" {
            spans.push((start + from..start + from + 1, Kind::Quiet));
            from += line[from..].len().min(2);
        }
        let key = from;
        if let Some(colon) = yaml_key(&line[from..]) {
            spans.push((start + from..start + from + colon, Kind::Key));
            spans.push((start + from + colon..start + from + colon + 1, Kind::Quiet));
            from += colon + 1;
        }
        let value = line[from..].trim_start();
        let from = line.len() - value.len();
        if value.starts_with(['|', '>']) {
            block = Some(key);
            spans.push((start + from..start + line.len(), Kind::Quiet));
        } else {
            spans.push((start + from..start + line.len(), Kind::Text));
        }
    }
    spans
}

/// The end of the string that starts at `from` with its quote.
fn string_end(bytes: &[u8], from: usize) -> usize {
    let mut at = from + 1;
    while let Some(byte) = bytes.get(at) {
        match byte {
            b'\\' => at += 2,
            b'"' => return at + 1,
            // A string never goes past its line, so one open quote does not
            // color the rest of the text.
            b'\n' => return at,
            _ => at += 1,
        }
    }
    bytes.len()
}

fn json(text: &str) -> Spans {
    let bytes = text.as_bytes();
    let mut spans = Vec::new();
    let mut at = 0;
    while let Some(byte) = bytes.get(at) {
        let (end, kind) = match byte {
            b'"' => {
                let end = string_end(bytes, at);
                let next = bytes[end..].iter().find(|byte| !byte.is_ascii_whitespace());
                let kind = if next == Some(&b':') {
                    Kind::Key
                } else {
                    Kind::Text
                };
                (end, kind)
            }
            b'{' | b'}' | b'[' | b']' | b',' | b':' => (at + 1, Kind::Quiet),
            b'-' | b'0'..=b'9' | b'a'..=b'z' => {
                let is_part =
                    |byte: &&u8| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'+' | b'.');
                let end = at + bytes[at..].iter().take_while(is_part).count();
                let kind = if byte.is_ascii_lowercase() {
                    Kind::Literal
                } else {
                    Kind::Number
                };
                (end, kind)
            }
            _ => {
                at += 1;
                continue;
            }
        };
        spans.push((at..end, kind));
        at = end;
    }
    spans
}

#[cfg(test)]
mod tests {
    use lanjut_core::code_edit::code_text;
    use lanjut_core::model::sample;

    use super::*;

    fn colored(text: &str, format: CodeFormat) -> Vec<(&str, Kind)> {
        let spans = spans(text, format).into_iter();
        spans.map(|(range, kind)| (&text[range], kind)).collect()
    }

    #[test]
    fn markdown_colors_headings_labels_and_markers() {
        let text = "## Work {type=custom}\nEmail: a@b.c\nNobody: x\n- one";
        assert_eq!(
            colored(text, CodeFormat::Markdown),
            [
                ("## ", Kind::Quiet),
                ("Work ", Kind::Key),
                ("{type=custom}", Kind::Literal),
                ("Email:", Kind::Text),
                ("- ", Kind::Quiet),
            ]
        );
    }

    #[test]
    fn yaml_does_not_take_a_block_of_text_for_keys() {
        let text = "a: 1\nb: |-\n  not: a key\nc:\n  - d: x";
        assert_eq!(
            colored(text, CodeFormat::Yaml),
            [
                ("a", Kind::Key),
                (":", Kind::Quiet),
                ("1", Kind::Text),
                ("b", Kind::Key),
                (":", Kind::Quiet),
                ("|-", Kind::Quiet),
                ("not: a key", Kind::Text),
                ("c", Kind::Key),
                (":", Kind::Quiet),
                ("-", Kind::Quiet),
                ("d", Kind::Key),
                (":", Kind::Quiet),
                ("x", Kind::Text),
            ]
        );
    }

    #[test]
    fn json_tells_a_key_from_a_text() {
        assert_eq!(
            colored(r#"{"a": ["b\"", -1.5, true]}"#, CodeFormat::Json),
            [
                ("{", Kind::Quiet),
                ("\"a\"", Kind::Key),
                (":", Kind::Quiet),
                ("[", Kind::Quiet),
                (r#""b\"""#, Kind::Text),
                (",", Kind::Quiet),
                ("-1.5", Kind::Number),
                (",", Kind::Quiet),
                ("true", Kind::Literal),
                ("]", Kind::Quiet),
                ("}", Kind::Quiet),
            ]
        );
    }

    /// The person types it, so any text can come, cut at any place.
    #[test]
    fn every_cut_of_a_text_has_colors_in_order_and_on_whole_letters() {
        for format in [CodeFormat::Markdown, CodeFormat::Yaml, CodeFormat::Json] {
            for language in ["en", "zh"] {
                let whole = code_text(&sample(language, "“Résumé” \\"), format);
                for (cut, _) in whole.char_indices().step_by(7) {
                    for text in [&whole[..cut], &whole[cut..]] {
                        let mut last = 0;
                        for (range, _) in spans(text, format) {
                            assert!(range.start >= last && text.get(range.clone()).is_some());
                            last = range.end;
                        }
                    }
                }
            }
        }
    }
}
