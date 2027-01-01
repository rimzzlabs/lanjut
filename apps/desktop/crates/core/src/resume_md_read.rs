//! Reads the Markdown of the code mode. It mirrors `resume-md-read.ts` and the
//! rich text half of `resume-md-nodes.ts` in `packages/resume/src/interchange`.

use serde_json::{Map, Value, json};

use crate::links::{MAX_LINKS, safe_href};
use crate::markdown::blocks_markdown;
use crate::md_nodes::{Node, Tag, parse};
use crate::registry::SectionKind;
use crate::resume_md::{
    EMPTY_HEADING, entry_field, entry_shape, header_field, is_dates_label, link_platform, one_line,
    read_label_line, read_section_heading, split_dates, split_name, type_of_title,
};
use crate::rich::{RichBlock, RichList, Run, list_start};
use crate::text::js_trim;

// --- Rich text --------------------------------------------------------------

fn text_of(nodes: &[Node]) -> String {
    nodes
        .iter()
        .map(|node| match node {
            Node::Text(text) => text.clone(),
            Node::Element {
                tag: Tag::Break, ..
            } => "\n".into(),
            Node::Element { children, .. } => text_of(children),
        })
        .collect()
}

fn heading_of(node: &Node) -> String {
    js_trim(&text_of(node.children())).into()
}

fn collect_runs(nodes: &[Node], marks: &Run, runs: &mut Vec<Run>) {
    for node in nodes {
        let (tag, href) = match node {
            Node::Text(text) => {
                // A line break in a paragraph is a space, as in any Markdown.
                push_run(runs, &one_line(text), marks);
                continue;
            }
            Node::Element { tag, href, .. } => (*tag, href),
        };
        let mut marks = marks.clone();
        match tag {
            Tag::Break => {
                push_run(runs, " ", &marks);
                continue;
            }
            Tag::Strong => marks.bold = true,
            Tag::Em => marks.italic = true,
            Tag::Link => marks.href = safe_href(href).or(marks.href),
            _ => {}
        }
        collect_runs(node.children(), &marks, runs);
    }
}

fn push_run(runs: &mut Vec<Run>, text: &str, marks: &Run) {
    if text.is_empty() {
        return;
    }
    if let Some(last) = runs.last_mut()
        && (last.bold, last.italic, &last.href) == (marks.bold, marks.italic, &marks.href)
    {
        last.text.push_str(text);
        return;
    }
    runs.push(Run {
        text: text.into(),
        ..marks.clone()
    });
}

fn runs_of(nodes: &[Node]) -> Vec<Run> {
    let mut runs = Vec::new();
    collect_runs(nodes, &Run::default(), &mut runs);
    runs
}

fn plain_of(runs: &[Run]) -> String {
    let text: String = runs.iter().map(|run| run.text.as_str()).collect();
    js_trim(&text).into()
}

/// The items of a list of skills or languages. They are flat, so a list in a
/// list gives its items to the outer one.
fn list_items(list: &Node) -> Vec<Vec<Run>> {
    let mut items = Vec::new();
    for item in list.children() {
        let mut own = Vec::new();
        for child in item.children().iter().filter(|child| !child.is_list()) {
            own.push(child.clone());
            if matches!(child.tag(), Some(Tag::Paragraph | Tag::Heading(_))) {
                // A space keeps the words of two paragraphs apart.
                own.push(Node::Text(" ".into()));
            }
        }
        let runs = runs_of(&own);
        if !plain_of(&runs).is_empty() {
            items.push(runs);
        }
        let nested = item.children().iter().filter(|child| child.is_list());
        items.extend(nested.flat_map(list_items));
    }
    items
}

fn paragraph_block(nodes: &[Node]) -> Option<RichBlock> {
    let runs = runs_of(nodes);
    (!plain_of(&runs).is_empty()).then_some(RichBlock::Paragraph(runs))
}

