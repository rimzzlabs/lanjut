//! Restricted rich text as one string with a style for each byte and a place
//! in the lists for each line, the shape that a text field edits. `rich_lists`
//! holds what changes the lists.

use std::ops::Range;
use std::sync::Arc;

use serde_json::{Value, json};

use crate::links::safe_href;
use crate::markdown::paragraph_node;
use crate::rich::{Run, runs_of};
use crate::text::js_trim;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Style {
    pub bold: bool,
    pub italic: bool,
    /// Only an answer of the feedback form has it. No document takes it: a
    /// `Run`, which every document is read from and written as, has no place
    /// for it.
    pub underline: bool,
    pub href: Option<Arc<str>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mark {
    Bold,
    Italic,
    Underline,
}

impl Style {
    pub const fn has(&self, mark: Mark) -> bool {
        match mark {
            Mark::Bold => self.bold,
            Mark::Italic => self.italic,
            Mark::Underline => self.underline,
        }
    }

    pub const fn set(&mut self, mark: Mark, on: bool) {
        match mark {
            Mark::Bold => self.bold = on,
            Mark::Italic => self.italic = on,
            Mark::Underline => self.underline = on,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Paragraph,
    Bullet,
    Number,
}

/// Where a line stands. A level counts the lists around it, so an item of a
/// list is at 1 or more. A paragraph at 1 or more is one more paragraph of the
/// item above it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    pub kind: Kind,
    pub level: usize,
    /// The attributes of a list that starts here although the item above could
    /// take this one, or that has some of its own.
    pub opens: Option<Arc<Value>>,
}

impl Line {
    pub const fn new(kind: Kind, level: usize) -> Self {
        Self {
            kind,
            level,
            opens: None,
        }
    }

    pub fn is_item(&self) -> bool {
        self.kind != Kind::Paragraph
    }

    /// The number of the first item of a list that starts here.
    pub fn start(&self) -> usize {
        // A file can hold any number, and the page prints only these.
        let start = self.opens.as_ref().and_then(|list| list["start"].as_u64());
        let start = start.and_then(|start| usize::try_from(start).ok());
        start.filter(|start| *start <= 99_999_999).unwrap_or(1)
    }
}

/// `\n` parts two lines.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RichText {
    pub(crate) text: String,
    pub(crate) styles: Vec<Style>,
    pub(crate) rows: Vec<Line>,
}

impl Default for RichText {
    fn default() -> Self {
        Self {
            text: String::new(),
            styles: Vec::new(),
            rows: vec![Line::new(Kind::Paragraph, 0)],
        }
    }
}

fn children(node: &Value) -> &[Value] {
    let content = node.get("content").and_then(Value::as_array);
    content.map_or(&[], Vec::as_slice)
}

fn list_kind(node: &Value) -> Option<Kind> {
    match node.get("type").and_then(Value::as_str) {
        Some("bulletList") => Some(Kind::Bullet),
        Some("orderedList") => Some(Kind::Number),
        _ => None,
    }
}

/// The attributes of a list that say more than their defaults.
fn attributes(list: &Value) -> Option<Arc<Value>> {
    let attrs = list.get("attrs")?;
    let own = attrs.as_object()?.iter().any(|(key, value)| {
        let default = key == "start" && value.as_u64() == Some(1);
        !default && !value.is_null()
    });
    own.then(|| Arc::new(attrs.clone()))
}

fn read_blocks(nodes: &[Value], level: usize, lines: &mut Vec<(Line, Vec<Run>)>) {
    let mut before = None;
    for node in nodes {
        let kind = list_kind(node);
        if let Some(kind) = kind {
            let mut opens = attributes(node);
            if before == Some(kind) {
                opens = opens.or_else(|| Some(Arc::new(Value::Null)));
            }
            for item in children(node) {
                let content = children(item);
                let first = content.first().filter(|node| list_kind(node).is_none());
                let line = Line {
                    kind,
                    level: level + 1,
                    opens: opens.take(),
                };
                lines.push((line, first.map(runs_of).unwrap_or_default()));
                read_blocks(&content[usize::from(first.is_some())..], level + 1, lines);
            }
        } else {
            lines.push((Line::new(Kind::Paragraph, level), runs_of(node)));
        }
        before = kind;
    }
}

/// The line and the byte that each run of a document starts at. Only the lines
/// with text count.
pub(crate) fn run_places(doc: Option<&Value>) -> Vec<(usize, usize)> {
    let mut lines = Vec::new();
    read_blocks(doc.map_or(&[][..], children), 0, &mut lines);
    let mut row = 0;
    let mut places = Vec::new();
    for (_, runs) in lines {
        let mut col = 0;
        for run in &runs {
            places.push((row, col));
            col += run.text.len();
        }
        row += usize::from(runs.iter().any(|run| !js_trim(&run.text).is_empty()));
    }
    places
}

/// The nodes that a run of lines makes inside something at `level`.
fn write_blocks(lines: &[(Line, Value)], level: usize) -> Vec<Value> {
    let mut nodes: Vec<Value> = Vec::new();
    let mut open: Option<Kind> = None;
    let mut at = 0;
    while let Some((line, paragraph)) = lines.get(at) {
        at += 1;
        if !line.is_item() {
            nodes.push(paragraph.clone());
            open = None;
            continue;
        }
        let rest = &lines[at..];
        let inside = |line: &Line| line.level > level + usize::from(line.is_item());
        let size = rest.iter().take_while(|(line, _)| inside(line)).count();
        at += size;
        let mut content = vec![paragraph.clone()];
        content.extend(write_blocks(&rest[..size], level + 1));
        let item = json!({ "type": "listItem", "content": content });
        let goes_on = open == Some(line.kind) && line.opens.is_none();
        let list = nodes.last_mut().filter(|_| goes_on);
        if let Some(items) = list.and_then(|list| list["content"].as_array_mut()) {
            items.push(item);
        } else {
            let name = if line.kind == Kind::Bullet {
                "bulletList"
            } else {
                "orderedList"
            };
            let mut list = json!({ "type": name, "content": [item] });
            if let Some(attrs) = line.opens.as_ref().filter(|attrs| attrs.is_object()) {
                list["attrs"] = (**attrs).clone();
            }
            nodes.push(list);
        }
        open = Some(line.kind);
    }
    nodes
}

/// Puts the old node back for each block at the start and at the end that
/// holds the same lines.
fn keep_unchanged(old: &[Value], new: &mut [Value]) {
    let read = |node: &Value| {
        let mut lines = Vec::new();
        read_blocks(std::slice::from_ref(node), 0, &mut lines);
        lines
    };
    let before: Vec<_> = old.iter().map(read).collect();
    let after: Vec<_> = new.iter().map(read).collect();
    let shortest = new.len().min(old.len());
    let head = (0..shortest)
        .take_while(|i| after[*i] == before[*i])
        .count();
    let tail = (0..shortest - head)
        .take_while(|i| after[after.len() - 1 - i] == before[before.len() - 1 - i])
        .count();
    new[..head].clone_from_slice(&old[..head]);
    let (from, old_from) = (new.len() - tail, old.len() - tail);
    new[from..].clone_from_slice(&old[old_from..]);
}

impl RichText {
    pub fn from_doc(doc: Option<&Value>) -> Self {
        let mut lines = Vec::new();
        read_blocks(doc.map_or(&[][..], children), 0, &mut lines);
        let mut rich = Self::default();
        if lines.is_empty() {
            return rich;
        }
        rich.rows.clear();
        for (line, runs) in lines {
            if !rich.rows.is_empty() {
                rich.text.push('\n');
                rich.styles.push(Style::default());
            }
            rich.rows.push(line);
            for run in runs {
                let text = run.text.replace('\n', " ");
                let style = Style {
                    bold: run.bold,
                    italic: run.italic,
                    underline: false,
                    href: run.href.map(Into::into),
                };
                rich.styles.extend(std::iter::repeat_n(style, text.len()));
                rich.text.push_str(&text);
            }
        }
        rich
    }

    /// The document after an edit of `current`. The blocks that did not change
    /// keep their own node.
    pub fn to_doc(&self, current: Option<&Value>) -> Value {
        let lines: Vec<_> = self
            .lines()
            .map(|(range, line)| {
                let mut paragraph = paragraph_node(&self.runs(range));
                if children(&paragraph).is_empty() {
                    paragraph = json!({ "type": "paragraph" });
                }
                (line.clone(), paragraph)
            })
            .collect();
        let mut content = write_blocks(&lines, 0);
        keep_unchanged(current.map_or(&[][..], children), &mut content);
        json!({ "type": "doc", "content": content })
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    pub const fn len(&self) -> usize {
        self.text.len()
    }

    pub const fn is_empty(&self) -> bool {
        self.text.is_empty()
    }

    /// Whether nothing is there, not even the item of a list.
    pub fn is_blank(&self) -> bool {
        self.text.is_empty() && self.rows.iter().all(|line| !line.is_item())
    }

    pub fn lines(&self) -> impl Iterator<Item = (Range<usize>, &Line)> {
        let mut start = 0;
        self.text
            .split('\n')
            .zip(&self.rows)
            .map(move |(text, line)| {
                let range = start..start + text.len();
                start = range.end + 1;
                (range, line)
            })
    }

    /// A line by its number. One that is not there reads as a paragraph, so
    /// that a fault in the lines never ends the app.
    pub(crate) fn row(&self, at: usize) -> &Line {
        const NONE: &Line = &Line::new(Kind::Paragraph, 0);
        self.rows.get(at).unwrap_or(NONE)
    }

    pub(crate) fn set_row(&mut self, at: usize, line: Line) {
        if let Some(row) = self.rows.get_mut(at) {
            *row = line;
        }
    }

    /// The lines from one to another, both with it.
    pub(crate) fn rows_in(&mut self, first: usize, last: usize) -> &mut [Line] {
        let end = (last + 1).min(self.rows.len());
        &mut self.rows[first.min(end)..end]
    }

    pub(crate) fn line_at(&self, offset: usize) -> usize {
        self.text[..offset].matches('\n').count()
    }

    /// The range of the line that holds a place.
    pub fn line_range(&self, offset: usize) -> Range<usize> {
        let start = self.text[..offset].rfind('\n').map_or(0, |at| at + 1);
        let end = self.text[offset..].find('\n');
        start..end.map_or(self.text.len(), |at| offset + at)
    }

    pub fn kind_at(&self, offset: usize) -> Kind {
        self.row(self.line_at(offset)).kind
    }

    /// The parts of a range that have one style each.
    pub fn stretches(&self, range: Range<usize>) -> impl Iterator<Item = (Range<usize>, &Style)> {
        let mut from = range.start;
        std::iter::from_fn(move || {
            let style = self.styles[from..range.end].first()?;
            let same = self.styles[from..range.end]
                .iter()
                .take_while(|other| *other == style)
                .count();
            let part = from..from + same;
            from = part.end;
            Some((part, style))
        })
    }

    /// The text of a range as the runs of a document, which has no underline.
    pub fn runs(&self, range: Range<usize>) -> Vec<Run> {
        let mut runs: Vec<Run> = Vec::new();
        for (part, style) in self.stretches(range) {
            let text = &self.text[part];
            match runs.last_mut() {
                Some(last)
                    if last.bold == style.bold
                        && last.italic == style.italic
                        && last.href.as_deref() == style.href.as_deref() =>
                {
                    last.text.push_str(text);
                }
                _ => runs.push(Run {
                    text: text.into(),
                    bold: style.bold,
                    italic: style.italic,
                    href: style.href.as_deref().map(Into::into),
                }),
            }
        }
        runs
    }

    /// The style of a letter that a person types at a place. It goes on from
    /// the letter before it, but a link does not grow at its end.
    pub fn typing_style(&self, offset: usize) -> Style {
        let line = self.line_range(offset);
        if offset == line.start {
            let mut style = self.styles[line].first().cloned().unwrap_or_default();
            style.href = None;
            return style;
        }
        let mut style = self.styles[offset - 1].clone();
        let next = self.styles[offset..line.end].first();
        if next.is_none_or(|next| next.href != style.href) {
            style.href = None;
        }
        style
    }

    pub fn replace(&mut self, range: Range<usize>, text: &str, style: &Style) {
        let text = text.replace("\r\n", "\n").replace('\r', "\n");
        let (first, last) = (self.line_at(range.start), self.line_at(range.end));
        self.join_lists(first, last);
        let mut line = self.row(first).clone();
        line.opens = None;
        let added = std::iter::repeat_n(line, text.matches('\n').count());
        self.rows.splice(first + 1..=last, added);
        self.styles.splice(
            range.clone(),
            std::iter::repeat_n(style.clone(), text.len()),
        );
        self.text.replace_range(range, &text);
        self.settle();
    }

    pub fn has(&self, range: Range<usize>, mark: Mark) -> bool {
        let mut letters = self.letters(range).peekable();
        letters.peek().is_some() && letters.all(|at| self.styles[at].has(mark))
    }

    /// The places of a range that hold a letter, not the end of a line.
    fn letters(&self, range: Range<usize>) -> impl Iterator<Item = usize> {
        range.filter(|at| self.text.as_bytes()[*at] != b'\n')
    }

    pub fn toggle(&mut self, range: Range<usize>, mark: Mark) {
        let on = !self.has(range.clone(), mark);
        for at in self.letters(range).collect::<Vec<_>>() {
            self.styles[at].set(mark, on);
        }
    }

    /// The whole link that a range touches, with its address.
    pub fn link_at(&self, range: &Range<usize>) -> Option<(Range<usize>, Arc<str>)> {
        let line = self.line_range(range.start);
        let on = |at: usize| self.styles[line.clone()].get(at - line.start)?.href.clone();
        let href = on(range.start).or_else(|| on(range.start.checked_sub(1)?.max(line.start)))?;
        let is_same = |style: &Style| style.href.as_ref() == Some(&href);
        let mut from = range.start;
        while from > line.start && is_same(&self.styles[from - 1]) {
            from -= 1;
        }
        let mut to = range.start;
        while to < line.end && is_same(&self.styles[to]) {
            to += 1;
        }
        Some((from..to.max(range.end), href))
    }

    /// Links the range, or takes its link away. An address that is not safe to
    /// open links nothing.
    pub fn set_link(&mut self, range: Range<usize>, address: Option<&str>) {
        let href: Option<Arc<str>> = address.and_then(safe_href).map(Into::into);
        if address.is_some() && href.is_none() {
            return;
        }
        for at in self.letters(range).collect::<Vec<_>>() {
            self.styles[at].href.clone_from(&href);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::markdown::{from_markdown, to_markdown};
    use crate::model::sample;

    fn read(markdown: &str) -> RichText {
        RichText::from_doc(Some(&from_markdown(markdown)))
    }

    fn write(rich: &RichText) -> String {
        to_markdown(Some(&rich.to_doc(None)))
    }

    #[test]
    fn a_document_that_nobody_changed_stays_the_same() {
        for language in ["en", "id", "zh"] {
            for section in sample(language, "Sample").sections {
                for entry in section.entries {
                    for key in ["body", "description", "details"] {
                        if let Some(doc) = entry.fields.rich(key) {
                            let rich = RichText::from_doc(Some(doc));
                            assert_eq!(rich.to_doc(Some(doc)), *doc);
                        }
                    }
                }
            }
        }
        let empty = crate::model::empty_rich();
        assert_eq!(RichText::from_doc(Some(&empty)).to_doc(None), empty);
    }

    #[test]
    fn an_edit_keeps_what_this_field_cannot_show_elsewhere() {
        let odd = json!({ "type": "doc", "content": [
            { "type": "paragraph", "attrs": { "kept": true }, "content": [{ "type": "text", "text": "One" }] },
            { "type": "paragraph", "content": [{ "type": "text", "text": "Two" }] },
        ]});
        let mut rich = RichText::from_doc(Some(&odd));
        rich.replace(7..7, "!", &Style::default());
        let next = rich.to_doc(Some(&odd));
        assert_eq!(next["content"][0], odd["content"][0]);
        assert_eq!(next["content"][1]["content"][0]["text"], "Two!");
    }

    #[test]
    fn typing_goes_on_in_the_same_style_and_ends_a_link() {
        let mut rich = read("a **bold** [link](https://a.b)");
        assert_eq!(rich.text(), "a bold link");
        let style = rich.typing_style(6);
        rich.replace(6..6, "er", &style);
        let end = rich.len();
        let style = rich.typing_style(end);
        rich.replace(end..end, " x", &style);
        assert_eq!(write(&rich), "a **bolder** [link](https://a.b) x");
        assert!(rich.typing_style(11).href.is_some());
    }

    #[test]
    fn a_mark_goes_on_and_off() {
        let mut rich = read("one two");
        rich.toggle(4..7, Mark::Bold);
        assert_eq!(write(&rich), "one **two**");
        rich.toggle(0..7, Mark::Bold);
        assert!(rich.has(0..7, Mark::Bold));
        rich.toggle(0..7, Mark::Bold);
        assert_eq!(write(&rich), "one two");
    }

    #[test]
    fn a_document_never_has_an_underline() {
        let mut rich = read("one **two** three");
        let plain = rich.to_doc(None);
        rich.toggle(2..9, Mark::Underline);
        assert!(rich.has(2..9, Mark::Underline));
        assert_eq!(rich.to_doc(None), plain);
        assert_eq!(rich.to_doc(Some(&plain)), plain);
        // A copy goes into another text as its document.
        let copy = rich.slice(0..rich.len()).to_doc(None);
        assert_eq!(copy, plain);
        // Nor does a text that comes with one keep it.
        let underlined = json!({ "type": "text", "text": "x", "marks": [{ "type": "underline" }] });
        let doc =
            json!({ "type": "doc", "content": [{ "type": "paragraph", "content": [underlined] }] });
        assert!(!RichText::from_doc(Some(&doc)).has(0..1, Mark::Underline));
        let pasted = RichText::from_html("<p><u>one</u> <ins>two</ins></p>").unwrap();
        assert_eq!(pasted.text(), "one two");
        assert!((0..7).all(|at| !pasted.styles[at].underline));
    }

    #[test]
    fn a_list_grows_with_enter_and_ends_with_an_empty_item() {
        let mut rich = read("one");
        rich.toggle_kind(&(0..0), Kind::Bullet);
        let at = rich.enter(3..3, &Style::default());
        rich.replace(at..at, "two", &Style::default());
        assert_eq!(write(&rich), "- one\n- two");
        let at = rich.enter(7..7, &Style::default());
        assert_eq!(rich.enter(at..at, &Style::default()), at);
        assert_eq!(rich.kind_at(at), Kind::Paragraph);
    }

    #[test]
    fn a_replacement_over_lines_keeps_the_kinds_in_step() {
        let mut rich = read("- one\n- two\n\nthree");
        rich.replace(1..9, "\r\nx", &Style::default());
        assert_eq!(rich.text(), "o\nxhree");
        assert_eq!(rich.lines().count(), 2);
        assert!(rich.is_kind(&(0..rich.len()), Kind::Bullet));
    }

    #[test]
    fn a_link_is_set_found_and_taken_away() {
        let mut rich = read("see this page");
        rich.set_link(4..8, Some("a.b"));
        assert_eq!(write(&rich), "see [this](https://a.b) page");
        let (range, href) = rich.link_at(&(6..6)).unwrap();
        assert_eq!((range.clone(), &*href), (4..8, "https://a.b"));
        assert_eq!(rich.link_at(&(8..8)).unwrap().0, 4..8);
        assert_eq!(rich.link_at(&(0..0)), None);
        rich.set_link(range.clone(), Some("javascript:alert(1)"));
        assert_eq!(&*rich.link_at(&range).unwrap().1, "https://a.b");
        rich.set_link(range, None);
        assert_eq!(write(&rich), "see this page");
    }
}
