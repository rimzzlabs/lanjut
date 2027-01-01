//! The keys of a list against the web's own editor, on random lists
//! (`scripts/generate-list-key-fixtures.ts`).

use std::ops::Range;
use std::sync::Arc;

use serde_json::{Value, json};

use crate::rich_edit::{Kind, Line, RichText, Style};

const CASES: &str = include_str!("../tests/fixtures/parity/list-keys.txt");

fn read(lines: &Value) -> RichText {
    let mut rich = RichText::default();
    rich.rows.clear();
    for (at, line) in lines.as_array().unwrap().iter().enumerate() {
        let (sign, text) = line.as_str().unwrap().split_once(' ').unwrap();
        let (place, start) = sign[1..].split_once('!').unwrap_or((&sign[1..], ""));
        let kind = match &sign[..1] {
            "-" => Kind::Bullet,
            "#" => Kind::Number,
            _ => Kind::Paragraph,
        };
        let opens = match start {
            "" => None,
            "1" => Some(Value::Null),
            start => Some(json!({ "start": start.parse::<u64>().unwrap() })),
        };
        if at > 0 {
            rich.text.push('\n');
        }
        rich.text.push_str(text);
        rich.rows.push(Line {
            kind,
            level: place.parse().unwrap(),
            opens: opens.map(Arc::new),
        });
    }
    rich.styles = vec![Style::default(); rich.text.len()];
    rich
}

/// What the text is after it was saved and read again.
fn shape(rich: &RichText) -> Vec<String> {
    let saved = RichText::from_doc(Some(&rich.to_doc(None)));
    let line = |(range, line): (Range<usize>, &Line)| {
        let mark = match line.kind {
            Kind::Paragraph => '.',
            Kind::Bullet => '-',
            Kind::Number => '#',
        };
        let opens = line.opens.as_ref().map(|_| format!("!{}", line.start()));
        let opens = opens.unwrap_or_default();
        format!("{mark}{}{opens} {}", line.level, &saved.text()[range])
    };
    saved.lines().map(line).collect()
}

fn offset(rich: &RichText, place: &Value) -> usize {
    let number = |at: usize| usize::try_from(place[at].as_u64().unwrap()).unwrap();
    rich.lines().nth(number(0)).unwrap().0.start + number(1)
}

fn press(rich: &mut RichText, key: &str, range: Range<usize>) -> Range<usize> {
    let plain = Style::default();
    let at = range.start;
    let caret = |at: usize| at..at;
    match key {
        "tab" => {
            rich.sink(&range);
            range
        }
        "up" => {
            rich.lift(&range);
            range
        }
        "bullet" | "number" => {
            let bullet = key == "bullet";
            rich.toggle_kind(&range, if bullet { Kind::Bullet } else { Kind::Number });
            range
        }
        "enter" => caret(rich.enter(range, &plain)),
        "type" => {
            rich.replace(range, "x", &plain);
            caret(at + 1)
        }
        _ if !range.is_empty() => caret(rich.delete(range)),
        "back" => caret(rich.back(at).unwrap_or(at)),
        _ => caret(rich.delete_forward(at).unwrap_or(at)),
    }
}

/// The words after a key and how they differ from the web, if they do.
fn difference(case: &Value) -> Option<(String, String)> {
    let mut rich = read(&case["lines"]);
    let range = offset(&rich, &case["range"][0])..offset(&rich, &case["range"][1]);
    let now = press(&mut rich, case["key"].as_str().unwrap(), range);
    let result = &case["result"];
    let lines = if result.is_null() {
        &case["lines"]
    } else {
        &result["lines"]
    };
    let here = json!(shape(&rich));
    // Where the text stays, the web can select a block. Here the caret stays.
    let same = here == *lines
        && (*lines == case["lines"]
            || (offset(&rich, &result["from"]), offset(&rich, &result["to"]))
                == (now.start, now.end));
    (!same).then(|| (words(&here), format!("{case}\n  here {here} {now:?}")))
}

/// The words of a shape, without the signs and the lines.
fn words(lines: &Value) -> String {
    let lines = lines.as_array().unwrap().iter();
    let words = lines.filter_map(|line| line.as_str()?.split_once(' '));
    words.map(|line| line.1).collect()
}

#[test]
fn keys_do_what_they_do_on_the_web() {
    let (mut wide, mut others) = (0, Vec::new());
    for case in CASES.lines() {
        let case: Value = serde_json::from_str(case).unwrap();
        let is_wide = case["range"][0] != case["range"][1];
        wide += usize::from(is_wide);
        let size = |lines: &Value| lines.as_array().map_or(0, Vec::len);
        // One Enter of the web can leave an empty item too many.
        if !is_wide && size(&case["result"]["lines"]) > size(&case["lines"]) + 1 {
            continue;
        }
        if let Some(difference) = difference(&case) {
            let result = &case["result"];
            let after = if result.is_null() { &case } else { result };
            let typed = case["key"] == "type" && result.is_null();
            assert!(
                is_wide && !typed && difference.0 == words(&after["lines"]),
                "{}",
                difference.1
            );
            let difference = difference.1;
            others.push(difference);
        }
    }
    // A selection that ends in another list than it starts in can leave other
    // signs and levels than on the web, but always the same words.
    assert!(
        others.len() * 100 < wide * 8,
        "{} of {wide} selections differ: {}",
        others.len(),
        others.join("\n")
    );
}
