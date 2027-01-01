//! What Enter, Backspace, Tab, and the list buttons do to the lines of a rich
//! text. The rules are those of the web app's editor (ProseMirror's lists).

use std::ops::Range;

use crate::rich_edit::{Kind, Line, RichText, Style};

/// The deepest list. A file with more could not be read again, because the
/// reader of JSON stops at 128 levels and each list takes four.
pub(crate) const DEEPEST: usize = 24;

/// Items of one list with all that is in them.
struct Items {
    first: usize,
    last: usize,
    level: usize,
}

impl RichText {
    /// Moves the lines up that lost the item they were in, with what is in
    /// them.
    ///
    /// It holds the one rule of the shape: a style for each byte, and a row for
    /// each line. Every edit ends here.
    pub(crate) fn settle(&mut self) {
        let lines = self.text.matches('\n').count() + 1;
        #[cfg(test)]
        assert_eq!(
            (self.rows.len(), self.styles.len()),
            (lines, self.text.len())
        );
        self.rows.resize(lines, Line::new(Kind::Paragraph, 0));
        self.styles.resize(self.text.len(), Style::default());
        let (mut shift, mut from, mut above) = (0, 0, None);
        for line in &mut self.rows {
            if line.level < from {
                shift = 0;
            }
            let highest = above.unwrap_or(0) + usize::from(line.is_item());
            let highest = highest.min(DEEPEST);
            let mut level = line.level.saturating_sub(shift);
            if level > highest {
                if shift == 0 {
                    from = line.level;
                }
                shift += level - highest;
                level = highest;
            }
            line.level = level;
            if line.is_item() && line.level == 0 {
                line.level = 1;
            }
            above = Some(line.level);
        }
    }

    /// Whether a line belongs to the item above it that is at `level`.
    pub(crate) fn is_inside(&self, line: usize, level: usize) -> bool {
        let row = self.rows.get(line);
        row.is_some_and(|row| row.level > level || (row.level == level && !row.is_item()))
    }

    /// The item at `level` that holds a line.
    pub(crate) fn item_of(&self, line: usize, level: usize) -> Option<usize> {
        let at = (0..=line)
            .rev()
            .find(|at| !self.is_inside(*at, level) || *at == 0)?;
        let row = self.row(at);
        (row.is_item() && row.level == level).then_some(at)
    }

    /// The items of one list that a selection touches. In two lists of one
    /// item, that is the item that holds both.
    fn items(&self, range: &Range<usize>) -> Option<Items> {
        let (from, to) = (self.line_at(range.start), self.line_at(range.end));
        let rows = self.rows.iter().take(to + 1).skip(from);
        let highest = rows.map(|row| row.level).min()?;
        (1..=highest).rev().find_map(|level| {
            let first = self.item_of(from, level)?;
            let mut last = to;
            while self.is_inside(last + 1, level) {
                last += 1;
            }
            let mut rest = first + 1..=last;
            let one_list = rest.all(|at| self.is_inside(at, level) || self.goes_on(at, level));
            one_list.then_some(Items { first, last, level })
        })
    }

    /// The item before one in the same list.
    pub(crate) fn item_before(&self, line: usize) -> Option<usize> {
        let row = self.row(line);
        if row.opens.is_some() {
            return None;
        }
        let before = self.item_of(line.checked_sub(1)?, row.level)?;
        (self.row(before).kind == row.kind).then_some(before)
    }

    /// How many items a place is in.
    pub fn level_at(&self, offset: usize) -> usize {
        self.row(self.line_at(offset)).level
    }

    /// Puts the items of a selection in the item above them. The first item of
    /// a list has none. Gives whether it did.
    pub fn sink(&mut self, range: &Range<usize>) -> bool {
        let Some(items) = self.items(range) else {
            return false;
        };
        if self.item_before(items.first).is_none() {
            return false;
        }
        let rows = self.rows_in(items.first, items.last);
        if rows.iter().any(|line| line.level >= DEEPEST) {
            return false;
        }
        for line in self.rows_in(items.first, items.last) {
            line.level += 1;
        }
        true
    }

