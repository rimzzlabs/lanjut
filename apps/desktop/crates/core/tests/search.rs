//! The search of the library, the résumé tabs, and the tracker, against the
//! web code's own output.

mod common;

use common::{lines, text};
use lanjut_core::search::{ranked, searchable};
use serde_json::json;

#[test]
fn leaves_out_the_signs_that_the_web_leaves_out() {
    let case = &lines("search")[0];
    let ranges: Vec<(u32, u32)> = serde_json::from_value(case["dropped"].clone()).unwrap();
    let mut newer = Vec::new();
    for sign in '\0'..=char::MAX {
        let code = u32::from(sign);
        let dropped = ranges
            .iter()
            .any(|(from, to)| (*from..=*to).contains(&code));
        let plain = searchable(sign.encode_utf8(&mut [0; 4]));
        assert!(dropped || !plain.is_empty(), "{code:x}");
        if dropped && !plain.is_empty() {
            newer.push(format!("{code:x}"));
        }
    }
    // Bun knows Unicode 18, and `regex` knows 16: rare Hebrew accents and
    // phonetic letters became diacritics between the two.
    assert_eq!(newer.len(), 69, "{newer:?}");
}

#[test]
fn finds_the_titles_that_the_web_finds_in_the_same_order() {
    for case in lines("search").into_iter().skip(1) {
        let query = text(&case, "query");
        assert_eq!(searchable(query), text(&case, "plain"), "{query:?}");
        let titles: Vec<String> = serde_json::from_value(case["titles"].clone()).unwrap();
        let all: Vec<_> = titles.iter().enumerate().collect();
        let found = ranked(all, query, |(_, title)| title);
        let found: Vec<_> = found.iter().map(|(at, _)| at).collect();
        assert_eq!(json!(found), case["found"], "{query:?} {titles:?}");
    }
}
