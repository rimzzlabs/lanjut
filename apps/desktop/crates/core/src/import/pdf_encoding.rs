//! The names of a font's glyphs, and the text that they stand for. The rules
//! are pdf.js's.

use std::collections::{BTreeMap, HashMap};

use hayro_syntax::object::{Array, Dict, Name, Object};
use rustybuzz::ttf_parser;

use super::pdf_font::{MAX_WIDTHS, latin, number, whole};
use super::pdf_tables::TABLES;

const NONSYMBOLIC: i64 = 32;
const SYMBOLIC: i64 = 4;

pub(super) type Texts = HashMap<u32, String>;
pub(super) type Names = BTreeMap<u32, String>;

pub(super) fn encoding_names(encoding: &[&'static str]) -> Names {
    let codes = 0u32..;
    codes
        .zip(encoding)
        .map(|(code, name)| (code, (*name).to_owned()))
        .collect()
}

/// The widths of a font that lists none, from the standard font of its name.
pub(super) fn standard_widths(
    font: &str,
    encoding: &Names,
    differences: &Names,
) -> (HashMap<u32, f64>, f64) {
    let standard = TABLES.widths_of(font);
    let width = |names: &Names, code: u32| {
        let width = standard.by_name.get(names.get(&code)?.as_str())?;
        (*width != 0.0).then_some(*width)
    };
    let widths = (0..256)
        .filter_map(|code| {
            let width = width(differences, code).or_else(|| width(encoding, code))?;
            Some((code, width))
        })
        .collect();
    (widths, standard.every)
}

fn text_of(code: u32) -> String {
    char::from_u32(code).map(String::from).unwrap_or_default()
}

/// The number at the start of a text, as JavaScript's `parseInt(text, 16)`.
fn leading_hex(text: &str) -> Option<u32> {
    let end = text
        .find(|c: char| !c.is_ascii_hexdigit())
        .unwrap_or(text.len());
    u32::from_str_radix(&text[..end], 16).ok()
}

/// The code in the name of a glyph that is only a number, such as "g0041".
/// `None` says that the names count in hexadecimal after all.
fn numbered(name: &str, hex: bool) -> Option<u32> {
    let rest = name.get(1..).unwrap_or("");
    match (name.as_bytes().first(), name.len()) {
        (Some(b'G'), 3) | (Some(b'g'), 5) => Some(leading_hex(rest).unwrap_or(0)),
        (Some(b'C' | b'c'), 3..=4) if hex => Some(leading_hex(rest).unwrap_or(0)),
        (Some(b'C' | b'c'), 3..=4) => {
            let plain = rest
                .bytes()
                .all(|byte| byte.is_ascii_digit() || matches!(byte, b'e' | b'E' | b'.'));
            match rest.parse::<f64>() {
                Ok(code) if plain => Some(if code.fract() == 0.0 { code as u32 } else { 0 }),
                _ if leading_hex(rest).is_some() => None,
                _ => Some(0),
            }
        }
        (Some(b'u'), _) => Some(TABLES.unicode_of(name).unwrap_or(0)),
        _ => Some(0),
    }
}

/// The text of each code, from the names of its glyphs.
pub(super) fn texts_of_names(
    encoding: &[&'static str],
    differences: &Names,
    base: Option<&str>,
    hex: bool,
) -> Texts {
    let mut names = encoding_names(encoding);
    for (code, name) in differences.iter().filter(|(_, name)| *name != ".notdef") {
        names.insert(*code, name.clone());
    }
    let mut texts = Texts::new();
    for (code, name) in names.iter().filter(|(_, name)| !name.is_empty()) {
        if let Some(unicode) = TABLES.known_glyph(name) {
            texts.insert(*code, text_of(unicode));
            continue;
        }
        if matches!(name.as_str(), "f_h" | "f_t" | "T_h") {
            texts.insert(*code, name.replace('_', ""));
            continue;
        }
        let Some(unicode) = numbered(name, hex) else {
            return texts_of_names(encoding, differences, base, true);
        };
        if unicode == 0 || unicode > 0x10_ffff {
            continue;
        }
        let of_base = base
            .filter(|_| unicode == *code)
            .and_then(|base| TABLES.encoding(base).get(*code as usize))
            .and_then(|name| TABLES.known_glyph(name));
        texts.insert(*code, text_of(of_base.unwrap_or(unicode)));
    }
    texts
}

pub(super) struct Encoding {
    /// The encoding that the PDF names, if it is one of the three.
    pub base: Option<&'static str>,
    pub table: &'static str,
    pub differences: Names,
}

pub(super) fn flags_of(descriptor: &Dict) -> i64 {
    let flags = descriptor.get::<Object>("Flags").and_then(number);
    flags.filter(|flags| flags.fract() == 0.0).unwrap_or(0.0) as i64
}

pub(super) fn read_encoding(
    dict: &Dict,
    descriptor: &Dict,
    name: &str,
    kind: &str,
    has_file: bool,
) -> Encoding {
    let mut differences = Names::new();
    let base = match dict.get::<Object>("Encoding") {
        Some(Object::Name(name)) => Some(latin(&name)),
        Some(Object::Dict(encoding)) => {
            let mut code = 0u32;
            let entries = encoding.get::<Array>("Differences");
            let entries = entries.iter().flat_map(|entries| entries.iter::<Object>());
            for entry in entries.take(MAX_WIDTHS) {
                match entry {
                    Object::Name(name) => {
                        differences.insert(code, latin(&name));
                        code = code.wrapping_add(1);
                    }
                    entry => code = whole(entry).unwrap_or(code),
                }
            }
            encoding
                .get::<Name>("BaseEncoding")
                .map(|name| latin(&name))
        }
        _ => None,
    };
    let is_symbols = TABLES.symbols.contains(name);
    let base = match base.as_deref() {
        _ if is_symbols && !has_file => None,
        Some("WinAnsiEncoding") => Some("win-ansi"),
        Some("MacRomanEncoding") => Some("mac-roman"),
        Some("MacExpertEncoding") => Some("mac-expert"),
        _ => None,
    };
    let flags = if descriptor.contains_key("Flags") {
        flags_of(descriptor)
    } else if descriptor.contains_key("FontName") {
        0
    } else {
        // With no descriptor, the name of the font says it.
        let family = name.split('-').next().unwrap_or("");
        let is_symbols = TABLES.symbols.contains(family);
        if is_symbols { SYMBOLIC } else { NONSYMBOLIC }
    };
    let is_nonsymbolic = flags & NONSYMBOLIC != 0;
    let is_true_type = kind == "TrueType";
    let is_symbolic =
        flags & SYMBOLIC != 0 && !(is_true_type && is_nonsymbolic && !differences.is_empty());
    let lower = name.to_ascii_lowercase();
    let table = match base {
        Some(base) => base,
        None if is_symbolic || is_symbols => match () {
            () if has_file => "mac-roman",
            () if lower.contains("symbol") => "symbol",
            () if lower.contains("dingbats") => "dingbats",
            () if lower.contains("wingdings") => "win-ansi",
            () => "mac-roman",
        },
        None if is_true_type && !is_nonsymbolic => "win-ansi",
        None => "standard",
    };
    Encoding {
        base,
        table,
        differences,
    }
}

/// The names of the glyphs that the font file itself gives to the codes.
fn built_in_names(file: &[u8]) -> Names {
    if file.starts_with(b"%!") || file.starts_with(&[0x80, 0x01]) {
        return type1_names(file);
    }
    let is_cff = file.len() > 4 && file[0] == 1 && (1..=4).contains(&file[3]);
    let Some(cff) = is_cff
        .then(|| ttf_parser::cff::Table::parse(file))
        .flatten()
    else {
        return Names::new();
    };
    (0..=255u8)
        .filter_map(|code| {
            let glyph = cff.glyph_index(code).filter(|glyph| glyph.0 != 0)?;
            Some((code.into(), cff.glyph_name(glyph)?.to_owned()))
        })
        .collect()
}

/// The encoding in the clear part of a Type 1 font: "dup 65 /A put".
fn type1_names(file: &[u8]) -> Names {
    let clear = file
        .windows(5)
        .position(|window| window == b"eexec")
        .map_or(file, |end| &file[..end]);
    let clear = latin(clear).replace('/', " /");
    let mut words = clear.split_ascii_whitespace();
    if words.by_ref().find(|word| *word == "/Encoding").is_none() {
        return Names::new();
    }
    let size = words.next().unwrap_or("");
    if size == "StandardEncoding" {
        return encoding_names(TABLES.encoding("standard"));
    }
    if size.is_empty() || !size.bytes().all(|byte| byte.is_ascii_digit()) {
        return Names::new();
    }
    let mut names = Names::new();
    while let Some(word) = words.find(|word| matches!(*word, "dup" | "def" | "readonly")) {
        if word != "dup" {
            break;
        }
        let code = words.next().and_then(|code| code.parse().ok());
        let name = words.next().and_then(|name| name.strip_prefix('/'));
        if let (Some(code), Some(name)) = (code, name) {
            names.insert(code, name.to_owned());
        }
    }
    names
}

/// Adds the text that only the font file knows, where the PDF gives none.
pub(super) fn add_built_in(
    texts: &mut Texts,
    file: &[u8],
    encoding: &Encoding,
    named: bool,
    flags: i64,
) {
    let is_free = |code: &u32| {
        !named || (encoding.base.is_none() && !encoding.differences.contains_key(code))
    };
    for (code, name) in built_in_names(file) {
        if let Some(unicode) = TABLES.unicode_of(&name).filter(|_| is_free(&code)) {
            texts.insert(code, text_of(unicode));
        }
    }
    let is_true_type = file.starts_with(&[0, 1, 0, 0]) || file.starts_with(b"true");
    if !is_true_type || named || flags & SYMBOLIC == 0 || encoding.table == "win-ansi" {
        return;
    }
    let names = ttf_parser::RawFace::parse(file, 0)
        .ok()
        .and_then(|face| face.table(ttf_parser::Tag::from_bytes(b"name")))
        .filter(|table| table.starts_with(&[0, 0]))
        .and_then(ttf_parser::name::Table::parse);
    // Only names of the old Mac kind and of the English Windows kind count.
    let is_windows: Vec<bool> = names
        .iter()
        .flat_map(|table| table.names)
        .filter_map(
            |name| match (name.platform_id, name.encoding_id, name.language_id) {
                (ttf_parser::PlatformId::Macintosh, 0, 0) => Some(false),
                (ttf_parser::PlatformId::Windows, 1, 0x409) => Some(true),
                _ => None,
            },
        )
        .collect();
    if !is_windows.is_empty() && !is_windows.contains(&false) {
        texts.extend(texts_of_names(
            TABLES.encoding("win-ansi"),
            &Names::new(),
            None,
            false,
        ));
    }
}
