//! One line of a report, written so that GitHub reads nothing in it as a link,
//! a mention, or a mark. As `feedback-safe-inline.ts` does it on the web.

use std::sync::LazyLock;

use regex::Regex;
use unicode_normalization::UnicodeNormalization;

use crate::text::{is_js_space, js_trim};

/// A run of text with one look.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Segment {
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub chunks: Vec<Chunk>,
}

/// Plain words, or a piece that GitHub must show as it is, in a code span.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Chunk {
    pub text: String,
    pub code: bool,
}

impl Chunk {
    fn plain(text: &str) -> Self {
        Self {
            text: text.into(),
            code: false,
        }
    }

    pub fn code(text: &str) -> Self {
        Self {
            text: text.into(),
            code: true,
        }
    }
}

impl Segment {
    /// Text with no marks. It must be clean, and one line.
    pub fn plain(text: &str) -> Self {
        Self {
            chunks: chunks_of(text),
            ..Self::default()
        }
    }

    pub fn text(&self) -> String {
        self.chunks
            .iter()
            .map(|chunk| chunk.text.as_str())
            .collect()
    }
}

fn pattern(source: &str) -> Regex {
    Regex::new(source).expect("the pattern is valid")
}

/// Text that GitHub turns into a link, a notification, an emoji, or a formula
/// after it has read the Markdown. The list is wide on purpose: a match only
/// changes the font.
static LIVE_TEXT: LazyLock<Regex> = LazyLock::new(|| {
    pattern(concat!(
        r"(?i)[@#$]|://|www\.|(?:mailto|xmpp):|gh-[0-9]|ghsa-|cve-[0-9]",
        r"|:[a-z+-][a-z0-9_+-]*:|\.[a-z]{2,}/",
        r"|(?:^|[^a-z0-9])[0-9a-f]{7,}(?:[^a-z0-9]|$)",
    ))
});

/// Chinese and Japanese have no spaces, so their characters end a word here.
static EAST_ASIAN: LazyLock<Regex> =
    LazyLock::new(|| pattern(r"[\p{sc=Han}\p{sc=Hiragana}\p{sc=Katakana}\x{3000}-\x{303f}]"));

static INVISIBLE: LazyLock<Regex> = LazyLock::new(|| pattern(r"[\p{Cc}\p{Cf}\p{Co}]"));

static ITEM_START: LazyLock<Regex> = LazyLock::new(|| pattern(r"^([0-9]+)([.)])"));

const EDGE: &str = "()[]\"'“”‘’«»‹›（）,.;:!?，；：！？…";

/// One line feed for each kind of line end, and no invisible characters. Two
/// joiners stay, because Persian, Hindi, and emoji need them.
pub fn clean_text(text: &str) -> String {
    let text = text.replace("\r\n", "\n");
    let mut letter = [0; 4];
    text.chars()
        .filter_map(|c| match c {
            '\n' | '\r' | '\u{85}' | '\u{2028}' | '\u{2029}' => Some('\n'),
            '\t' | '\u{b}' | '\u{c}' => Some(' '),
            '\u{200c}' | '\u{200d}' => Some(c),
            c if c.is_ascii_graphic() || c == ' ' => Some(c),
            c => (!INVISIBLE.is_match(c.encode_utf8(&mut letter))).then_some(c),
        })
        .collect()
}

/// A joiner or a look-alike can hide a reference, and it can also end one. So
/// the word is read as it is, without joiners, and with look-alikes resolved.
fn is_live(word: &str) -> bool {
    if LIVE_TEXT.is_match(word) {
        return true;
    }
    if word.is_ascii() {
        return false;
    }
    let joined = word.replace(['\u{200c}', '\u{200d}'], "");
    LIVE_TEXT.is_match(&joined) || LIVE_TEXT.is_match(&joined.nfkc().collect::<String>())
}

fn push_word(chunks: &mut Vec<Chunk>, word: &str) {
    if !is_live(word) {
        chunks.push(Chunk::plain(word));
        return;
    }
    let is_edge = |c: char| EDGE.contains(c);
    let rest = word.trim_start_matches(is_edge);
    let core = rest.trim_end_matches(is_edge);
    let (before, after) = (&word[..word.len() - rest.len()], &rest[core.len()..]);
    let parts = [Chunk::plain(before), Chunk::code(core), Chunk::plain(after)];
    chunks.extend(parts.into_iter().filter(|chunk| !chunk.text.is_empty()));
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Space,
    EastAsian,
    Other,
}

