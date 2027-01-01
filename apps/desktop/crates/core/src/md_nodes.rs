//! The Markdown parser of the code mode. It follows the rules that the web app
//! leaves on in `markdown-exit` (`resume-md-nodes.ts` turns the others off):
//! headings, lists, paragraphs, escapes, emphasis, and links. Every other text
//! stays as the person typed it. The parser is written out here because a
//! general one reads the hard cases in its own way.

use std::sync::LazyLock;

use regex::Regex;

use crate::text::js_trim;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Tag {
    Paragraph,
    Heading(u8),
    Bullets,
    /// A numbered list, with its first number.
    Numbers(usize),
    Item,
    Strong,
    Em,
    Link,
    Break,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Node {
    Text(String),
    Element {
        tag: Tag,
        /// The address of a link, as the person typed it.
        href: String,
        children: Vec<Node>,
    },
}

impl Node {
    pub fn new(tag: Tag, children: Vec<Self>) -> Self {
        Self::Element {
            tag,
            href: String::new(),
            children,
        }
    }

    pub fn tag(&self) -> Option<Tag> {
        match self {
            Self::Text(_) => None,
            Self::Element { tag, .. } => Some(*tag),
        }
    }

    pub fn children(&self) -> &[Self] {
        match self {
            Self::Text(_) => &[],
            Self::Element { children, .. } => children,
        }
    }

    pub fn is_list(&self) -> bool {
        matches!(self.tag(), Some(Tag::Bullets | Tag::Numbers(_)))
    }
}

/// How deep lists and links go, as in the web parser.
const MAX_NESTING: usize = 100;
/// How deep emphasis goes. No text that a person writes comes near it.
const MAX_EMPHASIS: usize = 300;
/// The steps that the search for link ends may take in one text. A damaged
/// file could make that search very long.
const MAX_STEPS: usize = 20_000_000;

fn is_space(c: char) -> bool {
    c == ' ' || c == '\t'
}

// --- Inline text ------------------------------------------------------------

static PUNCTUATION: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[\p{P}\p{S}]$").expect("a fixed pattern"));
static CJK_LETTER: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^[\p{Script=Han}\p{Script=Hiragana}\p{Script=Katakana}\p{Script=Hangul}]$")
        .expect("a fixed pattern")
});

fn is_char(pattern: &Regex, c: char) -> bool {
    pattern.is_match(c.encode_utf8(&mut [0; 4]))
}

fn is_punctuation(c: char) -> bool {
    c.is_ascii_punctuation() || (!c.is_ascii() && is_char(&PUNCTUATION, c))
}

fn is_cjk(c: char) -> bool {
    !c.is_ascii() && is_char(&CJK_LETTER, c)
}

fn is_white(c: char) -> bool {
    matches!(c, '\u{9}'..='\u{d}' | ' ' | '\u{a0}' | '\u{1680}' | '\u{2000}'..='\u{200a}'
        | '\u{202f}' | '\u{205f}' | '\u{3000}')
}

struct Delimiter {
    marker: char,
    length: usize,
    token: usize,
    end: Option<usize>,
    open: bool,
    close: bool,
}

#[derive(Clone, Debug, PartialEq)]
enum Token {
    Text(String),
    Open(Tag, String),
    Close(Tag),
    Break,
}

struct Inline<'a> {
    src: &'a [char],
    pos: usize,
    max: usize,
    level: usize,
    pending: String,
    tokens: Vec<Token>,
    /// One list of emphasis markers for the text, and one for each link.
    delimiters: Vec<Vec<Delimiter>>,
    current: usize,
    /// Where the token at a position ends, once it is known.
    ends: Vec<usize>,
    steps: &'a mut usize,
}

