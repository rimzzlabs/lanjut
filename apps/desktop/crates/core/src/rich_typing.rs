//! What a rich text makes of what a person types: a list from "- ", bold from
//! `**`, and a link from an address. The rules are those of the web app's
//! editor (TipTap's input rules and its autolink).

use std::sync::Arc;

use serde_json::{Value, json};

use crate::addresses::{address_in, addresses};
use crate::rich_edit::{Kind, Line, Mark, RichText, Style};
use crate::rich_lists::DEEPEST;

/// What a rule did.
#[derive(Debug, PartialEq, Eq)]
pub struct Typed {
    pub caret: usize,
    /// The mark that ends here, so that the next letter does not have it.
    pub ends: Option<Mark>,
}

impl RichText {
    /// Runs the rules after a letter that was just typed before `caret`.
    pub fn typed(&mut self, caret: usize) -> Option<Typed> {
        self.typed_list(caret)
            .map(|caret| Typed { caret, ends: None })
            .or_else(|| self.typed_mark(caret))
    }

    /// Makes a list of a paragraph that starts with "- " or "1. ".
    fn typed_list(&mut self, caret: usize) -> Option<usize> {
        let line = self.line_range(caret);
        let at = self.line_at(caret);
        if self.row(at).is_item() {
            return None;
        }
        let start = self.text[line.start..caret].trim_start();
        let marker = start.strip_suffix(char::is_whitespace)?;
        let (kind, number) = match marker {
            "-" | "+" | "*" => (Kind::Bullet, 1),
            _ => {
                let digits = marker.strip_suffix('.')?;
                let is_number = digits.chars().all(|c| c.is_ascii_digit());
                (Kind::Number, digits.parse().ok().filter(|_| is_number)?)
            }
        };
        let level = self.row(at).level + 1;
        if level > DEEPEST {
            return None;
        }
        let above = self.next_number(at, level, kind);
        let joins = above.is_some_and(|next| kind == Kind::Bullet || next == number);
        let opens = match (joins, above, number) {
            (true, ..) | (_, None, 1) => None,
            _ if kind == Kind::Number => Some(Arc::new(json!({ "start": number }))),
            _ => Some(Arc::new(Value::Null)),
        };
        self.replace(line.start..caret, "", &Style::default());
        self.set_row(at, Line { kind, level, opens });
        // A list that follows stays a list of its own.
        if let Some(next) = self.rows.get_mut(at + 1)
            && next.kind == kind
            && next.level == level
            && next.opens.is_none()
        {
            next.opens = Some(Arc::new(Value::Null));
        }
        Some(line.start)
    }

    /// The number that an item under the list above would have.
    fn next_number(&self, at: usize, level: usize, kind: Kind) -> Option<usize> {
        let mut count = 0;
        for line in self.rows.iter().take(at).rev() {
            if line.level < level {
                break;
            }
            if line.level > level || !line.is_item() {
                continue;
            }
            if line.kind != kind {
                break;
            }
            count += 1;
            if line.opens.is_some() {
                return Some(line.start() + count);
            }
        }
        (count > 0).then_some(count + 1)
    }

    /// Makes `**words**` bold and `*words*` italic, also with underscores.
    fn typed_mark(&mut self, caret: usize) -> Option<Typed> {
        let line = self.line_range(caret);
        let marks = [
            ("**", Mark::Bold),
            ("__", Mark::Bold),
            ("*", Mark::Italic),
            ("_", Mark::Italic),
        ];
        for (sign, mark) in marks {
            let Some(inner) = self.text[line.start..caret].strip_suffix(sign) else {
                continue;
            };
            let Some((before, words)) = inner.rsplit_once(sign) else {
                continue;
            };
            let starts = before.chars().next_back().is_none_or(char::is_whitespace);
            if !starts || words.trim().is_empty() || words.contains(&sign[..1]) {
                continue;
            }
            let from = line.start + before.len();
            let to = from + words.len();
            self.replace(caret - sign.len()..caret, "", &Style::default());
            self.replace(from..from + sign.len(), "", &Style::default());
            for style in &mut self.styles[from..to] {
                style.set(mark, true);
            }
            return Some(Typed {
                caret: to,
                ends: Some(mark),
            });
        }
        None
    }

