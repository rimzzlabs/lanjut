//! The font tables that pdf.js reads text with: encodings, the names of
//! glyphs, and the widths of the standard fonts.

use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;

/// The glyph names of the 256 codes. A code without a glyph has an empty one.
pub(super) type Encoding = Vec<&'static str>;

#[derive(Default)]
pub(super) struct Widths {
    /// The one width of a monospaced font, or zero.
    pub every: f64,
    pub by_name: HashMap<&'static str, f64>,
}

#[derive(Default)]
pub(super) struct Tables {
    encodings: HashMap<&'static str, Encoding>,
    glyphs: HashMap<&'static str, u32>,
    widths: HashMap<&'static str, Widths>,
    /// A font that is a copy of a standard one, by its name.
    aliases: HashMap<&'static str, &'static str>,
    serif: HashSet<&'static str>,
    /// Other names that name a font for sure, such as Calibri.
    known: HashSet<&'static str>,
    pub symbols: HashSet<&'static str>,
    pub bidi_base: Vec<&'static str>,
    pub bidi_arabic: Vec<&'static str>,
}

pub(super) static TABLES: LazyLock<Tables> = LazyLock::new(|| {
    let mut tables = Tables::default();
    for line in include_str!("../../assets/pdf-fonts.txt").lines().skip(1) {
        tables.read(line);
    }
    tables
});

fn names(text: &'static str) -> Vec<&'static str> {
    text.split(' ')
        .map(|name| if name == "-" { "" } else { name })
        .collect()
}

fn pairs(text: &'static str) -> impl Iterator<Item = (&'static str, &'static str)> {
    text.split(' ').filter_map(|pair| pair.rsplit_once(':'))
}

impl Tables {
    fn read(&mut self, line: &'static str) {
        if let Some(serif) = line.strip_prefix("serif|") {
            self.serif = serif.split('|').collect();
            return;
        }
        if let Some(known) = line.strip_prefix("known|") {
            self.known = known.split('|').collect();
            return;
        }
        let Some((kind, rest)) = line.split_once(' ') else {
            return;
        };
        let (name, values) = rest.split_once(' ').unwrap_or((rest, ""));
        match (kind, name) {
            ("encoding", _) => {
                self.encodings.insert(name, names(values));
            }
            ("widths", _) => {
                let mut widths = Widths::default();
                for (glyph, width) in pairs(values) {
                    let width = width.parse().unwrap_or(0.0);
                    if glyph == "*" {
                        widths.every = width;
                    } else {
                        widths.by_name.insert(glyph, width);
                    }
                }
                self.widths.insert(name, widths);
            }
            ("same", _) => {
                self.aliases.insert(name, values);
            }
            ("glyphs", _) => {
                self.glyphs = pairs(rest)
                    .filter_map(|(name, code)| Some((name, u32::from_str_radix(code, 16).ok()?)))
                    .collect();
            }
            ("aliases", _) => {
                for (alias, font) in pairs(rest) {
                    self.aliases.entry(alias).or_insert(font);
                }
            }
            ("symbols", _) => self.symbols = rest.split(' ').collect(),
            ("bidi", "base") => self.bidi_base = names(values),
            ("bidi", _) => self.bidi_arabic = names(values),
            _ => {}
        }
    }

    pub fn encoding(&self, name: &str) -> &Encoding {
        static NONE: Encoding = Vec::new();
        self.encodings.get(name).unwrap_or(&NONE)
    }

    /// The character of a glyph's name, `uniXXXX` and `uXXXX` included.
    pub fn unicode_of(&self, name: &str) -> Option<u32> {
        if let Some(code) = self.glyphs.get(name) {
            return Some(*code);
        }
        let digits = match name.strip_prefix("uni") {
            Some(digits) if name.len() == 7 => digits,
            _ if (5..=7).contains(&name.len()) => name.strip_prefix('u')?,
            _ => return None,
        };
        let is_hex = |byte: u8| matches!(byte, b'0'..=b'9' | b'A'..=b'F');
        digits
            .bytes()
            .all(is_hex)
            .then(|| u32::from_str_radix(digits, 16).ok())?
    }

    pub fn known_glyph(&self, name: &str) -> Option<u32> {
        self.glyphs.get(name).copied()
    }

    pub fn is_known_font(&self, font: &str) -> bool {
        let name = normalize_name(font);
        let name = name.as_str();
        let is_listed = [&self.known, &self.serif, &self.symbols]
            .into_iter()
            .any(|list| list.contains(name));
        is_listed || self.aliases.contains_key(name)
    }

    fn is_serif(&self, font: &str) -> bool {
        let family = font.split('-').next().unwrap_or("");
        self.serif.contains(family) || family.to_ascii_lowercase().contains("serif")
    }

    /// The widths that a font without its own prints with: the ones of the
    /// standard font of its name, or else of Times or Helvetica.
    pub fn widths_of(&self, font: &str) -> &Widths {
        static NONE: LazyLock<Widths> = LazyLock::new(Widths::default);
        let mut name = normalize_name(font);
        // An alias can name a font that itself has the widths of another one.
        for _ in 0..3 {
            if let Some(widths) = self.widths.get(name.as_str()) {
                return widths;
            }
            match self.aliases.get(name.as_str()) {
                Some(next) => name = (*next).into(),
                None => break,
            }
        }
        let other = if self.is_serif(font) {
            "Times-Roman"
        } else {
            "Helvetica"
        };
        self.widths.get(other).unwrap_or(&NONE)
    }
}

pub(super) fn normalize_name(name: &str) -> String {
    name.replace([',', '_'], "-")
        .replace(crate::text::is_js_space, "")
}
