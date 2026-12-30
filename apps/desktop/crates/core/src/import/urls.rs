//! The addresses in a line of text, and the links that a PDF carries. It
//! mirrors `packages/resume/src/import/links.ts`.

use std::sync::LazyLock;

use regex::Regex;

use super::js::{re, unique_by};
use crate::text::js_trim;

/// A link of a PDF: where it goes, the text drawn under it, and its line.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PdfLink {
    pub url: String,
    pub label: String,
    pub line: String,
}

static SCHEME_URL: LazyLock<Regex> = LazyLock::new(|| re(r#"(?i)(?:https?://|www\.)[^\s|<>"]+"#));
// A domain with a path, such as github.com/name, in lowercase only. The
// leading character keeps an email's domain out.
static PATH_URL: LazyLock<Regex> =
    LazyLock::new(|| re(r#"(?:^|[^@\w.])(?:[a-z\d-]+\.)+[a-z]{2,}/[^\s|<>"]*"#));
static BARE_DOMAIN: LazyLock<Regex> = LazyLock::new(|| re(r"^(?:[a-z\d-]+\.)+[a-z]{2,}$"));

pub(super) fn clean_url(raw: &str) -> &str {
    js_trim(raw)
        .trim_start_matches(|c: char| !c.is_ascii_alphanumeric())
        .trim_end_matches([
            '.', ',', ';', ':', '!', '?', ')', ']', '}', '>', '»', '"', '\'', '”', '’', '•', '·',
        ])
}

/// Every web address in a line: with a scheme, with www, or with a path.
pub(super) fn find_urls(text: &str) -> Vec<String> {
    let rest = SCHEME_URL.replace_all(text, " ");
    let found = SCHEME_URL.find_iter(text).chain(PATH_URL.find_iter(&rest));
    let cleaned = found
        .map(|url| clean_url(url.as_str()).to_owned())
        .filter(|url| !url.is_empty());
    unique_by(cleaned, str::to_owned)
}

/// Whether a token is an address on its own. A bare domain counts only where
/// asked, because next.js in running text is a tool.
pub(super) fn is_url_token(token: &str, bare_domains: bool) -> bool {
    let cleaned = clean_url(token);
    if cleaned.is_empty() {
        return false;
    }
    if bare_domains && BARE_DOMAIN.is_match(cleaned) {
        return true;
    }
    find_urls(cleaned).first().is_some_and(|url| url == cleaned)
}

/// One spelling per address, so two forms of the same one match.
pub(super) fn url_key(url: &str) -> String {
    let lower = url.to_lowercase();
    let bare = lower
        .strip_prefix("https://")
        .or_else(|| lower.strip_prefix("http://"))
        .unwrap_or(&lower);
    let bare = bare.strip_prefix("www.").unwrap_or(bare);
    bare.trim_end_matches('/').into()
}
