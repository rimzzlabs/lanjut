//! A font of a PDF, as far as its text needs it: how a string splits into
//! codes, and the text and the width of each one. The rules are pdf.js's.

use std::collections::HashMap;

use hayro_syntax::content::UntypedIter;
use hayro_syntax::object::{Array, Dict, Name, Object, Stream};

use super::pdf_cmap::CMap;
use super::pdf_encoding::{
    Names, Texts, add_built_in, encoding_names, flags_of, read_encoding, standard_widths,
    texts_of_names,
};
use super::pdf_stream::Reads;
use super::pdf_tables::{TABLES, normalize_name};

/// The most widths that one font can list, so a range cannot fill the memory.
pub(super) const MAX_WIDTHS: usize = 0x2_0000;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Kind {
    Ink,
    Space,
    /// A mark that sits on the letter before it.
    Accent,
    /// A character with no shape at all, such as a soft hyphen.
    Format,
}

#[derive(Clone, Debug)]
pub(super) struct Glyph {
    pub code: u32,
    pub text: String,
    pub width: f64,
    pub kind: Kind,
}

/// The codes of a font that has no text of its own for them.
#[derive(Clone, Debug)]
enum Unicode {
    Identity,
    Map(Texts),
}

#[derive(Debug, Default)]
pub(super) struct Font {
    /// No name means that the font cannot be read, and prints no text.
    pub name: Option<String>,
    /// How the widths scale to the size of the text.
    pub scale: f64,
    /// How tall a glyph of a drawn (Type 3) font is, where pdf.js counts it.
    pub drawn_height: Option<f64>,
    /// That height comes from the glyphs, because the font's own box is wrong.
    pub is_measured: bool,
    cmap: Option<CMap>,
    widths: HashMap<u32, f64>,
    default_width: f64,
    unicode: Option<Unicode>,
    /// The codes that a missing font prints as a space.
    blanks: Vec<u32>,
    glyphs: HashMap<u32, Glyph>,
}

fn name_of(object: Option<Object>) -> Option<String> {
    match object? {
        Object::Name(name) => Some(latin(&name)),
        Object::String(text) => Some(latin(text.as_bytes())),
        _ => None,
    }
}

pub(super) fn latin(bytes: &[u8]) -> String {
    bytes.iter().copied().map(char::from).collect()
}

pub(super) fn number(object: Object) -> Option<f64> {
    match object {
        Object::Number(number) => Some(number.as_f64()),
        _ => None,
    }
}

pub(super) fn whole(object: Object) -> Option<u32> {
    number(object)
        .filter(|number| number.fract() == 0.0 && *number >= 0.0)
        .map(|number| number as u32)
}

pub(super) fn numbers(array: Option<Array>) -> Vec<f64> {
    let Some(array) = array else {
        return Vec::new();
    };
    array.iter::<Object>().take(64).filter_map(number).collect()
}

/// A box as left, bottom, right, and top.
pub(super) fn upright([x1, y1, x2, y2]: [f64; 4]) -> [f64; 4] {
    [x1.min(x2), y1.min(y2), x1.max(x2), y1.max(y2)]
}

fn kind_of(text: &str) -> Kind {
    use unicode_normalization::char::is_combining_mark;
    static FORMAT: std::sync::LazyLock<regex::Regex> =
        std::sync::LazyLock::new(|| regex::Regex::new(r"\p{Cf}$").expect("a fixed pattern"));
    static ACCENT: std::sync::LazyLock<regex::Regex> =
        std::sync::LazyLock::new(|| regex::Regex::new(r"\p{Mn}").expect("a fixed pattern"));
    if text.starts_with(crate::text::is_js_space) {
        Kind::Space
    } else if text.is_ascii() {
        Kind::Ink
    } else if text.contains(is_combining_mark) && ACCENT.is_match(text) {
        Kind::Accent
    } else if FORMAT.is_match(text) {
        Kind::Format
    } else {
        Kind::Ink
    }
}

impl Font {
    pub fn read(dict: &Dict, reads: &mut Reads) -> Self {
        Reader { reads }.read(dict).unwrap_or_default()
    }

