//! The signs of the lists in a `.docx`. Each numbered list counts on its own.
//! It mirrors `docx-numbering.ts` of the web app, and it writes the same XML as
//! the library there.

use std::fmt::Write as _;

use crate::rich::{RichBlock, RichList};
use crate::rich_rows::{RichRow, Sign, rows_of};

/// Word has nine levels in a list.
const WORD_LEVELS: usize = 9;
/// From this level on, a sub-point has no more indent, as on the page.
const DEEPEST_INDENT: usize = 3;
/// The indent of a first level in Word's own list with dots, in twips.
const FIRST_INDENT: usize = 720;
const INDENT_STEP: usize = 360;
/// Word's own list with dots is the first one of every file.
const OWN_DOTS: usize = 1;

/// A list that the file defines beside Word's own dots.
#[derive(Clone, Copy, PartialEq)]
enum Made {
    /// The sub-points with a dot, of all lists.
    Dots,
    /// A numbered list, by its place in the document.
    Numbers(usize),
}

#[derive(Default)]
pub(crate) struct Numbering {
    /// The first number of each numbered list, in the order of the document.
    starts: Vec<usize>,
    /// The lists that a line of the document is in, in the order of the lines.
    used: Vec<Made>,
}

fn text_indent(level: usize) -> usize {
    FIRST_INDENT + (level.min(DEEPEST_INDENT) - 1) * INDENT_STEP
}

fn numbered_in<'a>(list: &'a RichList, out: &mut Vec<&'a RichList>) {
    if list.ordered {
        out.push(list);
    }
    for block in list.items.iter().flatten() {
        if let RichBlock::List(inside) = block {
            numbered_in(inside, out);
        }
    }
}

impl Numbering {
    fn sign(&mut self, level: usize, made: Option<Made>) -> String {
        let id = made.map_or(OWN_DOTS, |made| {
            let at = self.used.iter().position(|used| *used == made);
            let at = at.unwrap_or_else(|| {
                self.used.push(made);
                self.used.len() - 1
            });
            OWN_DOTS + 1 + at
        });
        let level = level.min(WORD_LEVELS) - 1;
        format!(
            "<w:pStyle w:val=\"ListParagraph\"/><w:numPr><w:ilvl w:val=\"{level}\"/><w:numId w:val=\"{id}\"/></w:numPr>"
        )
    }

    /// The printed lines of a list. Each one has the properties that stand
    /// before and after the spacing of its paragraph.
    pub fn rows<'a>(&mut self, list: &'a RichList) -> Vec<(RichRow<'a>, String, String)> {
        let mut numbered = Vec::new();
        numbered_in(list, &mut numbered);
        let first = self.starts.len();
        self.starts.extend(numbered.iter().map(|list| list.start));
        let rows = rows_of(list).into_iter().map(|row| {
            if row.is_more {
                let indent = format!("<w:ind w:left=\"{}\"/>", text_indent(row.level));
                return (row, String::new(), indent);
            }
            let made = match row.sign {
                Sign::Dot => (row.level > 1).then_some(Made::Dots),
                Sign::Number(_) => {
                    let at = numbered
                        .iter()
                        .position(|list| std::ptr::eq(*list, row.list));
                    at.map(|at| Made::Numbers(first + at))
                }
            };
            (row, self.sign(row.level, made), String::new())
        });
        rows.collect()
    }

    /// The part that defines the lists. `shared` is the part of a file with
    /// Word's own dots only.
    pub fn part(&self, shared: &str) -> String {
        let has_dots = self.used.contains(&Made::Dots);
        let lists = has_dots.then_some(Made::Dots).into_iter();
        let lists = lists.chain((0..self.starts.len()).map(Made::Numbers));
        let lists: Vec<Made> = lists.collect();
        let mut defined = String::new();
        for (index, made) in lists.iter().enumerate() {
            let _ = write!(
                defined,
                "<w:abstractNum w:abstractNumId=\"{}\" w15:restartNumberingAfterBreak=\"0\"><w:multiLevelType w:val=\"hybridMultilevel\"/>",
                OWN_DOTS + 1 + index
            );
            for level in 1..=WORD_LEVELS {
                let (format, sign) = match made {
                    Made::Dots => ("bullet", "\u{25cf}".into()),
                    Made::Numbers(_) => ("decimal", format!("%{level}.")),
                };
                let _ = write!(
                    defined,
                    "<w:lvl w:ilvl=\"{}\" w15:tentative=\"1\"><w:start w:val=\"{}\"/><w:numFmt w:val=\"{format}\"/><w:lvlText w:val=\"{sign}\"/><w:lvlJc w:val=\"left\"/><w:pPr><w:ind w:left=\"{}\" w:hanging=\"{INDENT_STEP}\"/></w:pPr></w:lvl>",
                    level - 1,
                    self.start_of(*made),
                    text_indent(level)
                );
            }
            defined.push_str("</w:abstractNum>");
        }
        let mut used = String::new();
        for (index, made) in self.used.iter().enumerate() {
            let at = lists.iter().position(|list| list == made).unwrap_or(0);
            let _ = write!(
                used,
                "<w:num w:numId=\"{}\"><w:abstractNumId w:val=\"{}\"/><w:lvlOverride w:ilvl=\"0\"><w:startOverride w:val=\"{}\"/></w:lvlOverride></w:num>",
                OWN_DOTS + 1 + index,
                OWN_DOTS + 1 + at,
                self.start_of(*made)
            );
        }
        shared
            .replacen("<w:num ", &format!("{defined}<w:num "), 1)
            .replace("</w:numbering>", &format!("{used}</w:numbering>"))
    }

    fn start_of(&self, made: Made) -> usize {
        match made {
            Made::Dots => 1,
            Made::Numbers(at) => self.starts[at],
        }
    }
}
