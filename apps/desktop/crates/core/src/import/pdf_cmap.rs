//! Reads the CMaps inside a PDF: from the codes of a string to glyphs, and
//! from codes to text.

use std::collections::HashMap;

/// More entries than Unicode has characters is no real font.
const MAX_ENTRIES: usize = 0x11_0000;

/// What a code maps to: the number of a glyph, or bytes of UTF-16 text.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Target {
    Number(u32),
    Text(Vec<u16>),
}

#[derive(Clone, Debug, Default)]
pub(super) struct CMap {
    name: Vec<u8>,
    /// The lowest and the highest code of each length in bytes.
    ranges: [Vec<(u32, u32)>; 4],
    map: HashMap<u32, Target>,
    /// Every code of two bytes is its own number.
    identity: bool,
}

#[derive(Clone, Debug, PartialEq)]
enum Token {
    Text(Vec<u16>),
    Name(Vec<u8>),
    Number(f64),
    Word(Vec<u8>),
}

struct Lexer<'a> {
    data: &'a [u8],
    at: usize,
}

fn is_space(byte: u8) -> bool {
    matches!(byte, 0 | 9 | 10 | 12 | 13 | 32)
}

fn is_delimiter(byte: u8) -> bool {
    matches!(
        byte,
        b'(' | b')' | b'<' | b'>' | b'[' | b']' | b'{' | b'}' | b'/' | b'%'
    )
}

impl Lexer<'_> {
    fn peek(&self) -> Option<u8> {
        self.data.get(self.at).copied()
    }

    fn word(&mut self) -> Vec<u8> {
        let rest = &self.data[self.at..];
        let end = rest
            .iter()
            .position(|byte| is_space(*byte) || is_delimiter(*byte))
            .unwrap_or(rest.len());
        self.at += end;
        rest[..end].to_vec()
    }

    fn hex_text(&mut self) -> Vec<u16> {
        let mut digits = Vec::new();
        while let Some(byte) = self.peek() {
            self.at += 1;
            if byte == b'>' {
                break;
            }
            digits.extend(char::from(byte).to_digit(16).map(|digit| digit as u16));
        }
        digits
            .chunks(2)
            .map(|pair| pair[0] << 4 | pair.get(1).copied().unwrap_or(0))
            .collect()
    }

    /// A text in brackets. Its escapes are rare in a CMap, so each one stands
    /// for the character after it.
    fn plain_text(&mut self) -> Vec<u16> {
        let mut text = Vec::new();
        let mut depth = 1;
        while let Some(byte) = self.peek() {
            self.at += 1;
            match byte {
                b'\\' => {
                    text.extend(self.peek().map(u16::from));
                    self.at += 1;
                    continue;
                }
                b'(' => depth += 1,
                b')' => depth -= 1,
                _ => {}
            }
            if depth == 0 {
                break;
            }
            text.push(byte.into());
        }
        text
    }

    fn next(&mut self) -> Option<Token> {
        loop {
            let byte = self.peek()?;
            self.at += 1;
            return Some(match byte {
                byte if is_space(byte) => continue,
                b'%' => {
                    let is_end = |byte: u8| matches!(byte, b'\n' | b'\r');
                    while self.peek().is_some_and(|byte| !is_end(byte)) {
                        self.at += 1;
                    }
                    continue;
                }
                b'/' => Token::Name(self.word()),
                b'<' if self.peek() != Some(b'<') => Token::Text(self.hex_text()),
                b'(' => Token::Text(self.plain_text()),
                b'<' | b'>' if self.peek() == Some(byte) => {
                    self.at += 1;
                    Token::Word(vec![byte, byte])
                }
                byte if is_delimiter(byte) => Token::Word(vec![byte]),
                _ => {
                    self.at -= 1;
                    let word = self.word();
                    let number = std::str::from_utf8(&word).ok().and_then(|word| {
                        let starts = word.starts_with(['+', '-', '.'])
                            || word.starts_with(|c: char| c.is_ascii_digit());
                        starts.then(|| word.parse().ok())?
                    });
                    number.map_or(Token::Word(word), Token::Number)
                }
            });
        }
    }
}

