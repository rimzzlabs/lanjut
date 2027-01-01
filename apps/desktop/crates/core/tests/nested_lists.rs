//! The lists with sub-points, against the examples and the rules of the web app.

mod common;

use lanjut_core::code_edit::{CodeFormat, apply_code, code_text};
use lanjut_core::layout::pages;
use lanjut_core::markdown::{from_markdown, to_markdown};
use lanjut_core::model::Resume;
use lanjut_core::registry::SectionKind;
use lanjut_core::rich::{DEEPEST_LEVEL, RichBlock, blocks_of, is_empty};
use lanjut_core::rich_rows::{plain_lines, printed_lists, text_lines};
use lanjut_core::scene::Mark;
use lanjut_core::templates::Template;
use serde_json::{Value, json};

fn p(text: &str) -> Value {
    json!({ "type": "paragraph", "content": [{ "type": "text", "text": text }] })
}

fn li(content: Vec<Value>) -> Value {
    json!({ "type": "listItem", "content": content })
}

fn ul(items: Vec<Value>) -> Value {
    json!({ "type": "bulletList", "content": items })
}

fn ol(start: Value, items: Vec<Value>) -> Value {
    if start == 1 {
        return json!({ "type": "orderedList", "content": items });
    }
    json!({ "type": "orderedList", "attrs": { "start": start }, "content": items })
}

fn doc(content: Vec<Value>) -> Value {
    json!({ "type": "doc", "content": content })
}

fn empty() -> Value {
    json!({ "type": "paragraph" })
}

fn txt(content: Vec<Value>) -> Vec<String> {
    text_lines(&blocks_of(Some(&doc(content))))
}

fn read(text: &str) -> Vec<String> {
    text_lines(&blocks_of(Some(&from_markdown(text))))
}

fn with_summary(value: Value) -> Resume {
    let mut resume = common::resume("en");
    let summary = resume
        .sections
        .iter_mut()
        .find(|one| one.kind() == Some(SectionKind::Summary));
    summary.unwrap().entries[0].fields.set_rich("body", value);
    resume
}

fn summary_of(resume: &Resume) -> Value {
    let summary = resume
        .sections
        .iter()
        .find(|one| one.kind() == Some(SectionKind::Summary));
    summary.unwrap().entries[0]
        .fields
        .rich("body")
        .unwrap()
        .clone()
}

fn read_in_code(body: &str) -> Vec<String> {
    let resume = with_summary(doc(vec![p("OLD")]));
    let text = code_text(&resume, CodeFormat::Markdown).replace("OLD", body);
    let edit = apply_code(&resume, &text, CodeFormat::Markdown).unwrap();
    text_lines(&blocks_of(Some(&summary_of(&edit.resume.unwrap()))))
}

#[test]
fn the_shared_examples_give_the_text_of_the_web_app() {
    let path = "../../../../packages/resume/tests/fixtures/nested-examples.json";
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(path);
    let examples: Vec<Value> = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    assert_eq!(examples.len(), 3);
    for example in &examples {
        let (name, document) = (&example["name"], &example["document"]);
        let lines = text_lines(&blocks_of(Some(document))).join("\n");
        assert_eq!(example["txt"], lines, "{name}");
        let markdown = to_markdown(Some(document));
        assert_eq!(example["markdown"], markdown, "{name}");
        assert_eq!(from_markdown(&markdown), *document, "{name}");
    }
}

#[test]
fn the_lines_of_the_plain_text_are_those_of_the_web_app() {
    let deep = ul(vec![li(vec![p("C"), ul(vec![li(vec![p("D")])])])]);
    let list = ul(vec![li(vec![
        p("A"),
        ul(vec![li(vec![p("B"), deep]), li(vec![p("E")])]),
    ])]);
    let found = txt(vec![list]);
    assert_eq!(found, ["- A", "  - B", "    - C", "      - D", "  - E"]);

    let sub = ul(vec![li(vec![p("C"), p("end")])]);
    let list = ol(
        json!(9),
        vec![
            li(vec![p("A"), p("more")]),
            li(vec![p("B"), p("more"), sub]),
        ],
    );
    let found = txt(vec![list]);
    let expected = ["9. A", "   more", "10. B", "    more", "  - C", "    end"];
    assert_eq!(found, expected);

    let sub = ul(vec![li(vec![p("x"), ul(vec![li(vec![p("y")])])])]);
    let list = ol(
        json!(1),
        vec![li(vec![p("A")]), li(vec![empty(), sub]), li(vec![p("B")])],
    );
    assert_eq!(txt(vec![list]), ["1. A", "- x", "  - y", "2. B"]);
}