impl Inline<'_> {
    fn spend(&mut self) -> Result<(), String> {
        *self.steps += 1;
        if *self.steps > MAX_STEPS {
            return Err("The text has too many open brackets".into());
        }
        Ok(())
    }

    fn at(&self, pos: usize) -> Option<char> {
        (pos < self.max).then(|| self.src[pos])
    }

    fn push(&mut self, token: Token) {
        if !self.pending.is_empty() {
            let text = std::mem::take(&mut self.pending);
            self.tokens.push(Token::Text(text));
        }
        self.tokens.push(token);
    }

    fn text(&mut self, silent: bool) -> bool {
        let stops = "\n!#$%&*+-:<=>@[\\]^_`{}~";
        let length = self.src[self.pos..self.max]
            .iter()
            .take_while(|c| !stops.contains(**c))
            .count();
        if !silent {
            self.pending.extend(&self.src[self.pos..self.pos + length]);
        }
        self.pos += length;
        length > 0
    }

    fn skip_spaces(&mut self) {
        while self.at(self.pos).is_some_and(is_space) {
            self.pos += 1;
        }
    }

    fn newline(&mut self, silent: bool) -> bool {
        if self.src[self.pos] != '\n' {
            return false;
        }
        if !silent {
            let kept = self.pending.trim_end_matches(' ').len();
            let is_break = self.pending.len() - kept >= 2;
            self.pending.truncate(kept);
            self.push(if is_break {
                Token::Break
            } else {
                Token::Text("\n".into())
            });
        }
        self.pos += 1;
        self.skip_spaces();
        true
    }

    fn escape(&mut self, silent: bool) -> bool {
        if self.src[self.pos] != '\\' {
            return false;
        }
        let Some(next) = self.at(self.pos + 1) else {
            return false;
        };
        self.pos += 2;
        if next == '\n' {
            if !silent {
                self.push(Token::Break);
            }
            self.skip_spaces();
            return true;
        }
        if !silent {
            let mut text = String::from(next);
            if !next.is_ascii_punctuation() {
                text.insert(0, '\\');
            }
            self.push(Token::Text(text));
        }
        true
    }

    /// Whether a run of markers opens and closes emphasis, by CommonMark, and
    /// by the CJK-friendly rule next to a letter of those scripts.
    fn flanks(&self, start: usize, end: usize, splits_words: bool) -> (bool, bool) {
        let last = start.checked_sub(1).map_or(' ', |at| self.src[at]);
        let next = self.at(end).unwrap_or(' ');
        let (last_cjk, next_cjk) = (is_cjk(last), is_cjk(next));
        let (last_punctuation, next_punctuation) = (is_punctuation(last), is_punctuation(next));
        let (last_white, next_white) = (is_white(last), is_white(next));
        let left = !next_white && (!next_punctuation || last_white || last_punctuation || last_cjk);
        let right =
            !last_white && (!last_punctuation || next_white || next_punctuation || next_cjk);
        (
            left && (splits_words || !right || last_punctuation),
            right && (splits_words || !left || next_punctuation),
        )
    }

    fn emphasis(&mut self, silent: bool) -> bool {
        let marker = self.src[self.pos];
        if silent || !matches!(marker, '*' | '_') {
            return false;
        }
        let start = self.pos;
        while self.at(self.pos) == Some(marker) {
            self.pos += 1;
        }
        let length = self.pos - start;
        let (open, close) = self.flanks(start, self.pos, marker == '*');
        for _ in 0..length {
            self.push(Token::Text(marker.into()));
            self.delimiters[self.current].push(Delimiter {
                marker,
                length,
                token: self.tokens.len() - 1,
                end: None,
                open,
                close,
            });
        }
        true
    }

    /// Where the label that opens at `start` ends. A link in it gives nothing.
    fn label_end(&mut self, start: usize) -> Result<Option<usize>, String> {
        let old = self.pos;
        self.pos = start + 1;
        let mut level = 1;
        let mut found = None;
        while self.pos < self.max {
            self.spend()?;
            let marker = self.src[self.pos];
            if marker == ']' {
                level -= 1;
                if level == 0 {
                    found = Some(self.pos);
                    break;
                }
            }
            let before = self.pos;
            self.skip_token()?;
            if marker == '[' {
                if before + 1 != self.pos {
                    break;
                }
                level += 1;
            }
        }
        self.pos = old;
        Ok(found)
    }

    fn destination(&mut self, start: usize) -> Result<Option<(usize, String)>, String> {
        let mut pos = start;
        if self.at(pos) == Some('<') {
            pos += 1;
            while let Some(c) = self.at(pos) {
                self.spend()?;
                match c {
                    '\n' | '<' => return Ok(None),
                    '>' => return Ok(Some((pos + 1, unescape(&self.src[start + 1..pos])))),
                    '\\' if pos + 1 < self.max => pos += 2,
                    _ => pos += 1,
                }
            }
            return Ok(None);
        }
        let mut level = 0;
        while let Some(c) = self.at(pos) {
            self.spend()?;
            match c {
                '\0'..=' ' | '\u{7f}' => break,
                '\\' if pos + 1 < self.max => {
                    if self.src[pos + 1] == ' ' {
                        break;
                    }
                    pos += 2;
                    continue;
                }
                '(' => {
                    level += 1;
                    if level > 32 {
                        return Ok(None);
                    }
                }
                ')' if level == 0 => break,
                ')' => level -= 1,
                _ => {}
            }
            pos += 1;
        }
        let fits = pos > start && level == 0;
        Ok(fits.then(|| (pos, unescape(&self.src[start..pos]))))
    }

    /// Where a link's title ends. The résumé has no place for the title.
    fn title_end(&mut self, start: usize) -> Result<Option<usize>, String> {
        let end = match self.at(start) {
            Some('(') => ')',
            Some(quote @ ('"' | '\'')) => quote,
            _ => return Ok(None),
        };
        let mut pos = start + 1;
        while let Some(c) = self.at(pos) {
            self.spend()?;
            if c == end {
                return Ok(Some(pos + 1));
            }
            if c == '(' && end == ')' {
                return Ok(None);
            }
            pos += if c == '\\' && pos + 1 < self.max {
                2
            } else {
                1
            };
        }
        Ok(None)
    }

    fn after_space(&self, mut pos: usize) -> usize {
        while self.at(pos).is_some_and(|c| is_space(c) || c == '\n') {
            pos += 1;
        }
        pos
    }

    fn link(&mut self, silent: bool) -> Result<bool, String> {
        if self.src[self.pos] != '[' {
            return Ok(false);
        }
        let label = self.pos + 1;
        let Some(label_end) = self.label_end(self.pos)? else {
            return Ok(false);
        };
        if self.at(label_end + 1) != Some('(') {
            return Ok(false);
        }
        let mut pos = self.after_space(label_end + 2);
        if pos >= self.max {
            return Ok(false);
        }
        let mut href = String::new();
        if let Some((end, target)) = self.destination(pos)? {
            if is_allowed(&target) {
                href = target;
                pos = end;
            }
            let start = pos;
            pos = self.after_space(pos);
            if pos > start
                && let Some(end) = self.title_end(pos)?
            {
                pos = self.after_space(end);
            }
        }
        if self.at(pos) != Some(')') {
            return Ok(false);
        }
        if !silent {
            let (max, outer) = (self.max, self.current);
            self.pos = label;
            self.max = label_end;
            self.push(Token::Open(Tag::Link, href));
            self.level += 1;
            self.delimiters.push(Vec::new());
            self.current = self.delimiters.len() - 1;
            self.tokenize()?;
            self.push(Token::Close(Tag::Link));
            self.level -= 1;
            self.current = outer;
            self.max = max;
        }
        self.pos = pos + 1;
        Ok(true)
    }

    fn rule(&mut self, silent: bool) -> Result<bool, String> {
        Ok(self.text(silent)
            || self.newline(silent)
            || self.escape(silent)
            || self.emphasis(silent)
            || self.link(silent)?)
    }

    fn skip_token(&mut self) -> Result<(), String> {
        let start = self.pos;
        if self.ends[start] > 0 {
            self.pos = self.ends[start];
            return Ok(());
        }
        let mut matched = false;
        if self.level < MAX_NESTING {
            self.level += 1;
            matched = self.rule(true)?;
            self.level -= 1;
        } else {
            self.pos = self.max;
        }
        if !matched {
            self.pos += 1;
        }
        self.ends[start] = self.pos;
        Ok(())
    }

    fn tokenize(&mut self) -> Result<(), String> {
        while self.pos < self.max {
            if self.level < MAX_NESTING && self.rule(false)? {
                continue;
            }
            self.pending.push(self.src[self.pos]);
            self.pos += 1;
        }
        if !self.pending.is_empty() {
            let text = std::mem::take(&mut self.pending);
            self.tokens.push(Token::Text(text));
        }
        Ok(())
    }
}