    /// Links the last word before `end`, if it is an address with no link.
    /// It runs after a space or an Enter. Gives whether it did.
    pub fn link_word(&mut self, end: usize) -> bool {
        let line = self.line_range(end);
        let before = self.text[line.start..end].trim_end();
        let word = before.rsplit(char::is_whitespace).next().unwrap_or("");
        let start = line.start + before.len() - word.len();
        let Some((range, href)) = address_in(word) else {
            return false;
        };
        let range = start + range.start..start + range.end;
        if self.styles[range.clone()]
            .iter()
            .any(|style| style.href.is_some())
        {
            return false;
        }
        self.set_link(range, Some(&href));
        true
    }

    /// Links every address that has no link yet.
    pub fn link_addresses(&mut self) {
        for (range, href) in addresses(&self.text) {
            if self.styles[range.clone()]
                .iter()
                .all(|style| style.href.is_none())
            {
                self.set_link(range, Some(&href));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::markdown::to_markdown;

    /// Types a text letter by letter, as a person does.
    fn type_in(text: &str) -> (RichText, usize) {
        let mut rich = RichText::default();
        let mut caret = 0;
        let mut ends: Option<Mark> = None;
        for letter in text.chars() {
            let mut style = rich.typing_style(caret);
            if let Some(mark) = ends.take() {
                style.set(mark, false);
            }
            if letter == '\n' {
                rich.link_word(caret);
                caret = rich.enter(caret..caret, &style);
                continue;
            }
            rich.replace(caret..caret, letter.encode_utf8(&mut [0; 4]), &style);
            caret += letter.len_utf8();
            if let Some(typed) = rich.typed(caret) {
                caret = typed.caret;
                ends = typed.ends;
            } else if letter == ' ' {
                rich.link_word(caret - 1);
            }
        }
        (rich, caret)
    }

    fn markdown(text: &str) -> String {
        to_markdown(Some(&type_in(text).0.to_doc(None)))
    }

    #[test]
    fn a_typed_marker_starts_a_list() {
        assert_eq!(markdown("- one\ntwo"), "- one\n- two");
        assert_eq!(markdown("* one"), "- one");
        assert_eq!(markdown("1. one\ntwo"), "1. one\n2. two");
        assert_eq!(markdown("a - b"), "a - b");
        let (rich, _) = type_in("4. four");
        let doc = rich.to_doc(None);
        assert_eq!(doc["content"][0]["attrs"]["start"], 4);
    }

    #[test]
    fn typed_signs_make_bold_and_italic_that_end_there() {
        let (rich, _) = type_in("a **b c** d *e* f x*y*");
        assert_eq!(rich.text(), "a b c d e f x*y*");
        let bold: Vec<_> = rich.runs(0..rich.len());
        assert_eq!(bold[1].text, "b c");
        assert!(bold[1].bold && !bold[2].bold);
        assert!(bold[3].italic && bold[3].text == "e");
        assert_eq!(bold.len(), 5);
    }

    #[test]
    fn an_address_becomes_a_link_after_a_space_or_an_enter() {
        let (rich, _) = type_in("see github.com/ada now node.js \nme@x.io\nlast.com");
        let links: Vec<_> = rich
            .lines()
            .flat_map(|(range, _)| rich.runs(range))
            .filter_map(|run| run.href.map(|href| (run.text, href)))
            .collect();
        assert_eq!(
            links,
            [
                ("github.com/ada".into(), "http://github.com/ada".into()),
                ("me@x.io".into(), "mailto:me@x.io".into()),
            ]
        );
    }
}