fn code_of(text: &[u16]) -> u32 {
    text.iter()
        .fold(0, |code: u32, byte| code << 8 | u32::from(*byte))
}

fn text(token: Option<Token>) -> Option<Vec<u16>> {
    match token? {
        Token::Text(text) => Some(text),
        _ => None,
    }
}

fn whole(token: Option<Token>) -> Option<u32> {
    match token? {
        Token::Number(number) if number.fract() == 0.0 && number >= 0.0 => Some(number as u32),
        _ => None,
    }
}

impl CMap {
    pub fn identity() -> Self {
        let mut cmap = Self {
            identity: true,
            ..Self::default()
        };
        cmap.ranges[1].push((0, 0xffff));
        cmap
    }

    /// Reads a CMap. A map that needs one of Adobe's own gives nothing,
    /// because the web app has none of them either.
    pub fn parse(data: &[u8]) -> Option<Self> {
        let mut cmap = Self::default();
        let mut lexer = Lexer { data, at: 0 };
        let mut last_name = Vec::new();
        let mut base = None;
        while let Some(token) = lexer.next() {
            match token {
                Token::Name(name) => {
                    if name == b"CMapName"
                        && let Some(Token::Name(own)) = lexer.next()
                    {
                        cmap.name = own;
                    }
                    last_name = name;
                }
                Token::Word(word) => match word.as_slice() {
                    b"endcmap" => break,
                    b"usecmap" => base = Some(last_name.clone()),
                    // A broken part ends there, and the rest still counts.
                    b"begincodespacerange" => _ = cmap.read_code_ranges(&mut lexer),
                    b"beginbfchar" => _ = cmap.read_chars(&mut lexer, true),
                    b"begincidchar" => _ = cmap.read_chars(&mut lexer, false),
                    b"beginbfrange" => _ = cmap.read_text_ranges(&mut lexer),
                    b"begincidrange" => _ = cmap.read_number_ranges(&mut lexer),
                    _ => {}
                },
                _ => {}
            }
        }
        if let Some(base) = base {
            if base != b"Identity-H" && base != b"Identity-V" {
                return None;
            }
            cmap.identity = true;
            if cmap.ranges.iter().all(Vec::is_empty) {
                cmap.ranges[1].push((0, 0xffff));
            }
        }
        Some(if cmap.is_written_out_identity() {
            Self::identity()
        } else {
            cmap
        })
    }

    fn is_written_out_identity(&self) -> bool {
        matches!(self.name.as_slice(), b"Identity-H" | b"Identity-V")
            && self.map.len() == 0x1_0000
            && self
                .map
                .iter()
                .all(|(code, target)| *code <= 0xffff && *target == Target::Number(*code))
    }

    fn read_code_ranges(&mut self, lexer: &mut Lexer) -> Option<()> {
        while let Some(Token::Text(low)) = lexer.next() {
            let high = text(lexer.next())?;
            let range = self.ranges.get_mut(high.len().checked_sub(1)?)?;
            range.push((code_of(&low), code_of(&high)));
        }
        Some(())
    }

    fn insert(&mut self, code: u32, target: Target) -> Option<()> {
        (self.map.len() < MAX_ENTRIES).then(|| self.map.insert(code, target))?;
        Some(())
    }

    fn read_chars(&mut self, lexer: &mut Lexer, to_text: bool) -> Option<()> {
        while let Some(Token::Text(code)) = lexer.next() {
            let target = if to_text {
                Target::Text(text(lexer.next())?)
            } else {
                Target::Number(whole(lexer.next())?)
            };
            self.insert(code_of(&code), target)?;
        }
        Some(())
    }

