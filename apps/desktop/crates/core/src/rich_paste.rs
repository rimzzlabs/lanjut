//! Pasted text as rich text: plain text, the HTML that other programs copy,
//! and how either goes into a text that is there.

use std::ops::Range;
use std::sync::Arc;

use serde_json::Value;

use crate::links::safe_href;
use crate::rich_edit::{Kind, Line, Mark, RichText, Style};
use crate::rich_word::{self, Marker, Word};

impl RichText {
    /// Plain text with one paragraph for each line. Empty lines go.
    pub fn from_plain(text: &str, style: &Style) -> Self {
        let mut rich = Self::default();
        let lines: Vec<_> = text
            .split(['\r', '\n'])
            .filter(|line| !line.is_empty())
            .collect();
        rich.replace(0..0, &lines.join("\n"), style);
        rich
    }

    /// The bold, the italic, the lists, and the links of an HTML text. All
    /// else keeps its words only. An HTML with no words gives nothing.
    pub fn from_html(html: &str) -> Option<Self> {
        let html = html
            .split_once("<!--StartFragment-->")
            .map_or(html, |(_, rest)| rest);
        let html = html
            .split_once("<!--EndFragment-->")
            .map_or(html, |(text, _)| text);
        let rich = Reader::default().read(html);
        (!rich.text.trim().is_empty()).then_some(rich)
    }

    /// The part in a range, with its lists.
    pub fn slice(&self, range: Range<usize>) -> Self {
        let (first, last) = (self.line_at(range.start), self.line_at(range.end));
        let mut part = Self {
            text: self.text[range.clone()].into(),
            styles: self.styles[range].to_vec(),
            rows: self
                .rows
                .iter()
                .skip(first)
                .take(last + 1 - first)
                .cloned()
                .collect(),
        };
        if first == last {
            part.rows = vec![Line::new(Kind::Paragraph, 0)];
        }
        part.settle();
        part
    }

    /// Puts another text in place of a range, and gives the caret after it.
    pub fn paste(&mut self, range: Range<usize>, other: &Self) -> usize {
        self.replace(range.clone(), "", &Style::default());
        let at = range.start;
        let row = self.line_at(at);
        let line = self.line_range(at);
        let here = self.row(row).clone();
        let first = other.row(0);
        let single = other.rows.len() == 1 && !first.is_item();
        let level = here.level;
        // An empty paragraph gives its place to the first line.
        let replaces = line.is_empty() && !here.is_item() && level == 0;
        let joins = !replaces && (!first.is_item() || here.is_item());
        let base = if first.is_item() && here.is_item() {
            level.saturating_sub(first.level)
        } else {
            level
        };
        let mut rows: Vec<Line> = other
            .rows
            .iter()
            .map(|line| Line {
                level: line.level + base,
                ..line.clone()
            })
            .collect();
        let mut text = other.text.clone();
        let mut styles = other.styles.clone();
        if joins || single {
            rows[0] = here;
        } else if !replaces {
            // A list after the words of a paragraph starts on its own line.
            rows.insert(0, here);
            text.insert(0, '\n');
            styles.insert(0, Style::default());
        }
        let end = at + text.len();
        self.rows.splice(row..=row, rows);
        self.styles.splice(at..at, styles);
        self.text.insert_str(at, &text);
        self.settle();
        end
    }
}

/// Reads HTML in one pass, and forgives what is not closed.
#[derive(Default)]
struct Reader {
    lines: Vec<(Line, String, Vec<Style>)>,
    /// Whether the last line can take more words.
    open: bool,
    /// The style around each element that is open.
    around: Vec<(String, Style)>,
    style: Style,
    /// The lists that are open, with the attributes that wait for the first item.
    lists: Vec<(Kind, Option<Arc<Value>>)>,
    word: Word,
    /// The words of this element are no text.
    skips: Option<String>,
}

