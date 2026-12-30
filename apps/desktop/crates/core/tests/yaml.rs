//! The YAML interchange, against the text and the reads of the web app.

mod common;

use common::{lines, matches_hash, resumes, text};
use lanjut_core::interchange::{ReadError, to_interchange};
use lanjut_core::yaml::{from_text, from_yaml, read_value, to_yaml, write};
use serde_json::json;

#[test]
fn every_resume_is_written_as_the_web_app_writes_it() {
    let mut wrong = Vec::new();
    for (case, (name, resume)) in lines("yaml-resumes").iter().zip(resumes()) {
        assert_eq!(text(case, "name"), name);
        let yaml = to_yaml(&resume);
        if !matches_hash("yaml", &format!("{name}.yaml"), &yaml, text(case, "hash")) {
            wrong.push(name);
            continue;
        }
        let back = from_yaml(&yaml, "Untitled").unwrap();
        assert_eq!(to_interchange(&back), to_interchange(&resume), "{name}");
    }
    assert!(wrong.is_empty(), "{wrong:?}");
}

#[test]
fn every_string_is_written_as_the_web_app_writes_it() {
    for case in lines("yaml-strings") {
        let value = json!({ "a": case["text"], "b": [{ "c": case["text"] }] });
        assert_eq!(write(&value), text(&case, "yaml"), "{}", case["text"]);
    }
}

/// Whether the read gives what the web app reads, and the two sides.
fn differs(case: &serde_json::Value) -> Option<String> {
    let found = read_value(text(case, "text"));
    let expected = case["json"].as_str();
    let same = match (&found, expected) {
        (Err(_), None) => true,
        (Ok(found), Some(json)) => {
            // Through the web app's own text, so a number of either kind compares.
            let expected: serde_json::Value = serde_json::from_str(json).unwrap();
            write(found) == write(&expected)
        }
        _ => false,
    };
    (!same).then(|| format!("{:?}\n   web {expected:?}\n  here {found:?}", case["text"]))
}

#[test]
fn a_text_reads_as_in_the_web_app() {
    let wrong: Vec<_> = lines("yaml-reads").iter().filter_map(differs).collect();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn every_written_string_reads_back() {
    for case in lines("yaml-strings") {
        let value = json!({ "a": case["text"], "b": [{ "c": case["text"] }] });
        let back = read_value(text(&case, "yaml"));
        assert_eq!(back.as_ref(), Ok(&value), "{}", case["yaml"]);
    }
}

#[test]
fn a_hostile_text_gives_an_error_and_never_a_hang() {
    let started = std::time::Instant::now();
    let many = 200_000;
    let mut aliases = String::from("a0: &a0 [x, x, x, x, x, x, x, x, x, x]\n");
    for level in 1..12 {
        let before = format!("*a{}, ", level - 1).repeat(10);
        aliases += &format!("a{level}: &a{level} [{before}]\n");
    }
    let staircase: String = (0..1000)
        .map(|at| format!("{}a:\n", " ".repeat(at)))
        .collect();
    for text in [
        "[".repeat(many),
        "{a: ".repeat(many),
        "- ".repeat(many),
        "? ".repeat(many),
        "&a ".repeat(many),
        "!".repeat(many),
        "a: &a [*a]\n".into(),
        "'".repeat(many + 1),
        "a: |\n".repeat(2) + "\u{0}",
        staircase,
        aliases,
    ] {
        let start: String = text.chars().take(20).collect();
        assert!(
            matches!(from_yaml(&text, ""), Err(ReadError::Syntax(_))),
            "{start}"
        );
    }
    let long = format!("format: {}\n", "x: ".repeat(many));
    assert!(from_yaml(&long, "").is_err());
    let keys: String = (0..20_000).map(|at| format!("k{at}: 1\n")).collect();
    assert!(matches!(from_yaml(&keys, ""), Err(ReadError::Schema(_))));
    assert!(started.elapsed().as_secs() < 20, "{:?}", started.elapsed());
}

#[test]
fn a_text_that_is_no_resume_is_refused_with_its_place() {
    let refused = |text: &str| from_text(text, "").unwrap_err();
    assert!(matches!(refused(""), ReadError::Schema(_)));
    assert!(matches!(refused(" {\"a\": "), ReadError::Syntax(_)));
    let ReadError::Syntax(line) = refused("format: lanjut-resume\na: 'x\n") else {
        panic!("a syntax error");
    };
    assert!(line.contains("line 2"), "{line}");
    let head = "format: lanjut-resume\nversion: 1\n";
    let ReadError::Schema(issues) = refused(&format!("{head}lineHeight: .inf\ntitel: x\n")) else {
        panic!("a schema error");
    };
    let paths: Vec<_> = issues.iter().map(|issue| issue.path.as_str()).collect();
    assert_eq!(paths, ["lineHeight", "document"]);
    let resume = from_text(&format!("{head}header:\n  phone: +15550101234\n"), "Mine").unwrap();
    assert_eq!(resume.title, "Mine");
    // A bare number loses its plus, as in the web app.
    assert_eq!(resume.header.fields.plain("phone"), "15550101234");
}
