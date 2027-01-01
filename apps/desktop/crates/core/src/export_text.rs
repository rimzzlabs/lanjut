//! The plain text export, the same text that the web app writes.

use crate::model::Resume;
use crate::rich_rows::text_lines;
use crate::text::{join_present, js_trim};
use crate::view::{Block, BlockKind, Item, page_of};

fn dates(item: &Item) -> String {
    if item.start.is_empty() && item.end.is_empty() {
        return String::new();
    }
    format!("{} - {}", item.start, item.end)
}

fn item_line(item: &Item) -> String {
    let place = join_present(&[&item.place, &item.location], ", ");
    join_present(&[&item.title, &place, &dates(item)], " - ")
}

fn block_lines(block: &Block) -> Vec<String> {
    match &block.kind {
        BlockKind::Header(header) => [&header.name, &header.headline]
            .into_iter()
            .filter(|line| !line.is_empty())
            .chain(header.contacts.iter().map(|contact| &contact.address))
            .cloned()
            .collect(),
        BlockKind::Heading(title) => vec![String::new(), title.to_uppercase()],
        BlockKind::Rich(body) => text_lines(body),
        BlockKind::Experience(item) | BlockKind::Education(item) => {
            let mut lines = vec![item_line(item)];
            if !item.context.is_empty() {
                lines.push(item.context.clone());
            }
            lines.extend(text_lines(&item.body));
            lines.push(String::new());
            lines
        }
        BlockKind::Certificate(item) => vec![item_line(item)],
        BlockKind::Grid { items, .. } => items
            .iter()
            .map(|(name, level)| join_present(&[name, level], " - "))
            .collect(),
    }
}

pub fn to_text(resume: &Resume) -> String {
    let lines: Vec<_> = page_of(resume)
        .blocks
        .iter()
        .flat_map(block_lines)
        .collect();
    let mut text = lines.join("\n");
    while text.contains("\n\n\n") {
        text = text.replace("\n\n\n", "\n\n");
    }
    format!("{}\n", js_trim(&text))
}