/// The blocks of an item. Loose text between its blocks is one paragraph.
fn item_blocks(item: &Node) -> Vec<RichBlock> {
    let is_block = |node: &Node| {
        node.is_list() || matches!(node.tag(), Some(Tag::Paragraph | Tag::Heading(_)))
    };
    let parts = item
        .children()
        .chunk_by(|one, other| !is_block(one) && !is_block(other));
    let blocks = parts.flat_map(|nodes| {
        if is_block(&nodes[0]) {
            rich_blocks(nodes)
        } else {
            paragraph_block(nodes).into_iter().collect()
        }
    });
    blocks.collect()
}

/// Any block that is not a list reads as a paragraph: a deep heading, for one.
fn rich_blocks(nodes: &[Node]) -> Vec<RichBlock> {
    let block = |node: &Node| {
        let (ordered, start) = match node.tag() {
            Some(Tag::Bullets) => (false, 1),
            Some(Tag::Numbers(start)) => (true, list_start(Some(&json!(start)))),
            _ => return paragraph_block(node.children()),
        };
        let items = node.children().iter().map(item_blocks);
        let items: Vec<_> = items.filter(|item| !item.is_empty()).collect();
        (!items.is_empty()).then_some(RichBlock::List(RichList {
            ordered,
            start,
            items,
        }))
    };
    nodes.iter().filter_map(block).collect()
}

/// The rich text of the nodes, in the Markdown of the interchange.
fn rich_text(nodes: &[Node]) -> String {
    blocks_markdown(&rich_blocks(nodes))
}

/// The inline nodes of a paragraph, cut at each line break.
fn lines_of(paragraph: &Node) -> Vec<Vec<Node>> {
    let mut lines = vec![Vec::new()];
    for node in paragraph.children() {
        match node {
            Node::Text(text) => {
                for (index, piece) in text.split('\n').enumerate() {
                    if index > 0 {
                        lines.push(Vec::new());
                    }
                    if let Some(line) = lines.last_mut() {
                        line.push(Node::Text(piece.into()));
                    }
                }
            }
            Node::Element {
                tag: Tag::Break, ..
            } => lines.push(Vec::new()),
            Node::Element { .. } => {
                if let Some(line) = lines.last_mut() {
                    line.push(node.clone());
                }
            }
        }
    }
    lines
}

// --- Fields -----------------------------------------------------------------

type Fields = Map<String, Value>;

/// Sets the field that a label names. Gives false when no field has that label.
type Resolve<'a> = &'a mut dyn FnMut(&str, &str) -> bool;

/// Takes the lines with a label of this section, and gives the others back as
/// one paragraph, so nothing is lost.
fn read_labels(paragraph: &Node, resolve: Resolve) -> Option<Node> {
    let mut rest = Vec::new();
    for mut line in lines_of(paragraph) {
        let text = text_of(&line);
        let is_label = read_label_line(&text).is_some_and(|(label, value)| resolve(&label, &value));
        if !is_label && !js_trim(&text).is_empty() {
            rest.append(&mut line);
            rest.push(Node::Text(" ".into()));
        }
    }
    (!rest.is_empty()).then(|| Node::new(Tag::Paragraph, rest))
}

fn set_entry_field(fields: &mut Fields, kind: SectionKind, label: &str, value: &str) -> bool {
    if entry_shape(kind).has_dates && is_dates_label(label) {
        let (start, end) = split_dates(value);
        fields.insert("startDate".into(), start.into());
        fields.insert("endDate".into(), end.into());
        return true;
    }
    let Some(key) = entry_field(kind, label) else {
        return false;
    };
    fields.insert(key.into(), value.into());
    true
}

/// The nodes before the first heading of a level, then each heading with the
/// nodes under it.
fn split_at(nodes: &[Node], level: u8) -> (&[Node], Vec<(&Node, &[Node])>) {
    let is_heading = |node: &Node| node.tag() == Some(Tag::Heading(level));
    let starts: Vec<_> = (0..nodes.len())
        .filter(|at| is_heading(&nodes[*at]))
        .collect();
    let ends = starts.iter().skip(1).copied().chain([nodes.len()]);
    let groups = starts
        .iter()
        .zip(ends)
        .map(|(start, end)| (&nodes[*start], &nodes[start + 1..end]))
        .collect();
    (
        &nodes[..starts.first().copied().unwrap_or(nodes.len())],
        groups,
    )
}