const BLOCKS: [&str; 29] = [
    "address",
    "article",
    "aside",
    "blockquote",
    "canvas",
    "dd",
    "div",
    "dl",
    "fieldset",
    "figcaption",
    "figure",
    "footer",
    "form",
    "h1",
    "h2",
    "h3",
    "h4",
    "h5",
    "h6",
    "header",
    "hr",
    "li",
    "main",
    "ol",
    "p",
    "pre",
    "section",
    "table",
    "ul",
];
const EMPTY: [&str; 8] = ["br", "hr", "img", "input", "link", "meta", "col", "wbr"];
const SILENT: [&str; 5] = ["style", "script", "title", "head", "noscript"];

fn attribute<'a>(tag: &'a str, name: &str) -> Option<&'a str> {
    let mut from = 0;
    while let Some(found) = tag[from..].to_ascii_lowercase().find(name) {
        let at = from + found;
        from = at + name.len();
        let is_start = tag[..at].ends_with(|c: char| c.is_ascii_whitespace());
        let Some(value) = tag[from..].trim_start().strip_prefix('=') else {
            continue;
        };
        if !is_start {
            continue;
        }
        let value = value.trim_start();
        let quote = value.chars().next().filter(|c| "\"'".contains(*c));
        return match quote {
            Some(quote) => value[1..].split(quote).next(),
            None => value.split(|c: char| c.is_ascii_whitespace()).next(),
        };
    }
    None
}

fn property(style: &str, name: &str) -> Option<String> {
    style.split(';').find_map(|part| {
        let (key, value) = part.split_once(':')?;
        (key.trim().eq_ignore_ascii_case(name)).then(|| value.trim().to_ascii_lowercase())
    })
}

fn letter(entity: &str) -> Option<char> {
    if let Some(number) = entity.strip_prefix('#') {
        let code = match number.strip_prefix(['x', 'X']) {
            Some(hex) => u32::from_str_radix(hex, 16).ok()?,
            None => number.parse().ok()?,
        };
        // As a browser reads it: a number that is no letter shows a mark.
        let letter = char::from_u32(code).filter(|letter| *letter != '\0');
        return Some(letter.unwrap_or(char::REPLACEMENT_CHARACTER));
    }
    Some(match entity {
        "amp" => '&',
        "lt" => '<',
        "gt" => '>',
        "quot" => '"',
        "apos" => '\'',
        "nbsp" => '\u{a0}',
        "ndash" => '–',
        "mdash" => '—',
        "hellip" => '…',
        "bull" => '•',
        "middot" => '·',
        "lsquo" => '‘',
        "rsquo" => '’',
        "ldquo" => '“',
        "rdquo" => '”',
        "copy" => '©',
        "reg" => '®',
        "trade" => '™',
        "eacute" => 'é',
        "egrave" => 'è',
        "agrave" => 'à',
        "ccedil" => 'ç',
        "uuml" => 'ü',
        "ouml" => 'ö',
        "auml" => 'ä',
        "szlig" => 'ß',
        "ntilde" => 'ñ',
        _ => return None,
    })
}

fn decoded(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(at) = rest.find('&') {
        out.push_str(&rest[..at]);
        rest = &rest[at..];
        let end = rest[1..].find([';', '&', ' ']).map(|end| end + 1);
        let found = end.and_then(|end| letter(&rest[1..end]).map(|letter| (letter, end)));
        if let Some((letter, end)) = found {
            out.push(letter);
            rest = rest[end..].strip_prefix(';').unwrap_or(&rest[end..]);
        } else {
            out.push('&');
            rest = &rest[1..];
        }
    }
    out + rest
}

