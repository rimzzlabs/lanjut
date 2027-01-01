//! What Backspace and Delete do to the lines of a rich text. The rules are
//! those of the web app's editor (ProseMirror's `joinBackward`, `joinForward`,
//! and `deleteRange`), and `rich_keys` compares the two.

use std::ops::Range;
use std::sync::Arc;

use serde_json::Value;

use crate::rich_edit::{Kind, Line, RichText, Style};

impl RichText {
    /// Backspace with no selection, at a place that is the start of a line.
    /// Gives the place of the caret, and nothing if the text stays.
    pub fn back(&mut self, offset: usize) -> Option<usize> {
        if self.line_range(offset).start != offset {
            return None;
        }
        let at = self.line_at(offset);
        let row = self.row(at).clone();
        let level = row.level;
        if row.is_item() {
            if self.item_before(at).is_some() {
                // One more paragraph of the item above.
                self.set_row(at, Line::new(Kind::Paragraph, level));
            } else if let Some(kind) = self.list_above(at, level) {
                // The whole list goes on in the list above it.
                self.change_list(at, kind);
            } else if !self.leave_item(at) {
                return None;
            }
            self.settle();
            return Some(offset);
        }
        let above = at.checked_sub(1)?;
        // A paragraph under a list becomes its last item.
        if let Some(kind) = self
            .list_above(at, level + 1)
            .filter(|_| level < self.row(above).level)
        {
            self.set_row(at, Line::new(kind, level + 1));
            self.go_on_under(at);
            return Some(offset);
        }
        self.replace(offset - 1..offset, "", &Style::default());
        Some(offset - 1)
    }

    /// Delete with no selection, at a place that is the end of a line. Gives
    /// the place of the caret, and nothing if the text stays.
    pub fn delete_forward(&mut self, offset: usize) -> Option<usize> {
        if self.line_range(offset).end != offset {
            return None;
        }
        let at = self.line_at(offset);
        if self.pull_out(at) {
            return Some(offset);
        }
        if self.line_range(offset).is_empty() {
            return self.drop_empty(at, offset);
        }
        if offset == self.len() {
            return None;
        }
        self.back(offset + 1).map(|_| offset)
    }

    /// Takes a line with no words away. The first line of an item stays, unless
    /// another paragraph can take its place.
    fn drop_empty(&mut self, at: usize, offset: usize) -> Option<usize> {
        let row = self.row(at).clone();
        let next = self.rows.get(at + 1).cloned();
        if row.is_item() {
            next.filter(|next| !next.is_item() && next.level == row.level)?;
            self.set_row(at + 1, row);
        } else if self.rows.len() == 1 {
            return None;
        } else if next
            .is_some_and(|next| next.is_item() && next.opens.is_none() && next.level > row.level)
        {
            self.part(at + 1);
        }
        let last = offset == self.len();
        let gone = if last {
            offset - 1..offset
        } else {
            offset..offset + 1
        };
        self.rows.remove(at);
        self.styles.drain(gone.clone());
        self.text.replace_range(gone, "");
        self.settle();
        Some(offset - usize::from(last))
    }

    /// Delete before a sub-list that has more than texts in it: its items come
    /// out, and stand under the item that held them.
    fn pull_out(&mut self, at: usize) -> bool {
        let level = self.row(at).level;
        let Some(item) = self.item_of(at, level).filter(|_| level > 0) else {
            return false;
        };
        let kind = self.row(item).kind;
        let Some(first) = self.rows.get(at + 1) else {
            return false;
        };
        if !first.is_item() || first.level != level + 1 {
            return false;
        }
        let mut end = at + 2;
        while self.is_inside(end, level + 1) || self.goes_on(end, level + 1) {
            end += 1;
        }
        if !(at + 1..end).any(|row| self.is_inside(row, level + 1)) {
            return false;
        }
        for line in self.rows_in(at + 1, end - 1) {
            if line.is_item() && line.level == level + 1 {
                *line = Line::new(kind, level + 1);
            }
            line.level -= 1;
        }
        let mut rest = end;
        while self.is_inside(rest, level) {
            rest += 1;
        }
        self.swap_lines(at + 1, end, rest);
        self.settle();
        true
    }

