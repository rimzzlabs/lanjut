//! How well a résumé covers a job posting. It mirrors
//! `packages/resume/src/match.ts`. The result is derived each time and never
//! stored, and nothing leaves the device.

use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;

use regex::Regex;
use unicode_normalization::UnicodeNormalization;

use crate::export_text::to_text;
use crate::model::Resume;
use crate::text::{is_js_space, js_len};

/// One word or two-word phrase from a posting.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub struct Term {
    /// The compared form: lower case, no accents, no plural `s`.
    pub key: String,
    /// The term as the posting first writes it, in lower case.
    pub label: String,
    /// How often the posting repeats it, at most three.
    pub weight: usize,
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub struct MatchReport {
    /// The weighted share of the posting's terms that the résumé holds, 0 to 100.
    pub score: u8,
    pub matched: Vec<Term>,
    /// The heaviest first. Ties keep the posting's order.
    pub missing: Vec<Term>,
}

#[derive(Clone)]
struct Token {
    key: String,
    label: String,
}

/// A word, or nothing for a stop word or a mark. No phrase spans a gap.
type Slot = Option<Token>;

const MAX_WEIGHT: usize = 3;
const MIN_PHRASE_COUNT: usize = 2;

/// Letters and digits, with `+` and `#` (c++, c#) and dots inside (node.js).
static WORD: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"[\p{L}\p{N}](?:[\p{L}\p{N}+#]|\.[\p{L}\p{N}])*").expect("a fixed pattern")
});
static MARK: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\p{M}").expect("a fixed pattern"));

/// The web app's list, one word a line (`match-stop-words.ts`).
static STOP_WORDS: LazyLock<HashSet<&str>> = LazyLock::new(|| {
    include_str!("../assets/match-stop-words.txt")
        .lines()
        .collect()
});

fn stem(word: &str) -> String {
    let marked = word
        .chars()
        .any(|c| c.is_ascii_digit() || matches!(c, '+' | '#' | '.'));
    let length = js_len(word);
    if marked || length <= 3 {
        return word.into();
    }
    if length > 4
        && let Some(start) = word.strip_suffix("ies")
    {
        return format!("{start}y");
    }
    let whole = ["ss", "us", "is"].iter().any(|end| word.ends_with(end));
    match word.strip_suffix('s') {
        Some(start) if !whole => start.into(),
        _ => word.into(),
    }
}

fn is_count(word: &str) -> bool {
    let digits = word.strip_suffix('+').unwrap_or(word);
    !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit())
}

fn slot(word: &str) -> Slot {
    let plain: String = word.nfkd().collect();
    let bare = MARK.replace_all(&plain, "");
    if js_len(&bare) < 2 || is_count(&bare) || STOP_WORDS.contains(&*bare) {
        return None;
    }
    let key = stem(&bare);
    (!STOP_WORDS.contains(key.as_str())).then(|| Token {
        key,
        label: word.into(),
    })
}

/// Whether the character at this place ends a phrase.
fn is_break(c: char, next: Option<char>) -> bool {
    match c {
        '.' => next.is_none_or(is_js_space),
        _ => ",;:!?()[]{}\n\r\t|•·/\"".contains(c),
    }
}

fn slots_of(text: &str) -> Vec<Slot> {
    let text = text.to_lowercase();
    let mut slots = Vec::new();
    let mut add = |phrase: &str| {
        slots.extend(WORD.find_iter(phrase).map(|word| slot(word.as_str())));
        slots.push(None);
    };
    let mut start = 0;
    let mut chars = text.char_indices().peekable();
    while let Some((at, c)) = chars.next() {
        if is_break(c, chars.peek().map(|(_, next)| *next)) {
            add(&text[start..at]);
            start = at + c.len_utf8();
        }
    }
    add(&text[start..]);
    slots
}

fn words_of(slots: &[Slot]) -> Vec<Token> {
    slots.iter().flatten().cloned().collect()
}

fn phrases_of(slots: &[Slot]) -> Vec<Token> {
    slots
        .windows(2)
        .filter_map(|pair| {
            let (first, second) = (pair[0].as_ref()?, pair[1].as_ref()?);
            Some(Token {
                key: format!("{} {}", first.key, second.key),
                label: format!("{} {}", first.label, second.label),
            })
        })
        .collect()
}

/// The terms that come up often enough, in the order they first appear.
fn count_terms(tokens: Vec<Token>, at_least: usize) -> Vec<Term> {
    let mut places: HashMap<String, usize> = HashMap::new();
    let mut terms: Vec<Term> = Vec::new();
    for token in tokens {
        if let Some(place) = places.get(&token.key) {
            terms[*place].weight += 1;
            continue;
        }
        places.insert(token.key.clone(), terms.len());
        terms.push(Term {
            key: token.key,
            label: token.label,
            weight: 1,
        });
    }
    terms.retain(|term| term.weight >= at_least);
    for term in &mut terms {
        term.weight = term.weight.min(MAX_WEIGHT);
    }
    terms
}

fn weight_of(terms: &[Term]) -> usize {
    terms.iter().map(|term| term.weight).sum()
}

/// Compares a posting with a résumé's text. A posting with no words left after
/// the stop words gives nothing.
pub fn match_posting(posting: &str, resume_text: &str) -> Option<MatchReport> {
    let slots = slots_of(posting);
    let mut terms = count_terms(words_of(&slots), 1);
    terms.extend(count_terms(phrases_of(&slots), MIN_PHRASE_COUNT));
    let total = weight_of(&terms);
    if total == 0 {
        return None;
    }
    let slots = slots_of(resume_text);
    let held: HashSet<String> = words_of(&slots)
        .into_iter()
        .chain(phrases_of(&slots))
        .map(|token| token.key)
        .collect();
    let (matched, mut missing): (Vec<_>, Vec<_>) =
        terms.into_iter().partition(|term| held.contains(&term.key));
    missing.sort_by_key(|term| std::cmp::Reverse(term.weight));
    // The same steps on the same floats as the web app, so a half rounds alike.
    let score = (weight_of(&matched) as f64 / total as f64 * 100.0).round();
    Some(MatchReport {
        score: score as u8,
        matched,
        missing,
    })
}

/// What the tracker can say about one application.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ApplicationMatch {
    NoResume,
    /// The linked résumé was deleted.
    ResumeGone,
    NoPosting,
    /// The posting holds only stop words.
    NoWords,
    Report(MatchReport),
}

/// Compares a posting with the text that the `.txt` export writes from the
/// linked résumé, so the match reads what hiring software reads.
pub fn match_application(
    resume_id: Option<&str>,
    resume: Option<&Resume>,
    posting: &str,
) -> ApplicationMatch {
    if resume_id.is_none() {
        return ApplicationMatch::NoResume;
    }
    let Some(resume) = resume else {
        return ApplicationMatch::ResumeGone;
    };
    if !crate::application::has_posting(posting) {
        return ApplicationMatch::NoPosting;
    }
    match_posting(posting, &to_text(resume))
        .map_or(ApplicationMatch::NoWords, ApplicationMatch::Report)
}
