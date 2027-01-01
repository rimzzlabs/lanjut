//! The printed lines of a rich text, in reading order. Each export draws a list
//! from its rows, so the levels and the numbers are the same everywhere. It
//! mirrors `packages/resume/src/rich-rows.ts`.

use serde_json::Value;

use crate::rich::{RichBlock, RichList, Run, blocks_of, is_empty, runs_text};

/// What stands before an item.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sign {
    Dot,
    Number(usize),
}

/// One printed line of a list.
#[derive(Clone, Copy, Debug)]
pub struct RichRow<'a> {
    /// 1 for an item of the outer list.
    pub level: usize,
    /// The sign of its item.
    pub sign: Sign,
    /// A paragraph after the first one of its item. It prints no sign, and it
    /// starts under the text of the item.
    pub is_more: bool,
    pub runs: &'a [Run],
    /// The list that the item is in.
    pub list: &'a RichList,
}

impl RichRow<'_> {
    /// Whether a page break can part this row from the one before it. It never
    /// parts a text from the first sub-point under it.
    pub fn starts_group(&self, before: &Self) -> bool {
        if self.is_more {
            self.level != before.level
        } else {
            self.level <= before.level
        }
    }

    fn text(&self) -> String {
        let text = runs_text(self.runs);
        if text.is_empty() {
            return text;
        }
        let mut sign = match self.sign {
            Sign::Dot => "- ".into(),
            Sign::Number(number) => format!("{number}. "),
        };
        if self.is_more {
            sign = " ".repeat(sign.len());
        }
        format!("{}{sign}{text}", "  ".repeat(self.level - 1))
    }
}

/// A sub-list goes one level in, but only under a text. When its item has no
/// text above it, it takes the level of that item, so no dot stands alone.
fn add_rows<'a>(list: &'a RichList, level: usize, rows: &mut Vec<RichRow<'a>>) {
    let mut number = list.start;
    for item in &list.items {
        let mut has_sign = false;
        for block in item {
            let runs = match block {
                RichBlock::Paragraph(runs) => runs,
                RichBlock::List(inside) => {
                    add_rows(inside, level + usize::from(has_sign), rows);
                    continue;
                }
            };
            let sign = if list.ordered {
                Sign::Number(number)
            } else {
                Sign::Dot
            };
            rows.push(RichRow {
                level,
                sign,
                is_more: has_sign,
                runs,
                list,
            });
            has_sign = true;
        }
        number += usize::from(has_sign);
    }
}

pub fn rows_of(list: &RichList) -> Vec<RichRow<'_>> {
    let mut rows = Vec::new();
    add_rows(list, 1, &mut rows);
    rows
}

fn goes_on(list: &RichList, before: &RichList) -> bool {
    list.ordered == before.ordered
        && (!list.ordered || before.start + before.items.len() == list.start)
}

/// The lists that a list prints as. Each item of them starts with a text, so a
/// sub-list with no text above it stands between the items of the outer list.
pub fn printed_lists(list: &RichList) -> Vec<RichList> {
    let mut out: Vec<RichList> = Vec::new();
    let mut add = |piece: RichList| match out.last_mut() {
        Some(last) if goes_on(&piece, last) => last.items.extend(piece.items),
        _ => out.push(piece),
    };
    let mut start = list.start;
    for item in &list.items {
        let is_text = |block: &RichBlock| matches!(block, RichBlock::Paragraph(_));
        let at = item.iter().position(is_text).unwrap_or(item.len());
        for block in &item[..at] {
            if let RichBlock::List(inside) = block {
                printed_lists(inside).into_iter().for_each(&mut add);
            }
        }
        if at == item.len() {
            continue;
        }
        let own = item[at..].iter().flat_map(|block| match block {
            RichBlock::Paragraph(_) => vec![block.clone()],
            RichBlock::List(inside) => printed_lists(inside)
                .into_iter()
                .map(RichBlock::List)
                .collect(),
        });
        add(RichList {
            ordered: list.ordered,
            start,
            items: vec![own.collect()],
        });
        start += 1;
    }
    out
}

/// The runs of each printed line, in reading order.
pub fn printed_runs(blocks: &[RichBlock]) -> Vec<&[Run]> {
    let lines = blocks.iter().flat_map(|block| match block {
        RichBlock::Paragraph(runs) => vec![runs.as_slice()],
        RichBlock::List(list) => rows_of(list).into_iter().map(|row| row.runs).collect(),
    });
    lines.collect()
}

fn add_places(blocks: &[RichBlock], row: &mut usize, places: &mut Vec<(usize, usize)>) {
    for block in blocks {
        let list = match block {
            RichBlock::Paragraph(runs) => {
                let mut col = 0;
                for run in runs {
                    places.push((*row, col));
                    col += run.text.len();
                }
                *row += usize::from(!runs_text(runs).is_empty());
                continue;
            }
            RichBlock::List(list) => list,
        };
        for item in &list.items {
            // The editor keeps an empty line over a lone sub-list.
            let is_bare = matches!(item.first(), Some(RichBlock::List(_)));
            *row += usize::from(is_bare && !is_empty(item));
            add_places(item, row, places);
        }
    }
}

/// The line of the editor and the byte that each printed run of a document
/// starts at. The editor has no line for a text that prints nothing.
pub(crate) fn run_places(doc: Option<&Value>) -> Vec<(usize, usize)> {
    let mut places = Vec::new();
    add_places(&blocks_of(doc), &mut 0, &mut places);
    places
}

/// The words of each paragraph and of each item, also one in a sub-list.
pub fn plain_lines(blocks: &[RichBlock]) -> Vec<String> {
    printed_runs(blocks).into_iter().map(runs_text).collect()
}

/// One line for each paragraph and for each item, for the plain text export.
pub fn text_lines(blocks: &[RichBlock]) -> Vec<String> {
    let lines = blocks.iter().flat_map(|block| match block {
        RichBlock::Paragraph(runs) => vec![runs_text(runs)],
        RichBlock::List(list) => rows_of(list).iter().map(RichRow::text).collect(),
    });
    lines.filter(|line| !line.is_empty()).collect()
}
