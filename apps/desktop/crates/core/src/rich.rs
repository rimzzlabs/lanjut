//! Rich text as linear blocks, the shape that every renderer reads. It
//! mirrors `packages/resume/src/rich-content.ts`.

use serde_json::Value;

use crate::links::safe_href;
use crate::text::js_trim;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Run {
    pub text: String,
    pub bold: bool,
    pub italic: bool,
    pub href: Option<String>,
}

/// A paragraph, or a list. `rich_rows` gives the lines that a list prints.
#[derive(Clone, Debug, PartialEq)]
pub enum RichBlock {
    Paragraph(Vec<Run>),
    List(RichList),
}

/// An item holds its own paragraphs and the lists inside it, in reading order.
#[derive(Clone, Debug, PartialEq)]
pub struct RichList {
    pub ordered: bool,
    /// The number of the first item. 1 for a list with dots.
    pub start: usize,
    pub items: Vec<Vec<RichBlock>>,
}

/// The deepest level that a list keeps, as on the web. Items below it join the
/// list of this level, with all their words.
pub const DEEPEST_LEVEL: usize = 40;

/// A long list has room to count on below the nine digits of Markdown.
const HIGHEST_START: f64 = 99_999_999.0;

fn children(node: &Value) -> &[Value] {
    node.get("content")
        .and_then(Value::as_array)
        .map_or(&[], Vec::as_slice)
}

fn node_type(node: &Value) -> &str {
    node.get("type").and_then(Value::as_str).unwrap_or("")
}

fn run_of(node: &Value, text: &str) -> Run {
    let mut run = Run {
        text: text.into(),
        ..Run::default()
    };
    let marks = node.get("marks").and_then(Value::as_array);
    for mark in marks.into_iter().flatten() {
        match node_type(mark) {
            "bold" => run.bold = true,
            "italic" => run.italic = true,
            "link" => {
                let href = mark.pointer("/attrs/href").and_then(Value::as_str);
                if let Some(href) = href.and_then(safe_href) {
                    run.href = Some(href);
                }
            }
            _ => {}
        }
    }
    run
}

fn collect_runs(node: &Value, runs: &mut Vec<Run>) {
    if node_type(node) != "text" {
        for child in children(node) {
            collect_runs(child, runs);
        }
        return;
    }
    let text = node.get("text").and_then(Value::as_str).unwrap_or("");
    if !text.is_empty() {
        runs.push(run_of(node, text));
    }
}

pub(crate) fn runs_of(node: &Value) -> Vec<Run> {
    let mut runs = Vec::new();
    collect_runs(node, &mut runs);
    runs
}

pub(crate) fn is_list(node: &Value) -> bool {
    matches!(node_type(node), "bulletList" | "orderedList")
}

/// The first number of a list, as the editor shows it. 1 for a broken one.
pub(crate) fn list_start(value: Option<&Value>) -> usize {
    let number = match value {
        Some(Value::Number(number)) => number.as_f64(),
        Some(Value::String(text)) if js_trim(text).is_empty() => Some(0.0),
        Some(Value::String(text)) => js_trim(text).parse().ok(),
        Some(Value::Bool(is_one)) => Some(f64::from(u8::from(*is_one))),
        _ => None,
    };
    let fits = |start: &f64| start.fract() == 0.0 && (0.0..=HIGHEST_START).contains(start);
    number.filter(fits).map_or(1, |start| start as usize)
}

fn paragraph_of(node: &Value) -> Option<RichBlock> {
    let runs = runs_of(node);
    (!runs.is_empty()).then_some(RichBlock::Paragraph(runs))
}

/// An empty paragraph beside other content of an item prints nothing.
fn item_blocks(item: &Value, level: usize) -> Vec<RichBlock> {
    let nodes = if is_list(item) {
        std::slice::from_ref(item)
    } else {
        children(item)
    };
    let blocks = nodes.iter().filter_map(|node| block_at(node, level + 1));
    let mut blocks: Vec<_> = blocks.collect();
    if blocks.iter().any(has_text) {
        blocks.retain(has_text);
    } else {
        blocks.truncate(1);
    }
    blocks
}

fn deepest_items(node: &Value, items: &mut Vec<Vec<RichBlock>>) {
    if is_list(node) || node_type(node) == "listItem" {
        for child in children(node) {
            deepest_items(child, items);
        }
    } else if let Some(block) = paragraph_of(node) {
        items.push(vec![block]);
    }
}

fn list_of(node: &Value, level: usize) -> Option<RichBlock> {
    let mut items = Vec::new();
    if level < DEEPEST_LEVEL {
        items.extend(children(node).iter().map(|item| item_blocks(item, level)));
        items.retain(|item| !item.is_empty());
    } else {
        deepest_items(node, &mut items);
    }
    let ordered = node_type(node) == "orderedList";
    let start = if ordered {
        list_start(node.pointer("/attrs/start"))
    } else {
        1
    };
    (!items.is_empty()).then_some(RichBlock::List(RichList {
        ordered,
        start,
        items,
    }))
}

fn block_at(node: &Value, level: usize) -> Option<RichBlock> {
    if is_list(node) {
        list_of(node, level)
    } else {
        paragraph_of(node)
    }
}

/// The block a top-level node prints as, or nothing when it is empty.
pub fn block_of(node: &Value) -> Option<RichBlock> {
    block_at(node, 1)
}

/// The blocks of a document. Empty paragraphs and list items are left out.
pub fn blocks_of(doc: Option<&Value>) -> Vec<RichBlock> {
    doc.map_or(&[][..], children)
        .iter()
        .filter_map(block_of)
        .collect()
}

pub(crate) fn runs_have_text(runs: &[Run]) -> bool {
    runs.iter().any(|run| !js_trim(&run.text).is_empty())
}

fn has_text(block: &RichBlock) -> bool {
    match block {
        RichBlock::Paragraph(runs) => runs_have_text(runs),
        RichBlock::List(list) => list.items.iter().flatten().any(has_text),
    }
}

pub fn is_empty(blocks: &[RichBlock]) -> bool {
    !blocks.iter().any(has_text)
}

pub(crate) fn runs_text(runs: &[Run]) -> String {
    let text: String = runs.iter().map(|run| run.text.as_str()).collect();
    js_trim(&text).to_owned()
}