    /// The font that stands in for one that the page does not have.
    pub fn stand_in() -> Self {
        let encoding = TABLES.encoding("win-ansi");
        let names = encoding_names(encoding);
        let (widths, default_width) = standard_widths("Helvetica", &names, &Names::new());
        Self {
            name: Some("Helvetica".into()),
            scale: 0.001,
            widths,
            default_width,
            unicode: Some(Unicode::Map(texts_of_names(
                encoding,
                &Names::new(),
                None,
                false,
            ))),
            ..Self::default()
        }
    }

    pub fn glyphs(&mut self, bytes: &[u8]) -> Vec<Glyph> {
        if self.name.is_none() {
            return Vec::new();
        }
        let mut glyphs = Vec::with_capacity(bytes.len());
        let mut at = 0;
        while at < bytes.len() {
            let (code, length) = match &self.cmap {
                Some(cmap) => cmap.read_code(&bytes[at..]),
                None => (bytes[at].into(), 1),
            };
            at += length;
            glyphs.push(self.glyph(code));
        }
        glyphs
    }

    fn glyph(&mut self, code: u32) -> Glyph {
        if let Some(glyph) = self.glyphs.get(&code) {
            return glyph.clone();
        }
        let width_code = self.cmap.as_ref().and_then(|cmap| cmap.glyph_of(code));
        let width = self.widths.get(&width_code.unwrap_or(code)).copied();
        let mut width = width.unwrap_or(self.default_width);
        let own = match &self.unicode {
            Some(Unicode::Map(texts)) => texts.get(&code).filter(|text| !text.is_empty()),
            _ => None,
        };
        let mut text = own
            .cloned()
            .unwrap_or_else(|| String::from_utf16_lossy(&[code as u16]));
        if self.blanks.contains(&code) {
            text = " ".into();
            if width == 0.0 {
                // A space, a minus sign, or the narrowest letters.
                let like_space = [0x20, 0x2212, 0x31, 0x69, 0x49]
                    .into_iter()
                    .filter_map(|code| self.widths.get(&code).copied())
                    .find(|width| *width != 0.0);
                width = like_space.unwrap_or(self.default_width);
            }
        }
        let glyph = Glyph {
            code,
            kind: kind_of(&text),
            text,
            width,
        };
        self.glyphs.insert(code, glyph.clone());
        glyph
    }
}

struct Reader<'r> {
    reads: &'r mut Reads,
}