impl Reader {
    fn read(mut self, html: &str) -> RichText {
        let mut rest = html;
        while let Some(at) = rest.find('<') {
            self.words(&rest[..at]);
            rest = &rest[at..];
            if let Some(comment) = rest.strip_prefix("<!--") {
                rest = comment.split_once("-->").map_or("", |(_, rest)| rest);
                continue;
            }
            let is_tag =
                rest[1..].starts_with(|c: char| c.is_ascii_alphabetic() || "/!?".contains(c));
            let Some(end) = rest.find('>').filter(|_| is_tag) else {
                self.words("<");
                rest = &rest[1..];
                continue;
            };
            self.tag(&rest[1..end]);
            rest = &rest[end + 1..];
        }
        self.words(rest);
        self.finish()
    }

    fn finish(mut self) -> RichText {
        let mut rich = RichText::default();
        self.end_line();
        if self.lines.is_empty() {
            return rich;
        }
        rich.rows.clear();
        for (index, (line, text, styles)) in self.lines.into_iter().enumerate() {
            if index > 0 {
                rich.text.push('\n');
                rich.styles.push(Style::default());
            }
            rich.rows.push(line);
            rich.text.push_str(&text);
            rich.styles.extend(styles);
        }
        rich.settle();
        rich
    }

    fn tag(&mut self, tag: &str) {
        let (closes, body) = tag
            .strip_prefix('/')
            .map_or((false, tag), |body| (true, body));
        let end = body
            .find(|c: char| c.is_ascii_whitespace() || c == '/')
            .unwrap_or(body.len());
        let name = body[..end].to_ascii_lowercase();
        if let Some(skipped) = &self.skips {
            if closes && *skipped == name {
                self.skips = None;
            }
            return;
        }
        if closes {
            self.close(&name);
        } else if SILENT.contains(&name.as_str()) {
            self.skips = Some(name);
        } else {
            self.start(&name, body);
        }
    }

    fn start(&mut self, name: &str, tag: &str) {
        let css = attribute(tag, "style").unwrap_or("");
        let list = property(css, "mso-list");
        if BLOCKS.contains(&name) {
            self.word.marker = None;
            self.word.is_sign = false;
            self.word.level = list.as_deref().and_then(rich_word::level_of);
        }
        match name {
            // The web's editor has no line break, so one is a space there too.
            "br" | "td" | "th" => self.words(" "),
            "ul" => {
                self.end_line();
                self.lists.push((Kind::Bullet, None));
            }
            "ol" => {
                self.end_line();
                let first = attribute(tag, "start").and_then(|start| start.trim().parse().ok());
                let opens = first.and_then(rich_word::starts_at);
                self.lists.push((Kind::Number, opens));
            }
            "li" => {
                self.end_line();
                let level = self.lists.len().max(1);
                let list = self.lists.last_mut();
                let (kind, opens) =
                    list.map_or((Kind::Bullet, None), |(kind, opens)| (*kind, opens.take()));
                self.begin(Line {
                    opens,
                    ..Line::new(kind, level)
                });
            }
            // The first paragraph of an item is the item itself.
            "p" => {
                if !self.is_new_item() {
                    self.end_line();
                    self.begin(Line::new(Kind::Paragraph, self.lists.len()));
                }
            }
            _ if (BLOCKS.contains(&name) || name == "tr") && !self.is_new_item() => {
                self.end_line();
            }
            _ => {}
        }
        if EMPTY.contains(&name) {
            return;
        }
        self.around.push((name.into(), self.style.clone()));
        if let Some(family) = property(css, "font-family") {
            self.word.is_sign = rich_word::is_sign_font(&family);
        }
        if list.as_deref() == Some("ignore") && self.word.marker.is_none() {
            self.word.marker = Some(Marker {
                text: String::new(),
                is_sign: self.word.is_sign,
                depth: self.around.len(),
            });
        }
        let weight = property(css, "font-weight");
        let heavy = |weight: &str| {
            weight.starts_with("bold") || weight.parse::<u32>().is_ok_and(|weight| weight >= 500)
        };
        match name {
            "b" | "strong" if weight.as_deref() != Some("normal") => {
                self.style.set(Mark::Bold, true);
            }
            "i" | "em" => self.style.set(Mark::Italic, true),
            "a" => {
                let href = attribute(tag, "href").map(decoded);
                let href = href.as_deref().and_then(safe_href);
                self.style.href = href.map(Arc::from);
            }
            _ => {}
        }
        if weight.as_deref().is_some_and(heavy) {
            self.style.set(Mark::Bold, true);
        }
        if property(css, "font-style").as_deref() == Some("italic") {
            self.style.set(Mark::Italic, true);
        }
    }