#[test]
fn a_broken_first_number_counts_from_one() {
    let first = |start: Value| txt(vec![ol(start, vec![li(vec![p("A")])])]);
    for start in [json!(-2), json!(1.5), json!("x"), Value::Null, json!(1e12)] {
        assert_eq!(first(start), ["1. A"]);
    }
    assert_eq!(first(json!(0)), ["0. A"]);
    assert_eq!(first(json!("7")), ["7. A"]);
}

#[test]
fn a_lone_sub_list_stands_between_the_items() {
    let lists = |list: Value| -> Vec<(bool, usize, usize)> {
        let blocks = blocks_of(Some(&doc(vec![list])));
        let Some(RichBlock::List(list)) = blocks.first() else {
            panic!("no list");
        };
        let lists = printed_lists(list);
        let shape = lists
            .iter()
            .map(|one| (one.ordered, one.start, one.items.len()));
        shape.collect()
    };
    let items = || {
        let sub = ul(vec![li(vec![p("x")])]);
        vec![li(vec![p("A")]), li(vec![empty(), sub]), li(vec![p("B")])]
    };
    assert_eq!(lists(ul(items())), [(false, 1, 3)]);
    let expected = [(true, 1, 1), (false, 1, 1), (true, 2, 1)];
    assert_eq!(lists(ol(json!(1), items())), expected);
}

#[test]
fn the_lists_of_other_programs_read_in_a_field_and_in_the_code() {
    for read in [read, read_in_code] {
        for text in [
            "- a\n  - b\n    - c\n- d",
            "- a\n    - b\n        - c\n- d",
            "- a\n\t- b\n\t\t- c\n- d",
        ] {
            assert_eq!(read(text), ["- a", "  - b", "    - c", "- d"], "{text:?}");
        }
        let found = read("9. a\n   - b\n10. c\n    - d");
        assert_eq!(found, ["9. a", "  - b", "10. c", "  - d"]);
        let found = read("- a\n- b\n\n1. c\n2. d");
        assert_eq!(found, ["- a", "- b", "1. c", "2. d"]);
    }
}

#[test]
fn the_text_of_an_old_item_is_no_list() {
    let value = doc(vec![ul(vec![li(vec![p("- a")]), li(vec![p("1. b")])])]);
    assert_eq!(from_markdown("- - a\n- 1. b"), value);
    let value = doc(vec![p("-"), ul(vec![li(vec![p("a")])])]);
    assert_eq!(from_markdown("-\n\n- a"), value);
}

/// A repeatable random number.
struct Random(u64);

impl Random {
    fn pick(&mut self, count: usize) -> usize {
        self.0 = (self.0 * 1_103_515_245 + 12_345) % 2_147_483_648;
        (self.0 as f64 / 2_147_483_648.0 * count as f64) as usize
    }

    fn text(&mut self) -> Value {
        let texts = [
            "word",
            "- dash",
            "2. two",
            "-",
            "# x",
            "a *b* [c]",
            "+ d",
            "3) c",
            "é 山",
        ];
        p(texts[self.pick(texts.len())])
    }

    fn item(&mut self, level: usize) -> Value {
        let mut rest = Vec::new();
        for _ in 0..self.pick(3) {
            let is_list = level < 5 && self.pick(3) > 0;
            rest.push(if is_list {
                self.list(level + 1)
            } else {
                self.text()
            });
        }
        let starts_with_list = rest.first().is_some_and(|one| one["type"] != "paragraph");
        let is_bare = self.pick(5) == 0 && starts_with_list;
        rest.insert(0, if is_bare { empty() } else { self.text() });
        li(rest)
    }

    fn list(&mut self, level: usize) -> Value {
        let items = (0..=self.pick(3)).map(|_| self.item(level)).collect();
        if self.pick(2) == 0 {
            return ul(items);
        }
        ol(json!([0, 1, 1, 9][self.pick(4)]), items)
    }