impl Reader<'_> {
    /// Reads a font. Nothing means that pdf.js gives up on it too.
    fn read(&mut self, own: &Dict) -> Option<Font> {
        let mut kind = latin(&own.get::<Name>("Subtype")?);
        let mut dict = own.clone();
        let mut composite = false;
        if kind == "Type0" {
            dict = match own.get::<Object>("DescendantFonts")? {
                Object::Array(fonts) => fonts.iter::<Dict>().next()?,
                Object::Dict(font) => font,
                _ => return None,
            };
            kind = latin(&dict.get::<Name>("Subtype")?);
            composite = true;
        }
        let descriptor = dict.get::<Dict>("FontDescriptor");
        // pdf.js reads a composite font with no descriptor as a simple one.
        composite &= descriptor.is_some();
        let name = font_name(&dict, descriptor.as_ref(), &kind)?;
        let is_drawn = kind == "Type3";
        if is_drawn {
            dict.get::<Dict>("CharProcs")?;
        }
        let is_described = descriptor.is_some();
        let descriptor = descriptor.unwrap_or_default();
        let to_unicode = dict.get::<Object>("ToUnicode");
        let to_unicode = self.unicode_of(to_unicode.or_else(|| own.get("ToUnicode")));
        let mut font = Font {
            scale: 0.001,
            ..Font::default()
        };
        if composite {
            font.cmap = Some(match own.get::<Object>("Encoding")? {
                Object::Name(name) if matches!(&*name, b"Identity-H" | b"Identity-V") => {
                    CMap::identity()
                }
                Object::Stream(stream) => CMap::parse(&self.reads.decode(&stream)?)?,
                _ => return None,
            });
            font.unicode = Some(match to_unicode {
                Some(unicode) => unicode,
                // The web app has none of Adobe's tables for these.
                None if is_adobe_collection(&dict) => return None,
                None => Unicode::Identity,
            });
            (font.widths, font.default_width) = composite_widths(&dict);
            font.name = Some(name);
            return Some(font);
        }

        let file = ["FontFile", "FontFile2", "FontFile3"]
            .into_iter()
            .find_map(|key| descriptor.get::<Stream>(key))
            .and_then(|file| self.reads.decode(&file))
            .filter(|file| !file.is_empty() && !is_drawn);
        let encoding = read_encoding(&dict, &descriptor, &name, &kind, file.is_some());
        let table = TABLES.encoding(encoding.table);
        let names = encoding_names(table);
        (font.widths, font.default_width) = match dict.get::<Object>("Widths") {
            Some(Object::Array(widths)) => {
                let first = dict.get::<Object>("FirstChar").and_then(whole).unwrap_or(0);
                let missing = if is_described || is_drawn {
                    descriptor.get::<Object>("MissingWidth").and_then(number)
                } else {
                    Some(TABLES.widths_of(&name).every)
                };
                let widths = (first..=u32::MAX)
                    .zip(widths.iter::<Object>().take(MAX_WIDTHS))
                    .filter_map(|(code, width)| Some((code, number(width)?)))
                    .collect();
                (widths, missing.unwrap_or(0.0))
            }
            _ => match name_of(dict.get("BaseFont")) {
                Some(base) => standard_widths(&base, &names, &encoding.differences),
                None => (HashMap::new(), 0.0),
            },
        };
        let named = texts_of_names(table, &encoding.differences, encoding.base, false);
        let has_encoding = encoding.base.is_some() || !encoding.differences.is_empty();
        font.unicode = Some(match to_unicode {
            Some(Unicode::Map(mut texts)) => {
                if has_encoding {
                    for (code, text) in named {
                        texts.entry(code).or_insert(text);
                    }
                }
                Unicode::Map(texts)
            }
            Some(Unicode::Identity) => Unicode::Identity,
            None => {
                let mut texts = named;
                if let Some(file) = &file {
                    let flags = flags_of(&descriptor);
                    add_built_in(&mut texts, file, &encoding, has_encoding, flags);
                }
                Unicode::Map(texts)
            }
        });
        if is_drawn {
            let matrix = numbers(dict.get("FontMatrix"));
            let is_plain = matrix == [0.001, 0.0, 0.0, 0.001, 0.0, 0.0];
            if matrix.len() == 6 && !is_plain {
                font.scale = matrix[0];
                let own = numbers(descriptor.get("FontBBox").or_else(|| dict.get("FontBBox")));
                let own = own.try_into().map_or([0.0; 4], upright);
                let drawn = self.drawn_box(&dict, (own[2] - own[0]).hypot(own[3] - own[1]));
                let sides = drawn.unwrap_or(own);
                font.is_measured = drawn.is_some();
                font.drawn_height = Some(sides[3] - sides[1])
                    .filter(|height| *height > 0.0)
                    .map(|height| height * matrix[3]);
            }
        } else if file.is_none() && kind == "Type1" {
            let is_blank = |code: &u32| {
                let own = encoding
                    .differences
                    .get(code)
                    .filter(|name| !name.is_empty());
                own.or_else(|| names.get(code))
                    .is_some_and(String::is_empty)
            };
            font.blanks = (0..256).filter(is_blank).collect();
        }
        font.name = Some(name);
        Some(font)
    }

    /// The box around the glyphs of a drawn font, where the font's own box is
    /// empty or far too small. Only a glyph that states its box counts.
    fn drawn_box(&mut self, dict: &Dict, own_size: f64) -> Option<[f64; 4]> {
        let mut union: Option<[f64; 4]> = None;
        let glyphs = dict.get::<Dict>("CharProcs")?;
        for name in glyphs.keys().take(256) {
            let Some(glyph) = glyphs.get::<Stream>(&*name) else {
                continue;
            };
            let Some(content) = self.reads.decode(&glyph) else {
                continue;
            };
            let mut operations = UntypedIter::new(&content);
            let Some(first) = operations.next().filter(|first| **first.operator == *b"d1") else {
                continue;
            };
            let sides: Vec<f64> = first.operands().cloned().filter_map(number).collect();
            let Some(sides) = sides.get(2..6).and_then(|sides| sides.try_into().ok()) else {
                continue;
            };
            let [left, bottom, right, top] = upright(sides);
            let size = (right - left).hypot(top - bottom);
            let is_flat = left == right || bottom == top;
            if is_flat || (own_size != 0.0 && (size / own_size + 0.5).floor() < 10.0) {
                continue;
            }
            let all = union.unwrap_or([left, bottom, right, top]);
            union = Some([
                all[0].min(left),
                all[1].min(bottom),
                all[2].max(right),
                all[3].max(top),
            ]);
        }
        union
    }

    /// The text that the PDF gives for each code. An empty map counts as none.
    fn unicode_of(&mut self, object: Option<Object>) -> Option<Unicode> {
        match object? {
            Object::Name(name) => {
                matches!(&*name, b"Identity-H" | b"Identity-V").then_some(Unicode::Identity)
            }
            Object::Stream(stream) => {
                let cmap = CMap::parse(&self.reads.decode(&stream)?)?;
                if cmap.is_identity() {
                    return Some(Unicode::Identity);
                }
                let texts = cmap.texts();
                (!texts.is_empty()).then_some(Unicode::Map(texts))
            }
            _ => None,
        }
    }
}

