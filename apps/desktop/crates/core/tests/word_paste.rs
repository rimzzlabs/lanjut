//! Random lists in the form that Word copies, against what the web's own editor
//! makes of them (`scripts/generate-list-key-fixtures.ts`).

mod common;

use common::{lines, text};
use lanjut_core::rich_edit::RichText;

#[test]
fn the_lists_of_word_are_those_of_the_web() {
    let cases = lines("word-paste");
    let differs: Vec<_> = cases
        .iter()
        .filter_map(|case| {
            let html = text(case, "html");
            let here = RichText::from_html(html);
            let web = RichText::from_doc(Some(&case["doc"]));
            (here.as_ref() != Some(&web)).then(|| {
                let here = here.map(|rich| rich.to_doc(None).to_string());
                format!(
                    "{html}\n  here {}\n  web {}",
                    here.unwrap_or_default(),
                    case["doc"]
                )
            })
        })
        .collect();
    let (few, all) = (&differs[..differs.len().min(3)], cases.len());
    assert!(
        differs.is_empty(),
        "{} of {all} differ: {}",
        differs.len(),
        few.join("\n")
    );
}

/// Word has nine levels. Both read a deeper one as the ninth.
#[test]
fn the_cases_hold_levels_that_word_does_not_have() {
    for level in ["level9\n", "level10\n", "level12\n"] {
        let cases = lines("word-paste");
        let count = cases
            .iter()
            .filter(|case| text(case, "html").contains(level));
        assert!(count.count() > 5, "too few cases have {level}");
    }
}