/// An address that the web parser takes for a link.
fn is_allowed(href: &str) -> bool {
    let href = js_trim(href).to_lowercase();
    let is_bad = ["vbscript:", "javascript:", "file:", "data:"]
        .iter()
        .any(|scheme| href.starts_with(scheme));
    let is_image = ["gif;", "png;", "jpeg;", "webp;"].iter().any(|kind| {
        href.strip_prefix("data:image/")
            .is_some_and(|rest| rest.starts_with(kind))
    });
    !is_bad || is_image
}

/// The character of `&#65;`, `&#x41;`, or one of the common names.
fn entity(name: &str) -> Option<char> {
    let Some(number) = name.strip_prefix('#') else {
        return Some(match name {
            "amp" | "AMP" => '&',
            "lt" | "LT" => '<',
            "gt" | "GT" => '>',
            "quot" | "QUOT" => '"',
            "apos" => '\'',
            "nbsp" => '\u{a0}',
            _ => return None,
        });
    };
    let (digits, radix) = match number.strip_prefix(['x', 'X']) {
        Some(digits) => (digits, 16),
        None => (number, 10),
    };
    if !(1..=8).contains(&digits.len()) || !digits.chars().all(|c| c.is_digit(radix)) {
        return None;
    }
    let code = u32::from_str_radix(digits, radix).ok()?;
    let is_control = matches!(code, 0..=8 | 11 | 14..=31 | 127..=159);
    let is_no_character = (0xfdd0..=0xfdef).contains(&code) || code & 0xfffe == 0xfffe;
    if is_control || is_no_character {
        return None;
    }
    char::from_u32(code)
}

