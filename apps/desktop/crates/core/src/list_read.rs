//! Reads the paragraphs and the lists of a Markdown text. Each line is a
//! paragraph or an item. Two spaces or more, or a tab, put a line inside the
//! item above it, so the lists of other programs read too. It mirrors
//! `packages/resume/src/interchange/list-read.ts`.

use crate::rich::{RichBlock, RichList, Run};
use crate::text::{is_js_space, js_trim};

/// The deepest level that a text gives. The web keeps 40, but the reader of a
/// saved file stops at 128 steps into the JSON, and a level takes four. Deeper
/// items join this level with all their words.
const DEEPEST: usize = crate::rich_lists::DEEPEST;
const TAB_STOP: usize = 4;
/// Fewer spaces than this do not put a line inside the item above it.
const INSIDE: usize = 2;

/// A line of a rich text, with the item that it belongs to.
struct Line {
    /// How many items the line is in. An item is in itself.
    depth: usize,
    /// Whether an item has a number, and which one.
    item: Option<(bool, usize)>,
    /// The line is under an empty one, so an item starts a new list.
    is_fresh: bool,
    runs: Vec<Run>,
}

/// The sign of an item: whether it is a number, its number, and the text after
/// it, which can be empty.
fn sign_of(line: &str) -> Option<(bool, usize, &str)> {
    let digits = line.bytes().take_while(u8::is_ascii_digit).count();
    let rest = if digits == 0 {
        line.strip_prefix(['-', '*'])?
    } else {
        line[digits..].strip_prefix(['.', ')'])?
    };
    if !rest.is_empty() && !rest.starts_with(is_js_space) {
        return None;
    }
    let number = line[..digits].parse().ok();
    let number = number.filter(|number| *number <= 99_999_999).unwrap_or(1);
    Some((digits > 0, number, js_trim(rest)))
}

/// The column that a line starts in.
fn column_of(line: &str) -> usize {
    let lead = line.chars().take_while(|c| is_js_space(*c));
    lead.fold(0, |column, c| {
        if c == '\t' {
            column + TAB_STOP - column % TAB_STOP
        } else {
            column + c.len_utf16()
        }
    })
}

/// A sign alone is an item only when an item inside it comes next.
fn holds_next(line: &str, next: Option<&&str>) -> bool {
    next.is_some_and(|next| {
        sign_of(js_trim(next)).is_some() && column_of(next) >= column_of(line) + INSIDE
    })
}

fn read_lines(text: &str, read: fn(&str) -> Vec<Run>) -> Vec<Line> {
    let lines: Vec<&str> = text.split('\n').collect();
    let mut out = Vec::new();
    // The columns of the items around the line, from the outside in.
    let mut open: Vec<usize> = Vec::new();
    let mut is_fresh = false;
    for (index, raw) in lines.iter().enumerate() {
        let line = js_trim(raw);
        if line.is_empty() {
            is_fresh = true;
            continue;
        }
        let column = column_of(raw);
        while open.last().is_some_and(|item| column < item + INSIDE) {
            open.pop();
        }
        let sign = sign_of(line)
            .filter(|(_, _, rest)| !rest.is_empty() || holds_next(raw, lines.get(index + 1)));
        if sign.is_some() {
            open.push(column);
        }
        out.push(Line {
            depth: open.len().min(DEEPEST),
            item: sign.map(|(ordered, number, _)| (ordered, number)),
            is_fresh,
            runs: read(sign.map_or(line, |(_, _, rest)| rest)),
        });
        is_fresh = false;
    }
    out
}

/// The blocks of an item at `depth`, or of the text itself at 0.
fn blocks_in(
    lines: &mut std::iter::Peekable<std::vec::IntoIter<Line>>,
    depth: usize,
) -> Vec<RichBlock> {
    let mut blocks = Vec::new();
    // The list that the next item can join, which can still be empty.
    let mut list: Option<RichList> = None;
    let close = |list: &mut Option<RichList>, blocks: &mut Vec<RichBlock>| {
        let list = list.take().filter(|list| !list.items.is_empty());
        blocks.extend(list.map(RichBlock::List));
    };
    while let Some(line) =
        lines.next_if(|line| line.depth > depth || (line.depth == depth && line.item.is_none()))
    {
        let own = (!line.runs.is_empty()).then_some(RichBlock::Paragraph(line.runs));
        let Some((ordered, number)) = line.item else {
            close(&mut list, &mut blocks);
            blocks.extend(own);
            continue;
        };
        if line.is_fresh || list.as_ref().is_none_or(|list| list.ordered != ordered) {
            close(&mut list, &mut blocks);
        }
        let mut item: Vec<_> = own.into_iter().collect();
        item.extend(blocks_in(lines, depth + 1));
        let list = list.get_or_insert(RichList {
            ordered,
            start: if ordered { number } else { 1 },
            items: Vec::new(),
        });
        if !item.is_empty() {
            list.items.push(item);
        }
    }
    close(&mut list, &mut blocks);
    blocks
}

pub(crate) fn read_blocks(text: &str, read: fn(&str) -> Vec<Run>) -> Vec<RichBlock> {
    blocks_in(&mut read_lines(text, read).into_iter().peekable(), 0)
}