fn title_field(heading: &Node) -> String {
    let title = heading_of(heading);
    if title == EMPTY_HEADING {
        return String::new();
    }
    title
}

/// The entries of a section, and the count of the blocks with no field there.
type Counted = (Vec<Value>, usize);

fn read_entry(heading: &Node, nodes: &[Node], kind: SectionKind) -> (Value, usize) {
    let shape = entry_shape(kind);
    let mut fields = Fields::new();
    fields.insert(shape.heading.key.into(), title_field(heading).into());
    // The labels are the first paragraph under the heading.
    let mut body = nodes.to_vec();
    if nodes.first().and_then(Node::tag) == Some(Tag::Paragraph) {
        let rest = read_labels(&nodes[0], &mut |label, value| {
            set_entry_field(&mut fields, kind, label, value)
        });
        body.splice(..1, rest);
    }
    let Some(key) = shape.body else {
        return (fields.into(), rich_blocks(&body).len());
    };
    fields.insert(key.into(), rich_text(&body).into());
    (fields.into(), 0)
}

fn read_entries(nodes: &[Node], kind: SectionKind) -> Counted {
    let (before, groups) = split_at(nodes, 3);
    let mut entries = Vec::new();
    let mut ignored = 0;
    // Text before the first entry becomes an entry with no title.
    let stray = rich_text(before);
    match entry_shape(kind).body {
        _ if stray.is_empty() => {}
        Some(key) => entries.push(json!({ key: stray })),
        None => ignored += rich_blocks(before).len(),
    }
    for (heading, nodes) in groups {
        let (entry, count) = read_entry(heading, nodes, kind);
        entries.push(entry);
        ignored += count;
    }
    (entries, ignored)
}

/// `TypeScript: Advanced` as a name and a level. With no ": ", it is a name.
fn compact_entry(text: &str) -> Value {
    match text.split_once(": ") {
        Some((name, level)) => json!({ "name": js_trim(name), "level": js_trim(level) }),
        None => json!({ "name": text }),
    }
}

fn read_grid(nodes: &[Node], kind: SectionKind) -> Counted {
    let mut entries: Vec<Value> = Vec::new();
    let mut ignored = 0;
    // The last entry is a heading, so the next paragraph holds its labels.
    let mut is_open = false;
    for node in nodes {
        let was_open = std::mem::take(&mut is_open);
        match node.tag() {
            Some(Tag::Bullets | Tag::Numbers(_)) => {
                let items = list_items(node);
                entries.extend(items.iter().map(|runs| compact_entry(&plain_of(runs))));
            }
            Some(Tag::Heading(3)) => {
                entries.push(json!({ "name": title_field(node) }));
                is_open = true;
            }
            Some(Tag::Paragraph) if was_open => {
                let Some(fields) = entries.last_mut().and_then(Value::as_object_mut) else {
                    continue;
                };
                let rest = read_labels(node, &mut |label, value| {
                    set_entry_field(fields, kind, label, value)
                });
                ignored += rich_blocks(rest.as_slice()).len();
            }
            Some(Tag::Paragraph) => {
                let lines = lines_of(node);
                let names = lines.iter().map(|line| text_of(line));
                entries.extend(
                    names
                        .filter(|name| !js_trim(name).is_empty())
                        .map(|name| compact_entry(js_trim(&name))),
                );
            }
            _ => ignored += rich_blocks(std::slice::from_ref(node)).len(),
        }
    }
    (entries, ignored)
}

fn read_section(heading: &Node, nodes: &[Node]) -> (Value, usize) {
    let heading = read_section_heading(&heading_of(heading));
    let kind = heading
        .kind
        .or_else(|| type_of_title(&heading.title))
        .unwrap_or(SectionKind::Custom);
    let mut section = Fields::new();
    section.insert("type".into(), kind.id().into());
    let mut has_body = kind == SectionKind::Summary;
    if kind == SectionKind::Custom {
        let has_entries = nodes.iter().any(|node| node.tag() == Some(Tag::Heading(3)));
        let is_list = heading.list.unwrap_or(has_entries);
        section.insert(
            "variant".into(),
            if is_list { "list" } else { "rich" }.into(),
        );
        has_body = !is_list;
    }
    section.insert("title".into(), heading.title.into());
    if has_body {
        section.insert("body".into(), rich_text(nodes).into());
        return (section.into(), 0);
    }
    let (entries, ignored) = if kind.is_grid() {
        read_grid(nodes, kind)
    } else {
        read_entries(nodes, kind)
    };
    section.insert("entries".into(), entries.into());
    (section.into(), ignored)
}