fn unescape(src: &[char]) -> String {
    let mut out = String::new();
    let mut i = 0;
    while i < src.len() {
        if src[i] == '\\' && src.get(i + 1).is_some_and(char::is_ascii_punctuation) {
            out.push(src[i + 1]);
            i += 2;
            continue;
        }
        if src[i] == '&' {
            let name: String = src[i + 1..]
                .iter()
                .take(33)
                .take_while(|c| **c != ';')
                .collect();
            let end = i + 1 + name.chars().count();
            if src.get(end) == Some(&';')
                && let Some(c) = entity(&name)
            {
                out.push(c);
                i = end + 1;
                continue;
            }
        }
        out.push(src[i]);
        i += 1;
    }
    out
}

/// Pairs the markers that open and close emphasis.
fn pair(delimiters: &mut [Delimiter]) {
    // For each marker, kind, and length: no opener stands at or before this one.
    let mut bottoms = [[None; 6]; 2];
    let mut header = 0;
    let mut last_token = None;
    let mut jumps = Vec::with_capacity(delimiters.len());
    for closer in 0..delimiters.len() {
        jumps.push(0);
        let token = delimiters[closer].token;
        if delimiters[header].marker != delimiters[closer].marker
            || last_token.is_none_or(|last| last + 1 != token)
        {
            header = closer;
        }
        last_token = Some(token);
        if !delimiters[closer].close {
            continue;
        }
        let marker = delimiters[closer].marker;
        let length = delimiters[closer].length;
        let row = usize::from(marker == '_');
        let bottom_of = |open: bool| if open { 3 } else { 0 } + length % 3;
        let bottom: Option<usize> = bottoms[row][bottom_of(delimiters[closer].open)];
        let first = (header).checked_sub(jumps[header] + 1);
        let mut opener = first;
        let mut matched = false;
        while let Some(at) = opener.filter(|at| bottom.is_none_or(|bottom| *at > bottom)) {
            let candidate = &delimiters[at];
            if candidate.marker == marker && candidate.open && candidate.end.is_none() {
                let is_odd = (candidate.close || delimiters[closer].open)
                    && (candidate.length + length) % 3 == 0
                    && (candidate.length % 3 != 0 || length % 3 != 0);
                if !is_odd {
                    let jump = if at > 0 && !delimiters[at - 1].open {
                        jumps[at - 1] + 1
                    } else {
                        0
                    };
                    jumps[closer] = closer - at + jump;
                    jumps[at] = jump;
                    delimiters[closer].open = false;
                    delimiters[at].end = Some(closer);
                    delimiters[at].close = false;
                    matched = true;
                    last_token = None;
                    break;
                }
            }
            opener = at.checked_sub(jumps[at] + 1);
        }
        if !matched && first.is_some() {
            bottoms[row][bottom_of(delimiters[closer].open)] = first;
        }
    }
}