    fn close(&mut self, name: &str) {
        if let Some(at) = self.around.iter().rposition(|(open, _)| open == name) {
            self.style = self.around[at].1.clone();
            self.around.truncate(at);
        }
        let depth = self.around.len();
        if let Some(marker) = self.word.marker.take_if(|marker| depth < marker.depth) {
            self.word_item(&marker);
        }
        if BLOCKS.contains(&name) || name == "tr" {
            self.end_line();
        }
        if matches!(name, "ul" | "ol") {
            self.lists.pop();
        }
    }

    /// Makes the line an item, as the dot or the number of Word says.
    fn word_item(&mut self, marker: &Marker) {
        // An item of a real list has its own dot.
        if !self.lists.is_empty() {
            return;
        }
        if !self.open {
            self.begin(Line::new(Kind::Paragraph, 0));
        }
        if self.lines.len() != self.word.after + 1 {
            self.word.lists.clear();
        }
        self.word.after = self.lines.len();
        let level = self.word.level.unwrap_or(1);
        let (kind, level, opens) = self.word.lists.next(level, marker);
        if let Some((line, ..)) = self.lines.last_mut() {
            *line = Line { kind, level, opens };
        }
    }

    fn is_new_item(&self) -> bool {
        self.open
            && self
                .lines
                .last()
                .is_some_and(|(line, text, _)| line.is_item() && text.is_empty())
    }

    fn begin(&mut self, line: Line) {
        self.lines.push((line, String::new(), Vec::new()));
        self.open = true;
    }

    fn end_line(&mut self) {
        if std::mem::take(&mut self.open)
            && let Some((_, text, styles)) = self.lines.last_mut()
        {
            let end = text.trim_end_matches(' ').len();
            text.truncate(end);
            styles.truncate(end);
        }
    }