    /// Takes the items of a selection out of their list, into the list around
    /// it, or out of all lists. Gives whether it did.
    pub fn lift(&mut self, range: &Range<usize>) -> bool {
        let Some(items) = self.items(range) else {
            return false;
        };
        let (level, around) = (items.level, items.level - 1);
        let after = items.last + 1;
        // The items that stay keep the first number of their list.
        let stays = self.goes_on(after, level).then(|| self.row(after).kind);
        if stays.is_some() {
            let opens = self.row(self.first_of(items.first)).opens.clone();
            self.start_as(after, opens);
        }
        let kind = self
            .item_of(items.first, around)
            .filter(|_| around > 0)
            .map_or(Kind::Paragraph, |at| self.row(at).kind);
        for line in self.rows_in(items.first, items.last) {
            if line.is_item() && line.level == items.level {
                line.kind = kind;
                line.opens = None;
            }
            line.level -= 1;
        }
        // Under the item that went out, they go on with the list that it holds.
        if stays.is_some() && around > 0 && self.list_above(after, level) == stays {
            self.set_row(after, Line::new(self.row(after).kind, level));
        }
        let next = self.row(after);
        if around == 0 && stays.is_none() && next.opens.is_none() && next.is_item() {
            self.part(after);
        }
        if around > 0 {
            self.end_list(after, level, kind);
        }
        self.settle();
        true
    }

    /// What came after a list in its item is an item of its own, once an item
    /// of that list went out.
    fn end_list(&mut self, mut at: usize, level: usize, kind: Kind) {
        while self.rows.get(at).is_some_and(|row| row.level >= level) {
            at += 1;
        }
        if let Some(line) = self.rows.get_mut(at)
            && line.level + 1 == level
            && !line.is_item()
        {
            line.kind = kind;
        }
    }

    /// The first item of the list that an item is in.
    pub(crate) fn first_of(&self, item: usize) -> usize {
        let mut first = item;
        while let Some(before) = self.item_before(first) {
            first = before;
        }
        first
    }

    /// Ends the line, and gives the place of the caret. An empty line at the
    /// end of an item leaves the list instead.
    pub fn enter(&mut self, range: Range<usize>, style: &Style) -> usize {
        let at = self.line_at(range.start);
        if !range.is_empty() && range == (0..self.len()) {
            // The web keeps the sign of the first item over a new text.
            *self = Self {
                text: "\n".into(),
                styles: vec![Style::default()],
                rows: vec![self.row(0).clone(), Line::new(Kind::Paragraph, 0)],
            };
            return 1;
        }
        let level = self.row(at).level;
        let empty = range.is_empty() && self.line_range(range.start).is_empty();
        if empty && level > 0 && !self.is_inside(at + 1, level) {
            let ends_list = self.rows.get(at + 1).is_none_or(|next| next.level < level);
            let around = self.item_of(at, level - 1).filter(|_| level > 1);
            let kind = around.filter(|_| ends_list).map(|at| self.row(at).kind);
            if self.goes_on(at + 1, level) {
                let item = self
                    .item_of(at, level)
                    .map_or(at, |item| self.first_of(item));
                let opens = self.row(item).opens.clone();
                self.start_as(at + 1, opens);
            }
            if let Some(kind) = kind {
                self.end_list(at + 1, level, kind);
            }
            self.set_row(at, Line::new(kind.unwrap_or(Kind::Paragraph), level - 1));
            return range.start;
        }
        let one_line = at == self.line_at(range.end);
        self.replace(range.clone(), "\n", style);
        if !one_line {
            self.set_row(at + 1, Line::new(Kind::Paragraph, level));
            return range.start + 1;
        }
        // A second paragraph of an item splits the item.
        if level > 0
            && !self.row(at).is_item()
            && let Some(item) = self.item_of(at, level)
        {
            let kind = self.row(item).kind;
            self.rows_in(at + 1, at + 1)
                .iter_mut()
                .for_each(|line| line.kind = kind);
        }
        range.start + 1
    }

    /// Whether every line of a selection is in a list of this kind.
    pub fn is_kind(&self, range: &Range<usize>, kind: Kind) -> bool {
        let lines = self.line_at(range.start)..=self.line_at(range.end);
        let mut items = lines.map(|at| self.item_of(at, self.row(at).level));
        items.all(|item| item.is_some_and(|item| self.row(item).kind == kind))
    }

