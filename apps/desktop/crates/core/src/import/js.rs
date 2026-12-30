//! Regular expressions and splits that work as the web app's JavaScript ones.

use regex::Regex;

use crate::text::is_js_space;

/// JavaScript's `\s`, as a class that also nests in another class.
const SPACE: &str =
    r"[\t-\r \x{a0}\x{1680}\x{2000}-\x{200a}\x{2028}\x{2029}\x{202f}\x{205f}\x{3000}\x{feff}]";

/// The pattern with JavaScript's `\s`, and with `\d`, `\w`, and `\b` for ASCII.
pub(super) fn js_pattern(pattern: &str) -> String {
    pattern
        .replace(r"\s", SPACE)
        .replace(r"\d", "[0-9]")
        .replace(r"\w", "[0-9A-Za-z_]")
        .replace(r"\b", r"(?-u:\b)")
}

/// A fixed pattern of the importer. The tests build each one.
pub(super) fn re(pattern: &str) -> Regex {
    Regex::new(&js_pattern(pattern)).expect("a fixed pattern")
}

/// How many pieces a split at white space gives, as `split(/\s+/)` counts: an
/// empty text is one.
pub(super) fn word_count(text: &str) -> usize {
    let mut count = 1;
    let mut in_space = false;
    for c in text.chars() {
        let space = is_js_space(c);
        if space && !in_space {
            count += 1;
        }
        in_space = space;
    }
    count
}

/// The words of a text, without the empty pieces.
pub(super) fn words(text: &str) -> impl Iterator<Item = &str> {
    text.split(is_js_space).filter(|word| !word.is_empty())
}

/// The text with each run of white space as one space.
pub(super) fn collapse(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut in_space = false;
    for c in text.chars() {
        let space = is_js_space(c);
        if !space {
            out.push(c);
        } else if !in_space {
            out.push(' ');
        }
        in_space = space;
    }
    out
}

/// Keeps the first of the values that share a key.
pub(super) fn unique_by<K: PartialEq>(
    values: impl IntoIterator<Item = String>,
    key: impl Fn(&str) -> K,
) -> Vec<String> {
    let mut keys = Vec::new();
    values
        .into_iter()
        .filter(|value| {
            let own = key(value);
            let new = !keys.contains(&own);
            if new {
                keys.push(own);
            }
            new
        })
        .collect()
}