/// Text in plain and code chunks. It must be clean, and one line.
pub fn chunks_of(text: &str) -> Vec<Chunk> {
    let mut letter = [0; 4];
    let mut is_east_asian =
        |c: char| !c.is_ascii() && EAST_ASIAN.is_match(c.encode_utf8(&mut letter));
    let mut chunks = Vec::new();
    let mut start = 0;
    let mut open: Option<Kind> = None;
    let mut close = |kind: Option<Kind>, word: &str| match kind {
        None => {}
        // A run that starts in Chinese can hold wide spaces and nothing else.
        Some(_) if js_trim(word).is_empty() => chunks.push(Chunk::plain(" ")),
        Some(_) => push_word(&mut chunks, word),
    };
    for (at, c) in text.char_indices() {
        let kind = if open == Some(Kind::EastAsian) && is_east_asian(c) {
            Kind::EastAsian
        } else if is_js_space(c) {
            Kind::Space
        } else if is_east_asian(c) {
            Kind::EastAsian
        } else {
            Kind::Other
        };
        if open != Some(kind) {
            close(open, &text[start..at]);
            start = at;
            open = Some(kind);
        }
    }
    close(open, &text[start..]);
    chunks
}

fn code_span(text: &str) -> String {
    let longest = text.split(|c| c != '`').map(str::len).max().unwrap_or(0);
    let fence = "`".repeat(longest + 1);
    let touches = text.starts_with('`') || text.ends_with('`');
    let pad = if touches { " " } else { "" };
    format!("{fence}{pad}{text}{pad}{fence}")
}

/// The one way to put written pieces beside each other. Backticks that touch
/// count as one fence, so two code spans in a row would open and close at the
/// wrong places, and their text would be live. A space keeps them apart.
fn join_pieces(pieces: impl Iterator<Item = String>) -> String {
    pieces.fold(String::new(), |mut line, piece| {
        if line.ends_with('`') && piece.starts_with('`') {
            line.push(' ');
        }
        line + &piece
    })
}

fn chunk_markdown(chunk: &Chunk) -> String {
    if chunk.code {
        return code_span(&chunk.text);
    }
    let mut written = String::with_capacity(chunk.text.len());
    for c in chunk.text.chars() {
        match c {
            '`' => written.push_str("&#96;"),
            '\\' | '*' | '_' | '[' | ']' | '<' | '>' | '#' | '|' | '~' | '&' => {
                written.extend(['\\', c]);
            }
            c => written.push(c),
        }
    }
    written
}

/// Marks are written as tags: `**` stays literal between some letters and
/// punctuation, which is common in Chinese, and a tag never does.
fn segment_markdown(segment: &Segment) -> String {
    let mut text = join_pieces(segment.chunks.iter().map(chunk_markdown));
    if js_trim(&text).is_empty() {
        return text;
    }
    let marks = [
        (segment.bold, "strong"),
        (segment.italic, "em"),
        (segment.underline, "ins"),
    ];
    for (_, tag) in marks.into_iter().filter(|mark| mark.0) {
        text = format!("<{tag}>{text}</{tag}>");
    }
    text
}

/// One line of Markdown that cannot start a block of its own.
pub fn line_markdown(segments: &[Segment]) -> String {
    let joined = join_pieces(segments.iter().map(segment_markdown));
    let line = js_trim(&joined);
    if line.starts_with(['-', '+', '=', ':']) {
        return format!("\\{line}");
    }
    if let Some(found) = ITEM_START.captures(line) {
        let rest = &line[found[0].len()..];
        if rest.is_empty() || rest.starts_with(is_js_space) {
            return format!("{}\\{}{rest}", &found[1], &found[2]);
        }
    }
    line.into()
}

pub fn line_text(segments: &[Segment]) -> String {
    let text: String = segments.iter().map(Segment::text).collect();
    js_trim(&text).into()
}

/// A short text on one line, such as a name or a title, with no formatting.
pub fn clean_line(text: &str) -> String {
    let clean = clean_text(text);
    let words = clean.split(is_js_space).filter(|word| !word.is_empty());
    words.collect::<Vec<_>>().join(" ")
}

/// A name or a table cell as Markdown.
pub fn safe_inline(text: &str) -> String {
    line_markdown(&[Segment::plain(&clean_line(text).replace('|', "/"))])
}

/// An issue title. GitHub reads only code spans in one, so nothing is escaped,
/// and a backtick of the reporter becomes an apostrophe.
pub fn safe_title(text: &str) -> String {
    let chunks = chunks_of(&clean_line(text).replace('`', "'"));
    join_pieces(chunks.into_iter().map(|chunk| {
        if chunk.code {
            format!("`{}`", chunk.text)
        } else {
            chunk.text
        }
    }))
}
