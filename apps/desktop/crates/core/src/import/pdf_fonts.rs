//! The fonts of a document, and which of them are one and the same.

use std::collections::HashMap;

use hayro_syntax::object::{Array, Dict, ObjRef, Object};

use super::pdf_font::Font;
use super::pdf_stream::Reads;

/// The fonts of a document, each read once.
#[derive(Default)]
pub(super) struct Fonts {
    fonts: Vec<Font>,
    by_ref: HashMap<ObjRef, usize>,
    /// Two font objects with the same parts are one font.
    by_parts: HashMap<Vec<u8>, usize>,
}

/// What makes two fonts the same: their descriptor and everything that a
/// code's text and width come from.
fn parts_of(own: &Dict) -> Option<Vec<u8>> {
    let descendants = own.get::<Array>("DescendantFonts");
    let dict = descendants
        .and_then(|fonts| fonts.iter::<Dict>().next())
        .unwrap_or_else(|| own.clone());
    let descriptor = dict.get::<Dict>("FontDescriptor")?;
    let place = match dict.get_ref("FontDescriptor") {
        Some(place) => place.to_string(),
        None => format!("{:p}", descriptor.data().as_ptr()),
    };
    let mut parts = place.into_bytes();
    let mut add = |dict: &Dict, key: &str| {
        parts.push(b'|');
        parts.extend_from_slice(key.as_bytes());
        if let Some(place) = dict.get_ref(key).filter(|_| key == "Encoding") {
            parts.extend_from_slice(place.to_string().as_bytes());
            return;
        }
        match dict.get::<Object>(key) {
            Some(Object::Name(name)) => parts.extend_from_slice(&name),
            Some(Object::Array(array)) => parts.extend_from_slice(array.data()),
            Some(Object::Dict(dict)) => parts.extend_from_slice(dict.data()),
            Some(Object::Stream(stream)) => parts.extend_from_slice(&stream.raw_data()),
            Some(Object::Number(number)) => {
                parts.extend_from_slice(number.as_f64().to_string().as_bytes());
            }
            _ => {}
        }
    };
    add(own, "Encoding");
    for key in [
        "FirstChar",
        "LastChar",
        "Widths",
        "W",
        "ToUnicode",
        "CIDToGIDMap",
    ] {
        add(if dict.contains_key(key) { &dict } else { own }, key);
    }
    Some(parts)
}

impl Fonts {
    pub fn get(&self, font: usize) -> Option<&Font> {
        self.fonts.get(font)
    }

    pub fn get_mut(&mut self, font: usize) -> &mut Font {
        &mut self.fonts[font]
    }

    pub fn load(&mut self, fonts: &Dict, name: &[u8], reads: &mut Reads) -> usize {
        self.find(fonts.get_ref(name), fonts.get(name), reads)
    }

    pub fn find(&mut self, place: Option<ObjRef>, dict: Option<Dict>, reads: &mut Reads) -> usize {
        if let Some(font) = place.and_then(|place| self.by_ref.get(&place)) {
            return *font;
        }
        let id = self.fonts.len();
        let parts = match &dict {
            Some(dict) => parts_of(dict),
            None => Some(Vec::new()),
        };
        let font = match parts.as_ref().and_then(|parts| self.by_parts.get(parts)) {
            Some(font) => *font,
            None => {
                self.fonts.push(match &dict {
                    Some(dict) => Font::read(dict, reads),
                    None => Font::stand_in(),
                });
                id
            }
        };
        if let Some(parts) = parts {
            self.by_parts.insert(parts, font);
        }
        if let Some(place) = place {
            self.by_ref.insert(place, font);
        }
        font
    }
}