/// Turns the paired markers into emphasis.
fn mark(tokens: &mut [Token], delimiters: &[Delimiter]) {
    let mut i = delimiters.len();
    while i > 0 {
        i -= 1;
        let start = &delimiters[i];
        let Some(end) = start.end else {
            continue;
        };
        let is_strong = i > 0
            && delimiters[i - 1].end == Some(end + 1)
            && delimiters[i - 1].marker == start.marker
            && delimiters[i - 1].token + 1 == start.token
            && delimiters[end + 1].token == delimiters[end].token + 1;
        let tag = if is_strong { Tag::Strong } else { Tag::Em };
        tokens[start.token] = Token::Open(tag, String::new());
        tokens[delimiters[end].token] = Token::Close(tag);
        if is_strong {
            tokens[delimiters[i - 1].token] = Token::Text(String::new());
            tokens[delimiters[end + 1].token] = Token::Text(String::new());
            i -= 1;
        }
    }
}

fn push_node(nodes: &mut Vec<Node>, node: Node) {
    if let (Some(Node::Text(last)), Node::Text(text)) = (nodes.last_mut(), &node) {
        last.push_str(text);
        return;
    }
    nodes.push(node);
}

/// The nodes up to the token that closes `until`. An element with no text is
/// left out.
fn tree(
    tokens: &mut std::vec::IntoIter<Token>,
    until: Option<Tag>,
    depth: usize,
) -> Result<Vec<Node>, String> {
    if depth > MAX_EMPHASIS {
        return Err("The text has too many levels of emphasis".into());
    }
    let mut nodes = Vec::new();
    while let Some(token) = tokens.next() {
        match token {
            Token::Text(text) if text.is_empty() => {}
            Token::Text(text) => push_node(&mut nodes, Node::Text(text)),
            Token::Break => nodes.push(Node::new(Tag::Break, Vec::new())),
            Token::Close(tag) if Some(tag) == until => break,
            Token::Close(_) => {}
            Token::Open(tag, href) => {
                let children = tree(tokens, Some(tag), depth + 1)?;
                if !children.is_empty() {
                    nodes.push(Node::Element {
                        tag,
                        href,
                        children,
                    });
                }
            }
        }
    }
    Ok(nodes)
}

fn inline_nodes(text: &[char], steps: &mut usize) -> Result<Vec<Node>, String> {
    let mut state = Inline {
        src: text,
        pos: 0,
        max: text.len(),
        level: 0,
        pending: String::new(),
        tokens: Vec::new(),
        delimiters: vec![Vec::new()],
        current: 0,
        ends: vec![0; text.len()],
        steps,
    };
    state.tokenize()?;
    let mut tokens = state.tokens;
    for mut delimiters in state.delimiters {
        pair(&mut delimiters);
        mark(&mut tokens, &delimiters);
    }
    tree(&mut tokens.into_iter(), None, 0)
}

// --- Blocks -----------------------------------------------------------------

struct Line {
    end: usize,
    /// Where the text of the line starts, after its white space.
    text: usize,
    /// The columns of white space before the text.
    indent: usize,
}

struct Blocks<'a> {
    src: &'a [char],
    lines: Vec<Line>,
    line: usize,
    /// The columns that the text of the open list item needs.
    block_indent: usize,
    list_indent: Option<usize>,
    level: usize,
    steps: usize,
}

struct Marker {
    ordered: bool,
    /// The bullet, or the character after the number.
    sign: char,
    /// The position after the marker.
    end: usize,
    number: usize,
}

fn trim(text: &[char]) -> &[char] {
    let is_edge = |c: &char| matches!(c, ' ' | '\t' | '\n' | '\r');
    let start = text.iter().take_while(|c| is_edge(c)).count();
    let end = text[start..]
        .iter()
        .rev()
        .take_while(|c| is_edge(c))
        .count();
    &text[start..text.len() - end]
}

