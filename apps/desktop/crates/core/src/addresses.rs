//! Finds web and email addresses in text, as the web app's editor does
//! (linkifyjs).

use std::collections::HashSet;
use std::ops::Range;
use std::sync::LazyLock;

static DOMAINS: LazyLock<HashSet<&str>> =
    LazyLock::new(|| include_str!("../assets/tlds.txt").lines().collect());

const OPENS: &str = "([{<\"'“‘";
const ENDS: &str = ".,;:!?\"'”’…";

fn is_host(host: &str) -> bool {
    let is_label = |label: &str| {
        !label.is_empty()
            && !label.starts_with('-')
            && !label.ends_with('-')
            && label.chars().all(|c| c.is_alphanumeric() || c == '-')
    };
    let Some((rest, domain)) = host.rsplit_once('.') else {
        return false;
    };
    rest.split('.').all(is_label) && DOMAINS.contains(domain.to_lowercase().as_str())
}

fn is_email(text: &str) -> bool {
    text.split_once('@').is_some_and(|(name, host)| {
        !name.is_empty()
            && !name.starts_with('.')
            && !name.ends_with('.')
            && name
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || "!#$%&'*+/=?^_`{|}~.-".contains(c))
            && is_host(host)
    })
}

/// Whether the end of an address belongs to it, and not to the sentence.
fn ends_well(text: &str) -> bool {
    let closes = [('(', ')'), ('[', ']'), ('{', '}'), ('<', '>')];
    text.chars().next_back().is_some_and(|last| {
        !ENDS.contains(last)
            && closes.iter().all(|(open, close)| {
                last != *close || text.matches(*open).count() >= text.matches(*close).count()
            })
    })
}

/// Where a link on this word goes, if the whole word is an address.
pub fn address(word: &str) -> Option<String> {
    if word.contains(char::is_whitespace) || !ends_well(word) {
        return None;
    }
    let lower = word.to_lowercase();
    if let Some(rest) = lower.strip_prefix("mailto:") {
        return is_email(rest).then(|| word.into());
    }
    for scheme in ["https://", "http://"] {
        if let Some(rest) = lower.strip_prefix(scheme) {
            let starts = rest.chars().next().is_some_and(char::is_alphanumeric);
            return starts.then(|| word.into());
        }
    }
    if is_email(word) {
        return Some(format!("mailto:{word}"));
    }
    let end = word.find(['/', '?', '#']).unwrap_or(word.len());
    let host = &word[..end];
    let host = match host.rsplit_once(':') {
        Some((host, port)) if port.chars().all(|c| c.is_ascii_digit()) && !port.is_empty() => host,
        _ => host,
    };
    is_host(host).then(|| format!("http://{word}"))
}

/// The address that a word holds, also inside a pair of round or square
/// brackets.
pub fn address_in(word: &str) -> Option<(Range<usize>, String)> {
    if let Some(href) = address(word) {
        return Some((0..word.len(), href));
    }
    let inner = [('(', ')'), ('[', ']')]
        .into_iter()
        .find_map(|(open, close)| word.strip_prefix(open)?.strip_suffix(close))?;
    let end = word.len() - 1;
    Some((1..end, address(inner)?))
}

/// Every address in a text.
pub fn addresses(text: &str) -> Vec<(Range<usize>, String)> {
    let mut found = Vec::new();
    let mut from = 0;
    for word in text.split_inclusive(char::is_whitespace) {
        let start = from;
        from += word.len();
        let word = word.trim_end();
        let body = word.trim_start_matches(|c| OPENS.contains(c));
        let at = start + word.len() - body.len();
        let mut body = body;
        // What ends the sentence is no part of the address.
        while !body.is_empty() && !ends_well(body) {
            let last = body.chars().next_back().map_or(1, char::len_utf8);
            body = &body[..body.len() - last];
        }
        if let Some(href) = address(body) {
            found.push((at..at + body.len(), href));
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_word_that_is_an_address_links_where_the_web_app_links_it() {
        let to = |word| address(word);
        assert_eq!(
            to("github.com/ada").as_deref(),
            Some("http://github.com/ada")
        );
        assert_eq!(
            to("https://x.dev?a=1").as_deref(),
            Some("https://x.dev?a=1")
        );
        assert_eq!(
            to("ada@mail.co.uk").as_deref(),
            Some("mailto:ada@mail.co.uk")
        );
        for word in [
            "node.js",
            "3.5",
            "e.g",
            "github.com.",
            "example.com1",
            "@ada",
            "a..com",
        ] {
            assert_eq!(to(word), None, "{word}");
        }
        assert_eq!(address_in("(x.com)").unwrap().0, 1..6);
    }

    #[test]
    fn a_text_gives_its_addresses_without_the_sentence_around_them() {
        let text = "See “lanjut.org”, (https://a.b/c_(d)) or me@x.io.";
        let found: Vec<_> = addresses(text)
            .into_iter()
            .map(|(range, _)| &text[range])
            .collect();
        assert_eq!(found, ["lanjut.org", "https://a.b/c_(d)", "me@x.io"]);
    }
}
