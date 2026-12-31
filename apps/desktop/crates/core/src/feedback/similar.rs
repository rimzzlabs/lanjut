//! Issues with a title like the one that the person writes, as
//! `similar-issues.ts` has them. Only the words of that title leave the app.

use std::sync::LazyLock;
use std::time::Duration;

use regex::Regex;
use serde_json::Value;

use super::issue::cut;
use super::send::{Client, MAX_ANSWER, issue_url};
use crate::text::is_js_space;

/// Too short a title matches everything. Below this the search waits. It
/// counts UTF-16 units, as the web does.
pub const SIMILAR_MIN: usize = 8;
/// Nobody waits for this answer, so it can take a while, but not for ever.
pub const SIMILAR_TIMEOUT: Duration = Duration::from_secs(10);
const LONGEST: usize = 100;

static WORD: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"[\p{L}\p{N}]").expect("the pattern is valid"));

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SimilarIssue {
    pub number: u64,
    pub title: String,
    pub is_open: bool,
    /// A page of github.com, so the app can open it.
    pub url: String,
}

/// The words of a title: letters, digits, and spaces only, so nothing in it can
/// steer the search.
pub fn similar_query(title: &str) -> String {
    let mut letter = [0; 4];
    let words: String = title
        .chars()
        .map(|c| {
            let is_word = !is_js_space(c) && WORD.is_match(c.encode_utf8(&mut letter));
            if is_word { c } else { ' ' }
        })
        .collect();
    let words = words.split_ascii_whitespace().collect::<Vec<_>>().join(" ");
    cut(&words, LONGEST).to_owned()
}

fn issue_of(value: &Value) -> Option<SimilarIssue> {
    let state = value.get("state")?.as_str()?;
    Some(SimilarIssue {
        number: value.get("number")?.as_u64()?,
        title: value.get("title")?.as_str()?.to_owned(),
        is_open: match state {
            "open" => true,
            "closed" => false,
            _ => return None,
        },
        url: issue_url(value)?,
    })
}

impl Client {
    /// Asks for issues like these words, once. Nothing means that the server did
    /// not answer. It blocks, so call it away from the window's thread.
    pub fn similar(&self, query: &str) -> Option<Vec<SimilarIssue>> {
        let request = self.agent.get(&self.endpoint).query("q", query);
        let mut response = request.call().ok()?;
        if response.status().as_u16() != 200 {
            return Some(Vec::new());
        }
        let body = response.body_mut().with_config().limit(MAX_ANSWER);
        let answer: Value = serde_json::from_slice(&body.read_to_vec().ok()?).ok()?;
        let issues = answer.get("issues").and_then(Value::as_array);
        Some(issues.into_iter().flatten().filter_map(issue_of).collect())
    }
}