    fn doc(&mut self) -> Value {
        let mut blocks = Vec::new();
        for _ in 0..=self.pick(4) {
            blocks.push(if self.pick(3) == 0 {
                self.text()
            } else {
                self.list(1)
            });
        }
        doc(blocks)
    }
}

#[test]
fn any_list_reads_back_from_the_text_of_a_field() {
    for seed in 1..=3000 {
        let value = Random(seed).doc();
        let text = to_markdown(Some(&value));
        assert_eq!(from_markdown(&text), value, "{seed}\n{text}");
    }
}

#[test]
fn any_list_reads_back_from_the_code() {
    for seed in 1..=300 {
        let value = Random(seed).doc();
        let resume = with_summary(value.clone());
        let text = code_text(&resume, CodeFormat::Markdown);
        // Another company, so that there is an edit to read.
        let edited = text.replace("Acme", "Apex");
        assert_ne!(edited, text);
        let edit = apply_code(&resume, &edited, CodeFormat::Markdown).unwrap();
        assert_eq!(
            summary_of(&edit.resume.unwrap()),
            value,
            "{seed}\n{}",
            &text[..900]
        );
    }
}

#[test]
fn a_very_deep_list_keeps_every_word() {
    let mut value = ul(vec![li(vec![p("L1")])]);
    for level in 2..=300 {
        value = ul(vec![li(vec![p(&format!("L{level}")), value])]);
    }
    let lines = txt(vec![value.clone()]);
    assert_eq!(lines.len(), 300);
    let last = format!("{}- L1", "  ".repeat(DEEPEST_LEVEL - 1));
    assert_eq!(lines.last(), Some(&last));

    let text: Vec<_> = (0..3000)
        .map(|at| format!("{}- L{at}", " ".repeat(at * 2)))
        .collect();
    let read = from_markdown(&text.join("\n"));
    assert_eq!(text_lines(&blocks_of(Some(&read))).len(), 3000);
    // What the app makes from a text must read back from a saved file.
    let mut resume = Resume::blank("Deep");
    resume.sections = with_summary(read).sections;
    let saved = serde_json::to_string(&resume).unwrap();
    let again: Resume = serde_json::from_str(&saved).unwrap();
    assert_eq!(summary_of(&again), summary_of(&resume));
}

#[test]
fn broken_nodes_give_what_they_can() {
    let broken = vec![
        json!({ "type": "bulletList" }),
        json!({ "type": "bulletList", "content": [ul(vec![li(vec![p("A")])]), { "type": "listItem" }] }),
        json!({ "type": "orderedList", "content": [{ "type": "text", "text": "B" }] }),
    ];
    assert!(txt(broken).join(" ").contains('A'));
}

#[test]
fn readiness_and_the_empty_check_see_the_sub_points() {
    let sub = ul(vec![li(vec![p("Ten people")])]);
    let list = ul(vec![li(vec![p("Led the team"), p("over two years"), sub])]);
    let blocks = blocks_of(Some(&doc(vec![list])));
    let expected = ["Led the team", "over two years", "Ten people"];
    assert_eq!(plain_lines(&blocks), expected);

    let lone = |text: Value| doc(vec![ul(vec![li(vec![empty(), ul(vec![li(vec![text])])])])]);
    assert!(!is_empty(&blocks_of(Some(&lone(p("x"))))));
    assert!(is_empty(&blocks_of(Some(&lone(empty())))));
}

#[test]
fn a_page_break_keeps_an_item_with_its_first_sub_point() {
    let items: String = (0..90)
        .map(|at| format!("- Item {at}\n  - Sub\n  - Last\n"))
        .collect();
    for template in Template::ALL {
        for lines in 0..4 {
            let filler = "- Filler\n".repeat(lines);
            let resume = with_summary(from_markdown(&format!("{filler}{items}")));
            let pages = pages(&resume, template);
            assert!(pages.len() > 3);
            // The summary fills the first pages. The second text is after a dot.
            for page in &pages[1..3] {
                let mut texts = page.marks.iter().filter_map(|mark| match mark {
                    Mark::Text { text, .. } => Some(text.as_str()),
                    _ => None,
                });
                let words = texts.nth(1).unwrap();
                assert_ne!(words, "Sub", "{} with {lines}", template.id());
            }
        }
    }
}
