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

#[derive(Clone, Debug, PartialEq)]
pub enum RichBlock {
    Paragraph(Vec<Run>),
    List { ordered: bool, items: Vec<Vec<Run>> },
}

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

/// The block a top-level node prints as, or nothing when it is empty.
pub fn block_of(node: &Value) -> Option<RichBlock> {
    let kind = node_type(node);
    if kind == "bulletList" || kind == "orderedList" {
        let items: Vec<_> = children(node)
            .iter()
            .map(runs_of)
            .filter(|runs| !runs.is_empty())
            .collect();
        return (!items.is_empty()).then_some(RichBlock::List {
            ordered: kind == "orderedList",
            items,
        });
    }
    let runs = runs_of(node);
    (!runs.is_empty()).then_some(RichBlock::Paragraph(runs))
}

/// The blocks of a document. Empty paragraphs and list items are left out.
pub fn blocks_of(doc: Option<&Value>) -> Vec<RichBlock> {
    doc.map_or(&[][..], children)
        .iter()
        .filter_map(block_of)
        .collect()
}

fn runs_have_text(runs: &[Run]) -> bool {
    runs.iter().any(|run| !js_trim(&run.text).is_empty())
}

pub fn is_empty(blocks: &[RichBlock]) -> bool {
    !blocks.iter().any(|block| match block {
        RichBlock::Paragraph(runs) => runs_have_text(runs),
        RichBlock::List { items, .. } => items.iter().any(|runs| runs_have_text(runs)),
    })
}

fn runs_text(runs: &[Run]) -> String {
    let text: String = runs.iter().map(|run| run.text.as_str()).collect();
    js_trim(&text).to_owned()
}

/// The words of each paragraph and list item, with no marker.
pub fn plain_lines(blocks: &[RichBlock]) -> Vec<String> {
    let lines = blocks.iter().flat_map(|block| match block {
        RichBlock::Paragraph(runs) => vec![runs_text(runs)],
        RichBlock::List { items, .. } => items.iter().map(|runs| runs_text(runs)).collect(),
    });
    lines.collect()
}

/// One line per paragraph and per list item, for the plain text export.
pub fn text_lines(blocks: &[RichBlock]) -> Vec<String> {
    blocks
        .iter()
        .flat_map(|block| match block {
            RichBlock::Paragraph(runs) => vec![runs_text(runs)],
            RichBlock::List { items, .. } => items
                .iter()
                .map(|runs| runs_text(runs))
                .filter(|text| !text.is_empty())
                .map(|text| format!("- {text}"))
                .collect(),
        })
        .filter(|line| !line.is_empty())
        .collect()
}
