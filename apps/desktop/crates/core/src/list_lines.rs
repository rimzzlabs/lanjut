//! The Markdown lines of a list, for the two writers: the text of a field and
//! the code mode. It mirrors `packages/resume/src/interchange/list-lines.ts`.

use crate::rich::{RichBlock, RichList, Run};

/// What the two writers do in a different way.
pub(crate) struct ListStyle {
    /// The text beside the sign of an item.
    pub text: fn(&[Run]) -> String,
    /// A paragraph on a line of its own, which must not read as an item.
    pub paragraph: fn(&[Run]) -> String,
    /// Two lists of one kind in a row take other signs, where the reader would
    /// take them for one list.
    pub alternates: bool,
}

fn starts_with_text(list: &RichList) -> bool {
    let first = list.items.first().and_then(|item| item.first());
    matches!(first, Some(RichBlock::Paragraph(_)))
}

/// Whether a block of an item must leave a line free above it.
fn needs_gap(before: &RichBlock, block: &RichBlock) -> bool {
    match (before, block) {
        (_, RichBlock::Paragraph(_)) => true,
        (RichBlock::List(before), RichBlock::List(list)) => before.ordered == list.ordered,
        // Markdown takes these for more words of the paragraph above them.
        (RichBlock::Paragraph(_), RichBlock::List(list)) => {
            !starts_with_text(list) || (list.ordered && list.start != 1)
        }
    }
}

impl ListStyle {
    /// The lines of each block, and whether it must leave a line free above it
    /// inside an item.
    pub fn blocks(&self, blocks: &[RichBlock]) -> Vec<(bool, Vec<String>)> {
        let mut out = Vec::new();
        let mut before: Option<&RichBlock> = None;
        let mut is_other = false;
        for block in blocks {
            let gap = before.is_some_and(|before| needs_gap(before, block));
            let lines = match block {
                RichBlock::Paragraph(runs) if before.is_none() => vec![(self.text)(runs)],
                RichBlock::Paragraph(runs) => vec![(self.paragraph)(runs)],
                RichBlock::List(list) => {
                    let same_kind = matches!(
                        before, Some(RichBlock::List(before)) if before.ordered == list.ordered
                    );
                    is_other = self.alternates && same_kind && !is_other;
                    self.list(list, is_other)
                }
            };
            out.push((gap, lines));
            before = Some(block);
        }
        out
    }

    /// The content of an item starts where its text starts, so a sub-list goes
    /// in by the width of the sign above it.
    pub fn list(&self, list: &RichList, is_other: bool) -> Vec<String> {
        let mut out = Vec::new();
        for (index, item) in list.items.iter().enumerate() {
            let number = list.start + index;
            let sign = match (list.ordered, is_other) {
                (true, false) => format!("{number}."),
                (true, true) => format!("{number})"),
                (false, false) => "-".into(),
                (false, true) => "+".into(),
            };
            let mut lines = Vec::new();
            for (gap, block) in self.blocks(item) {
                if gap {
                    lines.push(String::new());
                }
                lines.extend(block);
            }
            let mut lines = lines.into_iter();
            // An item with no text is its sign alone, with the sub-list under it.
            out.push(if matches!(item.first(), Some(RichBlock::Paragraph(_))) {
                format!("{sign} {}", lines.next().unwrap_or_default())
            } else {
                sign.clone()
            });
            let indent = " ".repeat(sign.len() + 1);
            out.extend(lines.map(|line| {
                if line.is_empty() {
                    line
                } else {
                    format!("{indent}{line}")
                }
            }));
        }
        out
    }
}