    fn read_text_ranges(&mut self, lexer: &mut Lexer) -> Option<()> {
        while let Some(Token::Text(low)) = lexer.next() {
            let codes = code_of(&low)..=code_of(&text(lexer.next())?);
            let mut target = match lexer.next()? {
                Token::Text(text) => text,
                Token::Number(number) => vec![number as u16],
                Token::Word(word) if word == b"[" => {
                    self.read_array(lexer, codes)?;
                    continue;
                }
                _ => return None,
            };
            for code in codes {
                self.insert(code, Target::Text(target.clone()))?;
                add_one(&mut target);
            }
        }
        Some(())
    }

    fn read_array(
        &mut self,
        lexer: &mut Lexer,
        mut codes: std::ops::RangeInclusive<u32>,
    ) -> Option<()> {
        loop {
            let target = match lexer.next()? {
                Token::Word(word) if word == b"]" => return Some(()),
                Token::Text(text) => Target::Text(text),
                Token::Number(number) => Target::Number(number as u32),
                _ => continue,
            };
            if let Some(code) = codes.next() {
                self.insert(code, target)?;
            }
        }
    }

    fn read_number_ranges(&mut self, lexer: &mut Lexer) -> Option<()> {
        while let Some(Token::Text(low)) = lexer.next() {
            let codes = code_of(&low)..=code_of(&text(lexer.next())?);
            let first = whole(lexer.next())?;
            for (index, code) in codes.enumerate() {
                self.insert(code, Target::Number(first.wrapping_add(index as u32)))?;
            }
        }
        Some(())
    }

    /// The first code of a string, and how many bytes it takes. Bytes outside
    /// every range count as code zero, one at a time.
    pub fn read_code(&self, bytes: &[u8]) -> (u32, usize) {
        let mut code = 0;
        for (index, ranges) in self.ranges.iter().enumerate() {
            // A string that ends inside a code reads as if zeros follow.
            code = code << 8 | u32::from(bytes.get(index).copied().unwrap_or(0));
            if ranges
                .iter()
                .any(|(low, high)| (*low..=*high).contains(&code))
            {
                return (code, index + 1);
            }
        }
        (0, 1)
    }

    /// The number of the glyph that a code prints, if the map has one.
    pub fn glyph_of(&self, code: u32) -> Option<u32> {
        match self.map.get(&code) {
            Some(Target::Number(number)) => Some(*number),
            Some(Target::Text(text)) => Some(code_of(text)),
            None => (self.identity && code <= 0xffff).then_some(code),
        }
    }

    pub fn is_identity(&self) -> bool {
        self.identity && self.map.is_empty()
    }

    /// The text of each code.
    pub fn texts(&self) -> HashMap<u32, String> {
        let text_of = |target: &Target| match target {
            Target::Number(number) => char::from_u32(*number)
                .map(String::from)
                .unwrap_or_default(),
            Target::Text(text) => utf16_text(text),
        };
        self.map
            .iter()
            .map(|(code, target)| (*code, text_of(target)))
            .collect()
    }
}

/// The next text of a range: its last byte goes up by one.
fn add_one(text: &mut [u16]) {
    let Some((last, rest)) = text.split_last_mut() else {
        return;
    };
    if *last < 0xff {
        *last += 1;
        return;
    }
    *last = 0;
    if let Some(before) = rest.last_mut() {
        *before = before.wrapping_add(1);
    }
}

fn utf16_text(bytes: &[u16]) -> String {
    let mut bytes = bytes.to_vec();
    if bytes.len() % 2 != 0 {
        bytes.insert(0, 0);
    }
    let units: Vec<u32> = bytes
        .chunks(2)
        .map(|pair| u32::from(pair[0] << 8 | pair[1]))
        .collect();
    let mut text = String::new();
    let mut at = 0;
    while let Some(unit) = units.get(at) {
        at += 1;
        if unit & 0xf800 != 0xd800 {
            text.extend(char::from_u32(*unit));
            continue;
        }
        let low = units.get(at).copied().unwrap_or(0);
        at += 1;
        text.extend(char::from_u32(
            ((unit & 0x3ff) << 10) + (low & 0x3ff) + 0x1_0000,
        ));
    }
    text
}