/// The header, and the text above the first section that is not part of it.
fn read_header(nodes: &[Node]) -> (Value, Vec<Node>) {
    let mut name = None;
    let mut labels = None;
    let mut stray = Vec::new();
    let mut links: Vec<(&str, String)> = Vec::new();
    let mut fields = Fields::new();
    for node in nodes {
        if name.is_none() && node.tag() == Some(Tag::Heading(1)) {
            name = Some(heading_of(node));
        } else if labels.is_none() && node.tag() == Some(Tag::Paragraph) {
            labels = Some(read_labels(node, &mut |label, value| {
                if let Some(platform) = link_platform(label) {
                    let link = (platform, value.to_owned());
                    if !value.is_empty() && !links.contains(&link) {
                        links.push(link);
                    }
                    return true;
                }
                let key = header_field(label);
                if let Some(key) = key {
                    fields.insert(key.into(), value.into());
                }
                key.is_some()
            }));
        } else {
            stray.push(node.clone());
        }
    }
    let name = name.unwrap_or_default();
    let (first, last) = split_name(&name);
    for (key, part) in [("firstName", first), ("lastName", last)] {
        // A label line wins over the heading.
        fields.entry(key).or_insert_with(|| part.into());
    }
    if !links.is_empty() {
        let links: Vec<_> = links
            .iter()
            .take(MAX_LINKS)
            .map(|(platform, url)| json!({ "platform": platform, "url": url }))
            .collect();
        fields.insert("links".into(), links.into());
    }
    stray.splice(..0, labels.flatten());
    (fields.into(), stray)
}

/// Text above the first section has one place to go: the summary.
fn add_stray(sections: &mut Vec<Value>, stray: String) {
    if stray.is_empty() {
        return;
    }
    let Some(summary) = sections
        .iter_mut()
        .find(|section| section["type"] == "summary")
    else {
        sections.insert(0, json!({ "type": "summary", "title": "", "body": stray }));
        return;
    };
    let body = match summary["body"].as_str() {
        None | Some("") => stray,
        Some(body) => format!("{stray}\n\n{body}"),
    };
    summary["body"] = body.into();
}

/// Markdown holds no presentation, so each section keeps the flags of the
/// section it replaces: a core section by type, a custom one by its place.
fn keep_flags(sections: &mut [Value], previous: &[Value]) {
    let mut customs = previous
        .iter()
        .filter(|section| section["type"] == "custom");
    for section in sections {
        let old = if section["type"] == "custom" {
            customs.next()
        } else {
            previous.iter().find(|old| old["type"] == section["type"])
        };
        for key in ["hidden", "columns", "showProficiency"] {
            if let Some(value) = old.and_then(|old| old.get(key)) {
                section[key] = value.clone();
            }
        }
    }
}

pub struct MarkdownRead {
    /// An interchange document that still needs its check.
    pub document: Value,
    /// The blocks of text with no field in their section. They are left out.
    pub ignored: usize,
}

/// Reads a résumé from Markdown. The text holds the header and the sections,
/// and `base` gives the rest of the document: the title and every setting.
pub fn read(text: &str, base: &Value) -> Result<MarkdownRead, String> {
    let nodes = parse(text)?;
    let (before, groups) = split_at(&nodes, 2);
    let (header, stray) = read_header(before);
    let mut ignored = 0;
    let mut sections = Vec::new();
    for (heading, nodes) in groups {
        let (section, count) = read_section(heading, nodes);
        sections.push(section);
        ignored += count;
    }
    add_stray(&mut sections, rich_text(&stray));
    let previous = base["sections"].as_array().map_or(&[][..], Vec::as_slice);
    keep_flags(&mut sections, previous);
    let mut document = base.clone();
    document["header"] = header;
    document["sections"] = sections.into();
    Ok(MarkdownRead { document, ignored })
}