impl Blocks<'_> {
    fn is_empty(&self, line: usize) -> bool {
        self.lines
            .get(line)
            .is_none_or(|line| line.text >= line.end)
    }

    fn is_code_deep(&self, line: usize) -> bool {
        self.lines[line].indent >= self.block_indent + 4
    }

    fn marker(&self, line: usize) -> Option<Marker> {
        let line = &self.lines[line];
        let text = &self.src[line.text..line.end];
        let digits = text.iter().take_while(|c| c.is_ascii_digit()).count();
        let sign = *text.get(digits)?;
        let fits = match digits {
            0 => matches!(sign, '*' | '-' | '+'),
            1..=9 => matches!(sign, ')' | '.'),
            _ => false,
        };
        if !fits || text.get(digits + 1).is_some_and(|c| !is_space(*c)) {
            return None;
        }
        let number: String = text[..digits].iter().collect();
        Some(Marker {
            ordered: digits > 0,
            sign,
            end: line.text + digits + 1,
            number: number.parse().unwrap_or(0),
        })
    }

    fn list_marker(&self, line: usize) -> Option<Marker> {
        if self.is_code_deep(line) {
            return None;
        }
        let indent = self.lines[line].indent;
        if self.list_indent.is_some_and(|list| indent >= list + 4) && indent < self.block_indent {
            return None;
        }
        self.marker(line)
    }

    /// Whether a list that starts on this line ends the paragraph above it.
    fn list_ends_paragraph(&self, line: usize) -> bool {
        let Some(marker) = self.list_marker(line) else {
            return false;
        };
        if self.lines[line].indent < self.block_indent {
            return true;
        }
        let has_text = self.src[marker.end..self.lines[line].end]
            .iter()
            .any(|c| !is_space(*c));
        has_text && (!marker.ordered || marker.number == 1)
    }

    fn heading_level(&self, line: usize) -> Option<usize> {
        if self.is_code_deep(line) {
            return None;
        }
        let line = &self.lines[line];
        let text = &self.src[line.text..line.end];
        let level = text.iter().take_while(|c| **c == '#').count();
        let fits = (1..=6).contains(&level) && text.get(level).is_none_or(|c| is_space(*c));
        fits.then_some(level)
    }

    fn heading(&mut self, level: usize) -> Result<Option<Node>, String> {
        let line = &self.lines[self.line];
        let text = &self.src[line.text + level..line.end];
        let end = text
            .iter()
            .rposition(|c| !is_space(*c))
            .map_or(0, |at| at + 1);
        let mut text = &text[..end];
        let hashes = text.iter().rev().take_while(|c| **c == '#').count();
        let before = text.len() - hashes;
        if before > 0 && is_space(text[before - 1]) {
            text = &text[..before];
        }
        self.line += 1;
        let children = inline_nodes(trim(text), &mut self.steps)?;
        let tag = Tag::Heading(level as u8);
        Ok((!children.is_empty()).then(|| Node::new(tag, children)))
    }

    fn paragraph(&mut self) -> Result<Node, String> {
        let first = self.line;
        let mut next = first + 1;
        while next < self.lines.len() && !self.is_empty(next) {
            let is_deep = self.is_code_deep(next);
            if !is_deep && (self.list_ends_paragraph(next) || self.heading_level(next).is_some()) {
                break;
            }
            next += 1;
        }
        self.line = next;
        // The white space at the start of each line has no meaning here.
        let mut text = Vec::new();
        for line in &self.lines[first..next] {
            text.extend(&self.src[line.text..line.end]);
            text.push('\n');
        }
        let children = inline_nodes(trim(&text), &mut self.steps)?;
        Ok(Node::new(Tag::Paragraph, children))
    }

    fn list(&mut self, first: Marker) -> Result<Node, String> {
        let (ordered, sign, start) = (first.ordered, first.sign, first.number);
        let mut marker = first;
        let mut items = Vec::new();
        loop {
            let at = self.line;
            let line = &self.lines[at];
            let (old_text, old_indent) = (line.text, line.indent);
            let initial = old_indent + marker.end - old_text;
            let mut offset = initial;
            let mut text = marker.end;
            while text < line.end && is_space(self.src[text]) {
                offset += if self.src[text] == '\t' {
                    4 - offset % 4
                } else {
                    1
                };
                text += 1;
            }
            let is_bare = text >= line.end;
            let gap = offset - initial;
            let gap = if is_bare || gap > 4 { 1 } else { gap };

            let old_list = self.list_indent.replace(self.block_indent);
            let old_block = std::mem::replace(&mut self.block_indent, initial + gap);
            self.lines[at].text = text;
            self.lines[at].indent = offset;
            self.level += 2;
            let children = if is_bare && self.is_empty(at + 1) {
                self.line = (at + 2).min(self.lines.len());
                Vec::new()
            } else {
                self.blocks()?
            };
            self.level -= 2;
            self.block_indent = old_block;
            self.list_indent = old_list;
            self.lines[at].text = old_text;
            self.lines[at].indent = old_indent;
            if !children.is_empty() {
                items.push(Node::new(Tag::Item, children));
            }

            let next = self.line;
            if next >= self.lines.len()
                || self.lines[next].indent < self.block_indent
                || self.is_code_deep(next)
            {
                break;
            }
            match self.marker(next) {
                Some(found) if found.ordered == ordered && found.sign == sign => marker = found,
                _ => break,
            }
        }
        let tag = if ordered {
            Tag::Numbers(start)
        } else {
            Tag::Bullets
        };
        Ok(Node::new(tag, items))
    }

    fn blocks(&mut self) -> Result<Vec<Node>, String> {
        let mut nodes = Vec::new();
        loop {
            while self.line < self.lines.len() && self.is_empty(self.line) {
                self.line += 1;
            }
            if self.line >= self.lines.len() || self.lines[self.line].indent < self.block_indent {
                break;
            }
            if self.level >= MAX_NESTING {
                self.line = self.lines.len();
                break;
            }
            if let Some(marker) = self.list_marker(self.line) {
                nodes.push(self.list(marker)?);
            } else if let Some(level) = self.heading_level(self.line) {
                nodes.extend(self.heading(level)?);
            } else {
                nodes.push(self.paragraph()?);
            }
            if self.line < self.lines.len() && self.is_empty(self.line) {
                self.line += 1;
            }
        }
        Ok(nodes)
    }
}