    /// Makes a list of the lines. Lines of that list leave it, and a list of
    /// the other kind changes as a whole.
    pub fn toggle_kind(&mut self, range: &Range<usize>, kind: Kind) {
        let (first, last) = (self.line_at(range.start), self.line_at(range.end));
        let in_one_block = (first + 1..=last).all(|at| {
            let row = self.row(at);
            row.level > 1 || self.is_inside(at, 1) || self.goes_on(at, 1)
        });
        let item = self.item_of(first, self.row(first).level);
        if let Some(item) = item.filter(|_| first == last || in_one_block) {
            if self.row(item).kind == kind {
                self.lift(range);
            } else {
                self.change_list(self.first_of(item), kind);
            }
            return;
        }
        // Lists under a paragraph go into its item.
        let deeper = usize::from(self.row(first).level == 0);
        for line in self.rows_in(first, last) {
            if line.level == 0 || deeper == 0 {
                *line = Line::new(kind, 1);
            } else {
                line.level += deeper;
            }
        }
        let mut next = last + 1;
        while deeper > 0
            && self.rows.get(next).is_some_and(|row| row.level > 0)
            && self.row(last).level > 1
        {
            self.rows_in(next, next)
                .iter_mut()
                .for_each(|line| line.level += 1);
            next += 1;
        }
        self.go_on_under(last);
        self.settle();
    }