    fn words(&mut self, raw: &str) {
        if self.skips.is_some() || raw.is_empty() {
            return;
        }
        // First the letters, so that a line break that is written as an entity
        // is white space too.
        let raw = decoded(raw);
        if let Some(marker) = &mut self.word.marker {
            marker.text.push_str(&raw);
            return;
        }
        let is_space = |c: char| c.is_ascii_whitespace();
        if !self.open {
            if raw.chars().all(is_space) {
                return;
            }
            self.begin(Line::new(Kind::Paragraph, self.lists.len()));
        }
        let Some((_, text, styles)) = self.lines.last_mut() else {
            return;
        };
        let mut words = String::new();
        for c in raw.chars() {
            let before = words
                .chars()
                .next_back()
                .or_else(|| text.chars().next_back());
            if !is_space(c) {
                words.push(c);
            } else if before.is_some_and(|before| before != ' ') {
                words.push(' ');
            }
        }
        styles.extend(std::iter::repeat_n(self.style.clone(), words.len()));
        text.push_str(&words);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::markdown::{from_markdown, to_markdown};

    fn read(markdown: &str) -> RichText {
        RichText::from_doc(Some(&from_markdown(markdown)))
    }

    fn write(rich: &RichText) -> String {
        to_markdown(Some(&rich.to_doc(None)))
    }

    fn html(text: &str) -> String {
        write(&RichText::from_html(text).unwrap())
    }

    #[test]
    fn html_keeps_bold_italic_lists_and_links() {
        assert_eq!(
            html(
                "<html><head><style>p{}</style></head><body><!--StartFragment-->\
                 <p>Led <b>four</b> <em>teams</em> at\n <a href=\"https://a.dev/?x=1&amp;y=2\">A</a></p>\
                 <ul>\n<li><p>One</p></li><li>Two</li></ul><!--EndFragment--></body></html>"
            ),
            "Led **four** *teams* at [A](https://a.dev/?x=1&y=2)\n\n- One\n- Two"
        );
        assert_eq!(
            html("<b style=\"font-weight:normal\"><span style=\"font-weight:700\">x</span> y</b>"),
            "**x** y"
        );
        assert_eq!(
            html("<a href=\"javascript:alert(1)\">x</a> &lt;b&gt; 1 < 2"),
            "x \\<b> 1 < 2".replace("\\<", "<")
        );
        assert!(RichText::from_html("<img src=x><p> </p>").is_none());
    }

    #[test]
    fn a_letter_written_as_a_number_never_breaks_a_line() {
        let read = |text: &str| RichText::from_html(text).unwrap();
        for sign in ["&#10;", "&#xA;", "&#13;", "&#10;&#13; &#9;"] {
            let rich = read(&format!("<p>a{sign}b</p>"));
            assert_eq!((rich.text(), rich.rows.len()), ("a b", 1), "{sign}");
        }
        assert_eq!(read("a&nbsp;&nbsp;b").text(), "a\u{a0}\u{a0}b");
        assert_eq!(read("a&#x2028;b").text(), "a\u{2028}b");
        assert_eq!(read("a&#0;b&#x110000;c").text(), "a\u{fffd}b\u{fffd}c");
        assert_eq!(read("a&#99999999999;b").text(), "a&#99999999999;b");
    }

    #[test]
    fn a_very_deep_list_can_be_saved_and_read_again() {
        let deep = "<ul><li>a".repeat(3000);
        let doc = RichText::from_html(&deep).unwrap().to_doc(None).to_string();
        // It has seven levels around it in a file.
        let file = format!("[[[[[[[[[{doc}]]]]]]]]]");
        assert!(serde_json::from_str::<serde_json::Value>(&file).is_ok());
    }

    #[test]
    fn html_keeps_a_list_inside_an_item() {
        let rich = RichText::from_html("<ol><li>a<ul><li>b</li></ul></li><li>c</li></ol>").unwrap();
        let rows: Vec<_> = rich.rows.iter().map(|row| (row.kind, row.level)).collect();
        assert_eq!(
            rows,
            [(Kind::Number, 1), (Kind::Bullet, 2), (Kind::Number, 1)]
        );
    }

    #[test]
    fn plain_text_gives_a_paragraph_for_each_line() {
        let rich = RichText::from_plain("a\r\n\r\nb", &Style::default());
        assert_eq!(write(&rich), "a\n\nb");
        assert_eq!(rich.rows.len(), 2);
    }

    #[test]
    fn a_paste_goes_on_from_the_words_around_it() {
        let mut rich = read("start end");
        let caret = rich.paste(6..6, &read("one\n\ntwo "));
        assert_eq!(
            write(&rich),
            "start one\n\ntwo end".replace("two end", "twoend")
        );
        assert_eq!(&rich.text[..caret], "start one\ntwo");

        let mut rich = read("- first\n- second");
        rich.paste(5..5, &read("- x\n- y"));
        assert_eq!(write(&rich), "- firstx\n- y\n- second");

        let mut rich = RichText::default();
        rich.paste(0..0, &read("- x\n- y"));
        assert_eq!(write(&rich), "- x\n- y");

        let mut rich = read("words");
        rich.paste(5..5, &read("- x"));
        assert_eq!(write(&rich), "words\n\n- x");
    }

    #[test]
    fn a_copied_part_reads_back_with_its_lists() {
        let rich = read("a **b**\n\n- one\n- two");
        assert_eq!(write(&rich.slice(0..rich.len())), write(&rich));
        assert_eq!(write(&rich.slice(2..3)), "**b**");
    }
}