/// A parent whose one child is a paragraph takes that paragraph's text.
fn unwrap_single(node: Node) -> Node {
    let Node::Element {
        tag,
        href,
        children,
    } = node
    else {
        return node;
    };
    let has_text = |node: &Node| !matches!(node, Node::Text(text) if js_trim(text).is_empty());
    let mut full = children.iter().filter(|node| has_text(node));
    let only = full.next().filter(|_| full.next().is_none());
    let children = match only {
        Some(node) if node.tag() == Some(Tag::Paragraph) => node.children().to_vec(),
        _ => children.into_iter().map(unwrap_single).collect(),
    };
    Node::Element {
        tag,
        href,
        children,
    }
}

/// The blocks of a Markdown text. A text that is damaged on purpose, so that
/// it would take minutes to read, gives an error.
pub(crate) fn parse(text: &str) -> Result<Vec<Node>, String> {
    let text = text.replace("\r\n", "\n").replace('\r', "\n");
    let src: Vec<char> = text.replace('\0', "\u{fffd}").chars().collect();
    let mut lines = Vec::new();
    let mut start = 0;
    while start < src.len() {
        let end = src[start..]
            .iter()
            .position(|c| *c == '\n')
            .map_or(src.len(), |at| start + at);
        let mut indent = 0;
        let mut text = start;
        while text < end && is_space(src[text]) {
            indent += if src[text] == '\t' { 4 - indent % 4 } else { 1 };
            text += 1;
        }
        lines.push(Line { end, text, indent });
        start = end + 1;
    }
    let mut state = Blocks {
        src: &src,
        lines,
        line: 0,
        block_indent: 0,
        list_indent: None,
        level: 0,
        steps: 0,
    };
    let nodes = state.blocks()?;
    Ok(nodes.into_iter().map(unwrap_single).collect())
}
