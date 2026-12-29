//! String helpers that match JavaScript, so the desktop app and the web app
//! read and write the same text.

/// What JavaScript's `trim` and the `\s` class call white space.
pub fn is_js_space(c: char) -> bool {
    matches!(c, '\u{9}'..='\u{d}' | ' ' | '\u{a0}' | '\u{1680}' | '\u{2000}'..='\u{200a}'
        | '\u{2028}' | '\u{2029}' | '\u{202f}' | '\u{205f}' | '\u{3000}' | '\u{feff}')
}

pub fn js_trim(text: &str) -> &str {
    text.trim_matches(is_js_space)
}

/// Joins the parts that hold text, and skips the empty ones.
pub fn join_present(parts: &[&str], separator: &str) -> String {
    parts
        .iter()
        .filter(|part| !part.is_empty())
        .copied()
        .collect::<Vec<_>>()
        .join(separator)
}

/// The length JavaScript gives a string: UTF-16 units, not bytes.
pub fn js_len(text: &str) -> usize {
    text.encode_utf16().count()
}