fn font_name(dict: &Dict, descriptor: Option<&Dict>, kind: &str) -> Option<String> {
    let base = name_of(dict.get("BaseFont"));
    let Some(descriptor) = descriptor else {
        return if kind == "Type3" {
            Some("Type3".into())
        } else {
            base.map(|base| normalize_name(&base))
        };
    };
    let own = name_of(descriptor.get("FontName"));
    if kind == "Type3" {
        return own.or(Some("Type3".into()));
    }
    match (own, base) {
        (Some(own), Some(base))
            if base.starts_with(&own)
                || (!TABLES.is_known_font(&own) && TABLES.is_known_font(&base)) =>
        {
            Some(base)
        }
        (own, base) => own.or(base),
    }
}

fn is_adobe_collection(dict: &Dict) -> bool {
    let Some(info) = dict.get::<Dict>("CIDSystemInfo") else {
        return false;
    };
    let ordering = name_of(info.get("Ordering")).unwrap_or_default();
    name_of(info.get("Registry")).as_deref() == Some("Adobe")
        && matches!(ordering.as_str(), "GB1" | "CNS1" | "Japan1" | "Korea1")
}

fn composite_widths(dict: &Dict) -> (HashMap<u32, f64>, f64) {
    let default = dict.get::<Object>("DW").and_then(number);
    let default = default.map_or(1000.0, f64::ceil);
    let mut widths = HashMap::new();
    let Some(Object::Array(entries)) = dict.get::<Object>("W") else {
        return (widths, default);
    };
    let mut entries = entries.iter::<Object>();
    while let Some(first) = entries.next().and_then(whole) {
        match entries.next() {
            Some(Object::Array(list)) => {
                for (code, width) in (first..=u32::MAX).zip(list.iter::<Object>().take(MAX_WIDTHS))
                {
                    if let Some(width) = number(width) {
                        widths.insert(code, width);
                    }
                }
            }
            Some(last) => {
                let Some(last) = whole(last) else {
                    break;
                };
                if let Some(width) = entries.next().and_then(number) {
                    let codes = (first..=last).take(MAX_WIDTHS);
                    widths.extend(codes.map(|code| (code, width)));
                }
            }
            None => break,
        }
        if widths.len() > MAX_WIDTHS {
            break;
        }
    }
    (widths, default)
}
