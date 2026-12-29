//! Restricted rich text as one string with a style for each byte and a kind
//! for each line, the shape that a text field edits.

use std::ops::Range;
use std::rc::Rc;

use serde_json::{Value, json};

use crate::links::safe_href;
use crate::markdown::{keep_unchanged, paragraph_node};
use crate::rich::{Run, runs_of};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Style {
    pub bold: bool,
    pub italic: bool,
    pub href: Option<Rc<str>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mark {
    Bold,
    Italic,
}

impl Style {
    pub const fn has(&self, mark: Mark) -> bool {
        match mark {
            Mark::Bold => self.bold,
            Mark::Italic => self.italic,
        }
    }

    pub const fn set(&mut self, mark: Mark, on: bool) {
        match mark {
            Mark::Bold => self.bold = on,
            Mark::Italic => self.italic = on,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Paragraph,
    Bullet,
    Number,
}

/// A line is a paragraph or an item of a list. `\n` parts two lines.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RichText {
    text: String,
    styles: Vec<Style>,
    kinds: Vec<Kind>,
}

impl Default for RichText {
    fn default() -> Self {
        Self {
            text: String::new(),
            styles: Vec::new(),
            kinds: vec![Kind::Paragraph],
        }
    }
}

fn children(node: &Value) -> &[Value] {
    let content = node.get("content").and_then(Value::as_array);
    content.map_or(&[], Vec::as_slice)
}

impl RichText {
    pub fn from_doc(doc: Option<&Value>) -> Self {
        let mut lines = Vec::new();
        for node in doc.map_or(&[][..], children) {
            let kind = match node.get("type").and_then(Value::as_str) {
                Some("bulletList") => Kind::Bullet,
                Some("orderedList") => Kind::Number,
                _ => {
                    lines.push((Kind::Paragraph, runs_of(node)));
                    continue;
                }
            };
            lines.extend(children(node).iter().map(|item| (kind, runs_of(item))));
        }
        let mut rich = Self::default();
        if lines.is_empty() {
            return rich;
        }
        rich.kinds.clear();
        for (kind, runs) in lines {
            if !rich.kinds.is_empty() {
                rich.text.push('\n');
                rich.styles.push(Style::default());
            }
            rich.kinds.push(kind);
            for run in runs {
                let text = run.text.replace('\n', " ");
                let style = Style {
                    bold: run.bold,
                    italic: run.italic,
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
        let mut content: Vec<Value> = Vec::new();
        let mut last = Kind::Paragraph;
        for (range, kind) in self.lines() {
            let mut paragraph = paragraph_node(&self.runs(range));
            if children(&paragraph).is_empty() {
                paragraph = json!({ "type": "paragraph" });
            }
            if kind == Kind::Paragraph {
                content.push(paragraph);
            } else {
                let item = json!({ "type": "listItem", "content": [paragraph] });
                let open = content.last_mut().filter(|_| last == kind);
                match open.and_then(|list| list["content"].as_array_mut()) {
                    Some(items) => items.push(item),
                    None => {
                        let list = if kind == Kind::Bullet {
                            "bulletList"
                        } else {
                            "orderedList"
                        };
                        content.push(json!({ "type": list, "content": [item] }));
                    }
                }
            }
            last = kind;
        }
        let old: Vec<_> = current.map_or(&[][..], children).iter().collect();
        keep_unchanged(&old, &mut content);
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
        self.text.is_empty() && self.kinds == [Kind::Paragraph]
    }

    pub fn lines(&self) -> impl Iterator<Item = (Range<usize>, Kind)> {
        let mut start = 0;
        self.text
            .split('\n')
            .zip(&self.kinds)
            .map(move |(line, kind)| {
                let range = start..start + line.len();
                start = range.end + 1;
                (range, *kind)
            })
    }

    fn line_at(&self, offset: usize) -> usize {
        self.text[..offset].matches('\n').count()
    }

    /// The range of the line that holds a place.
    pub fn line_range(&self, offset: usize) -> Range<usize> {
        let start = self.text[..offset].rfind('\n').map_or(0, |at| at + 1);
        let end = self.text[offset..].find('\n');
        start..end.map_or(self.text.len(), |at| offset + at)
    }

    pub fn kind_at(&self, offset: usize) -> Kind {
        self.kinds[self.line_at(offset)]
    }

    /// The text of a range as runs of one style each.
    pub fn runs(&self, range: Range<usize>) -> Vec<Run> {
        let mut runs: Vec<Run> = Vec::new();
        let mut from = range.start;
        while from < range.end {
            let style = &self.styles[from];
            let same = self.styles[from..range.end]
                .iter()
                .take_while(|other| *other == style)
                .count();
            runs.push(Run {
                text: self.text[from..from + same].into(),
                bold: style.bold,
                italic: style.italic,
                href: style.href.as_deref().map(Into::into),
            });
            from += same;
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
        let kind = self.kinds[first];
        let added = std::iter::repeat_n(kind, text.matches('\n').count());
        self.kinds.splice(first + 1..=last, added);
        self.styles.splice(
            range.clone(),
            std::iter::repeat_n(style.clone(), text.len()),
        );
        self.text.replace_range(range, &text);
    }

    /// Ends the line. An empty item of a list ends the list instead. Gives the
    /// place of the caret.
    pub fn enter(&mut self, range: Range<usize>, style: &Style) -> usize {
        let line = self.line_range(range.start);
        if range.is_empty() && line.is_empty() && self.kind_at(range.start) != Kind::Paragraph {
            let at = self.line_at(range.start);
            self.kinds[at] = Kind::Paragraph;
            return range.start;
        }
        self.replace(range.clone(), "\n", style);
        range.start + 1
    }

    /// Takes the start of a list item out of its list. Gives whether it did.
    pub fn leave_list(&mut self, offset: usize) -> bool {
        let at = self.line_at(offset);
        let starts = self.line_range(offset).start == offset;
        if !starts || self.kinds[at] == Kind::Paragraph {
            return false;
        }
        self.kinds[at] = Kind::Paragraph;
        true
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

    pub fn is_kind(&self, range: &Range<usize>, kind: Kind) -> bool {
        let lines = self.line_at(range.start)..=self.line_at(range.end);
        self.kinds[lines].iter().all(|line| *line == kind)
    }

    /// Makes a list of the lines, or paragraphs when they are that list.
    pub fn toggle_kind(&mut self, range: &Range<usize>, kind: Kind) {
        let next = if self.is_kind(range, kind) {
            Kind::Paragraph
        } else {
            kind
        };
        let lines = self.line_at(range.start)..=self.line_at(range.end);
        self.kinds[lines].fill(next);
    }

    /// The whole link that a range touches, with its address.
    pub fn link_at(&self, range: &Range<usize>) -> Option<(Range<usize>, Rc<str>)> {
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
        let href: Option<Rc<str>> = address.and_then(safe_href).map(Into::into);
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
    fn a_list_grows_with_enter_and_ends_with_an_empty_item() {
        let mut rich = read("one");
        rich.toggle_kind(&(0..0), Kind::Bullet);
        let at = rich.enter(3..3, &Style::default());
        rich.replace(at..at, "two", &Style::default());
        assert_eq!(write(&rich), "- one\n- two");
        let at = rich.enter(7..7, &Style::default());
        assert_eq!(rich.enter(at..at, &Style::default()), at);
        assert_eq!(rich.kind_at(at), Kind::Paragraph);
        assert!(rich.leave_list(0));
        assert_eq!(rich.kind_at(0), Kind::Paragraph);
        assert!(!rich.leave_list(0));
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