    /// Changes the places of two groups of lines beside each other.
    fn swap_lines(&mut self, first: usize, second: usize, end: usize) {
        if second == end {
            return;
        }
        let mut lines: Vec<_> = self
            .lines()
            .map(|(range, line)| {
                let text = self.text[range.clone()].to_owned();
                (text, self.styles[range].to_vec(), line.clone())
            })
            .collect();
        lines[first..end].rotate_left(second - first);
        *self = Self {
            text: String::new(),
            styles: Vec::new(),
            rows: Vec::new(),
        };
        for (text, styles, line) in lines {
            if !self.rows.is_empty() {
                self.text.push('\n');
                self.styles.push(Style::default());
            }
            self.text.push_str(&text);
            self.styles.extend(styles);
            self.rows.push(line);
        }
    }

    /// The kind of the list that ends right above a line, in the same item or
    /// outside of all lists.
    pub(crate) fn list_above(&self, at: usize, level: usize) -> Option<Kind> {
        let above = at.checked_sub(1)?;
        let item = self.item_of(above, level)?;
        Some(self.row(item).kind)
    }

    /// Takes the first paragraph of the first item out of its list. An item
    /// with a sub-list right under its text stays.
    fn leave_item(&mut self, at: usize) -> bool {
        let row = self.row(at).clone();
        let next = self.rows.get(at + 1).cloned();
        if next.as_ref().is_some_and(|next| next.level > row.level) {
            return false;
        }
        if next.is_some_and(|next| !next.is_item() && next.level == row.level) {
            self.set_row(at + 1, row.clone());
        } else if self.goes_on(at + 1, row.level) {
            self.start_as(at + 1, row.opens);
        }
        self.set_row(at, Line::new(Kind::Paragraph, row.level - 1));
        true
    }

    /// Deletes a selection, and gives the place of the caret. Items that it
    /// covers from their first letter to their last go with their sign.
    pub fn delete(&mut self, range: Range<usize>) -> usize {
        if range == (0..self.len()) {
            *self = Self::default();
            return 0;
        }
        let (first, last) = (self.line_at(range.start), self.line_at(range.end));
        let from_start = self.line_range(range.start).start == range.start;
        if first < last && from_start {
            if self.line_range(range.end).end == range.end && self.is_whole(first, last) {
                return self.remove_lines(first, last, range);
            }
            let to_start = self.line_range(range.end).start == range.end;
            if to_start || self.is_beside(first, last) {
                return self.remove_before(first, last, range);
            }
        }
        self.replace(range.clone(), "", &Style::default());
        range.start
    }

    /// Whether the lines are one item with all that is in it, or one list.
    fn is_whole(&self, first: usize, last: usize) -> bool {
        let row = self.row(first);
        if !row.is_item() {
            return false;
        }
        let level = row.level;
        let mut lines = first + 1..=last;
        let end = self.row(last);
        // Two texts of one item leave its sign.
        if self.is_inside(last + 1, level) || (!end.is_item() && end.level == level) {
            return false;
        }
        if lines.clone().all(|at| self.is_inside(at, level)) {
            return true;
        }
        self.item_before(first).is_none()
            && !self.goes_on(last + 1, level)
            && lines.all(|at| self.is_inside(at, level) || self.goes_on(at, level))
    }

    /// Whether the last line is in a block after the one that starts at the
    /// first line, both in the same item, list, or text.
    fn is_beside(&self, first: usize, last: usize) -> bool {
        let row = self.row(first);
        let level = row.level;
        let mut between = first + 1..=last;
        if !row.is_item() {
            return between.all(|at| {
                self.row(at).level >= level && (level == 0 || self.is_inside(at, level))
            });
        }
        let in_list = |at| self.is_inside(at, level) || self.goes_on(at, level);
        if between.clone().all(in_list) {
            return !between.all(|at| self.is_inside(at, level));
        }
        let around = level - 1;
        self.item_before(first).is_none()
            && between.all(|at| {
                let line = self.row(at);
                line.level > around || (line.level == around && !line.is_item())
            })
    }

