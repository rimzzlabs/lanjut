//! The search of the library. It forgives typing errors, and the closest
//! title comes first.

use std::sync::LazyLock;

use regex::Regex;
use unicode_normalization::UnicodeNormalization as _;

use crate::text::{js_len, js_trim};

/// The share of the search that can be wrong before a title is left out.
const TOLERANCE: f64 = 0.4;

static ACCENTS: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\p{Diacritic}").expect("a fixed pattern"));

/// A text as a search compares it: no case and no accents, so "resume" finds
/// "Résumé". Use it on the query and on the text.
pub fn searchable(text: &str) -> String {
    let apart: String = text.nfd().collect();
    ACCENTS.replace_all(&apart, "").to_lowercase()
}

/// The fewest changed letters that make `query` a part of `text`, counted in
/// UTF-16 units, as the web app does.
pub fn distance(query: &str, text: &str) -> usize {
    let text: Vec<u16> = text.encode_utf16().collect();
    // A match can start anywhere, so the first row holds zeros.
    let mut before = vec![0; text.len() + 1];
    for (row, letter) in query.encode_utf16().enumerate() {
        let mut now = vec![row + 1];
        for (at, other) in text.iter().enumerate() {
            let changed = before[at] + usize::from(letter != *other);
            now.push(changed.min(before[at + 1] + 1).min(now[at] + 1));
        }
        before = now;
    }
    before.into_iter().min().unwrap_or(0)
}

/// The items whose title fits the search, the closest first. Items that are
/// as close keep their order.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss,
    reason = "a search has few letters"
)]
pub fn ranked<T>(items: Vec<T>, query: &str, title: impl Fn(&T) -> &str) -> Vec<T> {
    let query = searchable(js_trim(query));
    if query.is_empty() {
        return items;
    }
    let most = (js_len(&query) as f64 * TOLERANCE).floor() as usize;
    let mut found: Vec<_> = items
        .into_iter()
        .map(|item| (distance(&query, &searchable(title(&item))), item))
        .filter(|(distance, _)| *distance <= most)
        .collect();
    found.sort_by_key(|(distance, _)| *distance);
    found.into_iter().map(|(_, item)| item).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_search_forgives_typing_errors_and_ranks_the_closest_first() {
        let find = |query| {
            let titles = vec!["Data Enginer", "Designer", "Software Engineer", "Nurse"];
            ranked(titles, query, |title| title)
        };
        assert_eq!(find(" engineer "), ["Software Engineer", "Data Enginer"]);
        assert_eq!(find("nusre"), ["Nurse"]);
        assert!(find("plumber").is_empty());
        assert_eq!(find("").len(), 4);
        let titles = vec!["Untitled Résumé"];
        assert_eq!(ranked(titles, "resume", |title| title).len(), 1);
    }

    #[test]
    fn a_part_of_a_title_has_no_distance() {
        assert_eq!(distance("abc", "xxabcxx"), 0);
        assert_eq!(distance("abc", ""), 3);
        assert_eq!(distance("", "abc"), 0);
    }
}