    /// Gives a whole list another kind. Lists of that kind beside it become one
    /// list with it.
    pub(crate) fn change_list(&mut self, first: usize, kind: Kind) {
        let level = self.row(first).level;
        let mut items = vec![first];
        let mut at = first + 1;
        while self.is_inside(at, level) || self.goes_on(at, level) {
            if !self.is_inside(at, level) {
                items.push(at);
            }
            at += 1;
        }
        for item in items {
            self.set_row(item, Line::new(kind, level));
        }
        if let Some(next) = self.rows.get_mut(at)
            && next.kind == kind
            && next.level == level
        {
            next.opens = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::*;

    fn item(text: &str, inside: &[Value]) -> Value {
        let mut content = vec![paragraph(text)];
        content.extend_from_slice(inside);
        json!({ "type": "listItem", "content": content })
    }

    fn paragraph(text: &str) -> Value {
        json!({ "type": "paragraph", "content": [{ "type": "text", "text": text }] })
    }

    fn list(name: &str, items: &[Value]) -> Value {
        json!({ "type": name, "content": items })
    }

    fn doc(content: &[Value]) -> Value {
        json!({ "type": "doc", "content": content })
    }

    fn nested() -> Value {
        let inner = list("orderedList", &[item("b", &[]), item("c", &[])]);
        doc(&[
            paragraph("top"),
            list(
                "bulletList",
                &[item("a", &[paragraph("more"), inner]), item("d", &[])],
            ),
        ])
    }

    /// `-1 a` is a bullet at level 1, `.0 a` a paragraph outside of lists.
    fn shape(rich: &RichText) -> String {
        let line = |(range, line): (Range<usize>, &Line)| {
            let mark = match line.kind {
                Kind::Paragraph => '.',
                Kind::Bullet => '-',
                Kind::Number => '#',
            };
            format!("{mark}{} {}", line.level, &rich.text()[range])
        };
        rich.lines().map(line).collect::<Vec<_>>().join("|")
    }

    #[test]
    fn an_edit_in_a_list_keeps_the_lists_inside_it() {
        let old = nested();
        let mut rich = RichText::from_doc(Some(&old));
        assert_eq!(shape(&rich), ".0 top|-1 a|.1 more|#2 b|#2 c|-1 d");
        assert_eq!(rich.to_doc(None), old);
        let at = rich.text().find('b').unwrap();
        rich.replace(at..at + 1, "bee", &Style::default());
        let next = rich.to_doc(Some(&old));
        let inner = "/content/1/content/0/content/2";
        assert_eq!(
            next.pointer(&format!("{inner}/type")).unwrap(),
            "orderedList"
        );
        assert_eq!(
            next.pointer(&format!("{inner}/content/0/content/0/content/0/text"))
                .unwrap(),
            "bee"
        );
        assert_eq!(
            next["content"][1]["content"][1],
            old["content"][1]["content"][1]
        );
    }

    #[test]
    fn two_lists_side_by_side_stay_two_and_keep_their_first_number() {
        let mut second = list("orderedList", &[item("b", &[])]);
        second["attrs"] = json!({ "start": 4 });
        let old = doc(&[
            list("bulletList", &[item("x", &[])]),
            list("bulletList", &[item("a", &[])]),
            second,
        ]);
        let mut rich = RichText::from_doc(Some(&old));
        assert_eq!(rich.to_doc(None), old);
        let end = rich.len();
        rich.replace(end..end, "!", &Style::default());
        assert_eq!(rich.to_doc(Some(&old))["content"][2]["attrs"]["start"], 4);
    }

    #[test]
    fn tab_nests_an_item_with_what_is_in_it_and_shift_tab_brings_it_back() {
        let mut rich = RichText::from_doc(Some(&nested()));
        let d = rich.len();
        assert!(rich.sink(&(d..d)));
        assert_eq!(shape(&rich), ".0 top|-1 a|.1 more|#2 b|#2 c|-2 d");
        // The change shows in what is saved, although it prints the same.
        assert_ne!(rich.to_doc(Some(&nested())), nested());
        assert!(rich.lift(&(d..d)));
        assert_eq!(rich.to_doc(None), nested());
        // The first item of a list has no item to go into.
        let a = rich.text().find('a').unwrap();
        assert!(!rich.sink(&(a..a)));
        assert!(!rich.sink(&(0..0)));
    }

    #[test]
    fn a_lifted_item_takes_the_items_under_it_along() {
        let mut rich = RichText::from_doc(Some(&nested()));
        let b = rich.text().find('b').unwrap();
        assert!(rich.lift(&(b..b)));
        assert_eq!(shape(&rich), ".0 top|-1 a|.1 more|-1 b|#2 c|-1 d");
        let a = rich.text().find('a').unwrap();
        assert!(rich.lift(&(a..a)));
        assert_eq!(shape(&rich), ".0 top|.0 a|.0 more|-1 b|#2 c|-1 d");
    }

    #[test]
    fn enter_on_an_empty_item_goes_out_one_list_at_a_time() {
        let inner = list("bulletList", &[item("b", &[])]);
        let old = doc(&[list("orderedList", &[item("a", &[inner])])]);
        let mut rich = RichText::from_doc(Some(&old));
        let plain = Style::default();
        let at = rich.enter(3..3, &plain);
        assert_eq!(shape(&rich), "#1 a|-2 b|-2 ");
        assert_eq!(rich.enter(at..at, &plain), at);
        assert_eq!(shape(&rich), "#1 a|-2 b|#1 ");
        rich.enter(at..at, &plain);
        assert_eq!(shape(&rich), "#1 a|-2 b|.0 ");
    }

    #[test]
    fn backspace_at_the_start_of_an_item_joins_the_item_above_or_leaves_the_list() {
        let old = doc(&[
            list("bulletList", &[item("a", &[]), item("b", &[])]),
            paragraph("c"),
        ]);
        let mut rich = RichText::from_doc(Some(&old));
        assert_eq!(rich.back(4), Some(4));
        assert_eq!(shape(&rich), "-1 a|-1 b|-1 c");
        assert_eq!(rich.back(2), Some(2));
        assert_eq!(shape(&rich), "-1 a|.1 b|-1 c");
        assert_eq!(rich.back(2), Some(1));
        assert_eq!(rich.back(0), Some(0));
        assert_eq!(shape(&rich), ".0 ab|-1 c");
        assert_eq!(rich.back(0), None);
    }

    #[test]
    fn a_list_changes_its_kind_as_a_whole() {
        let mut rich = RichText::from_doc(Some(&nested()));
        let d = rich.len();
        rich.toggle_kind(&(d..d), Kind::Number);
        assert_eq!(shape(&rich), ".0 top|#1 a|.1 more|#2 b|#2 c|#1 d");
        rich.toggle_kind(&(d..d), Kind::Number);
        assert_eq!(shape(&rich), ".0 top|#1 a|.1 more|#2 b|#2 c|.0 d");
        rich.toggle_kind(&(0..0), Kind::Number);
        assert_eq!(shape(&rich), "#1 top|#1 a|.1 more|#2 b|#2 c|.0 d");
    }

    #[test]
    fn what_was_in_a_deleted_item_moves_up() {
        let mut rich = RichText::from_doc(Some(&nested()));
        let b = rich.text().find('b').unwrap();
        rich.replace(0..b, "", &Style::default());
        assert_eq!(shape(&rich), ".0 b|#1 c|-1 d");
    }
}