    fn remove_lines(&mut self, first: usize, last: usize, range: Range<usize>) -> usize {
        let opens = self.row(first).opens.clone();
        let level = self.row(first).level;
        if self.goes_on(last + 1, level) && self.item_before(first).is_none() {
            self.start_as(last + 1, opens);
        } else if self.rows.get(last + 1).is_some_and(|next| {
            next.is_item()
                && next.level == level
                && next.opens.is_none()
                && !self.goes_on(last + 1, level)
        }) {
            self.part(last + 1);
        }
        let at_end = range.end == self.len();
        let gone = if at_end {
            range.start.saturating_sub(1)..range.end
        } else {
            range.start..range.end + 1
        };
        self.rows.drain(first..=last);
        self.styles.drain(gone.clone());
        self.text.replace_range(gone.clone(), "");
        self.settle();
        if first == 0 { 0 } else { range.start - 1 }
    }

    /// Takes the lines from the first to the one before the last away, with
    /// the start of the last one. The last line stays in the items that hold
    /// it, and those have no words then.
    fn remove_before(&mut self, first: usize, last: usize, range: Range<usize>) -> usize {
        let mut line = self.with_start(last, first);
        let mut kept: Vec<Line> = Vec::new();
        for level in 1..=line.level {
            let Some(at) = self
                .item_of(last, level)
                .filter(|at| *at >= first && *at < last)
            else {
                continue;
            };
            let item = self.with_start(at, first);
            if level == line.level && !line.is_item() {
                line = item;
            } else {
                kept.push(item);
            }
        }
        let count = kept.len();
        kept.push(line);
        self.rows.splice(first..=last, kept);
        let text = "\n".repeat(count);
        self.styles
            .splice(range.clone(), std::iter::repeat_n(Style::default(), count));
        self.text.replace_range(range.clone(), &text);
        self.settle();
        range.start + count
    }

    /// Before a text goes that reaches from one list into the next one: what
    /// stays of the second list goes on in the first.
    pub(crate) fn join_lists(&mut self, first: usize, last: usize) {
        let level = self.row(last).level;
        if first == last || level != self.row(first).level || !self.row(last).is_item() {
            return;
        }
        let Some(item) = self.item_of(first, level) else {
            return;
        };
        let list = self.first_of(last);
        if list > first && list > item {
            self.change_list(list, self.row(item).kind);
        }
    }

    /// An item, with the first number of its list if that goes away from `from`
    /// on.
    fn with_start(&self, at: usize, from: usize) -> Line {
        let mut line = self.row(at).clone();
        if line.is_item() {
            let first = self.first_of(at);
            if first >= from {
                line.opens = self.row(first).opens.clone();
            }
        }
        line
    }

    /// Whether a line is the next item of the list before it at a level.
    pub(crate) fn goes_on(&self, at: usize, level: usize) -> bool {
        let Some(row) = self.rows.get(at) else {
            return false;
        };
        row.is_item() && row.level == level && self.item_before(at).is_some()
    }

    /// Makes a list of its own of the items from a line on.
    pub(crate) fn part(&mut self, at: usize) {
        self.start_as(at, None);
    }

    pub(crate) fn start_as(&mut self, at: usize, opens: Option<Arc<Value>>) {
        if let Some(line) = self.rows.get_mut(at) {
            line.opens = opens.or_else(|| Some(Arc::new(Value::Null)));
        }
    }

    /// The list under an item joins the list of that item, if both are of one
    /// kind.
    pub(crate) fn go_on_under(&mut self, at: usize) {
        let Line { kind, level, .. } = *self.row(at);
        let mut next = at + 1;
        while self.is_inside(next, level) {
            next += 1;
        }
        if let Some(next) = self.rows.get_mut(next)
            && next.kind == kind
            && next.level == level
        {
            next.opens = None;
        }
    }
}
