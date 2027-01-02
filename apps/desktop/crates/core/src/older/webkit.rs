//! Reads a value that WebKit stored in IndexedDB. WebKitGTK and the web view of
//! macOS write the same form. Its description is in WebKit, in
//! `Source/JavaScriptCore/runtime/StructuredCloneTags.h`.
//!
//! Only the kinds that JSON has are read. The older Lanjut stored no other.

use serde_json::{Map, Number, Value};

const END: u32 = 0xffff_ffff;
const KNOWN_STRING: u32 = 0xffff_fffe;
const NAMED_PARTS: u32 = 0xffff_fffd;
/// In the length of a string with one byte for each character.
const NARROW: u32 = 0x8000_0000;
/// The form of each newer version can be another one.
const NEWEST: u32 = 17;
/// A document is never this deep.
const DEEPEST: usize = 256;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stop {
    /// An object that is in the value twice. It needs a copy of each object.
    Again,
    Unknown,
}

struct Reader<'a> {
    bytes: &'a [u8],
    strings: Vec<String>,
    /// The objects in the order of their start, and nothing for one that is not
    /// complete yet. Empty when `keeps` is false.
    objects: Vec<Option<Value>>,
    keeps: bool,
    /// An array has an end mark of its own before the one of its named parts.
    two_ends: bool,
}

/// The place of an item in a list takes as few bytes as the list needs.
fn at(reader: &mut Reader, length: usize) -> Result<usize, Stop> {
    Ok(match length {
        0..=0xff => usize::from(reader.take::<1>()?[0]),
        0x100..=0xffff => usize::from(u16::from_le_bytes(reader.take()?)),
        _ => reader.number()? as usize,
    })
}

impl Reader<'_> {
    fn part(&mut self, length: usize) -> Result<&[u8], Stop> {
        let (part, rest) = self.bytes.split_at_checked(length).ok_or(Stop::Unknown)?;
        self.bytes = rest;
        Ok(part)
    }

    fn take<const N: usize>(&mut self) -> Result<[u8; N], Stop> {
        self.part(N)?.try_into().map_err(|_| Stop::Unknown)
    }

    fn number(&mut self) -> Result<u32, Stop> {
        Ok(u32::from_le_bytes(self.take()?))
    }

    /// A text, or nothing at the end mark of an object.
    fn string(&mut self) -> Result<Option<String>, Stop> {
        let length = self.number()?;
        if length == END {
            return Ok(None);
        }
        if length == KNOWN_STRING {
            let known = at(self, self.strings.len())?;
            return self
                .strings
                .get(known)
                .cloned()
                .map(Some)
                .ok_or(Stop::Unknown);
        }
        let count = (length & !NARROW) as usize;
        let text = if length & NARROW == 0 {
            let bytes = self.part(count.checked_mul(2).ok_or(Stop::Unknown)?)?;
            utf16(bytes)
        } else {
            self.part(count)?.iter().copied().map(char::from).collect()
        };
        self.strings.push(text.clone());
        Ok(Some(text))
    }

    fn start(&mut self) -> usize {
        if self.keeps {
            self.objects.push(None);
        }
        self.objects.len().wrapping_sub(1)
    }

    fn finish(&mut self, place: usize, value: Value) -> Value {
        if let Some(object) = self.objects.get_mut(place) {
            *object = Some(value.clone());
        }
        value
    }

    /// The named parts of an object, up to its end mark.
    fn parts(&mut self, depth: usize) -> Result<Map<String, Value>, Stop> {
        let mut parts = Map::new();
        while let Some(name) = self.string()? {
            // JSON has no `undefined`, and a document without the part is the same.
            if let Some(value) = self.value(depth)? {
                parts.insert(name, value);
            }
        }
        Ok(parts)
    }

    fn array(&mut self, depth: usize) -> Result<Value, Stop> {
        let place = self.start();
        let length = self.number()? as usize;
        let mut items = Vec::new();
        let named = loop {
            let index = self.number()?;
            if index == END {
                break self.two_ends && self.number()? == NAMED_PARTS;
            }
            if index == NAMED_PARTS {
                break true;
            }
            let index = index as usize;
            // Each item takes at least one byte, so a wrong length ends soon.
            if index < items.len() || index >= length || index - items.len() > self.bytes.len() {
                return Err(Stop::Unknown);
            }
            items.resize(index, Value::Null);
            items.push(self.value(depth)?.unwrap_or_default());
        };
        if named {
            self.parts(depth)?;
        }
        Ok(self.finish(place, items.into()))
    }

    fn value(&mut self, depth: usize) -> Result<Option<Value>, Stop> {
        let depth = depth.checked_sub(1).ok_or(Stop::Unknown)?;
        Ok(Some(match self.take::<1>()?[0] {
            1 => self.array(depth)?,
            2 => {
                let place = self.start();
                let parts = self.parts(depth)?;
                self.finish(place, parts.into())
            }
            3 => return Ok(None),
            4 => Value::Null,
            5 => i32::from_le_bytes(self.take()?).into(),
            6 => 0.into(),
            7 => 1.into(),
            8 => false.into(),
            9 => true.into(),
            10 => number(f64::from_le_bytes(self.take()?)),
            16 => self.string()?.ok_or(Stop::Unknown)?.into(),
            17 => "".into(),
            19 if self.keeps => {
                let known = at(self, self.objects.len())?;
                let object = self.objects.get(known).cloned().flatten();
                object.ok_or(Stop::Unknown)?
            }
            19 => return Err(Stop::Again),
            _ => return Err(Stop::Unknown),
        }))
    }
}

/// A number as JSON writes it in JavaScript, where 1 and 1.0 are the same.
fn number(value: f64) -> Value {
    const WHOLE: f64 = 9_007_199_254_740_992.0;
    if value.fract() == 0.0 && value.abs() < WHOLE {
        #[allow(clippy::cast_possible_truncation)] // It is whole, and it fits.
        return (value as i64).into();
    }
    Number::from_f64(value).map_or(Value::Null, Value::Number)
}

/// A text with two bytes for each unit.
pub fn utf16(bytes: &[u8]) -> String {
    let (units, _) = bytes.as_chunks::<2>();
    let units = units.iter().copied().map(u16::from_le_bytes);
    char::decode_utf16(units)
        .map(|unit| unit.unwrap_or(char::REPLACEMENT_CHARACTER))
        .collect()
}

fn read(bytes: &[u8], two_ends: bool, keeps: bool) -> Result<Value, Stop> {
    let mut reader = Reader {
        bytes,
        strings: Vec::new(),
        objects: Vec::new(),
        keeps,
        two_ends,
    };
    let value = reader.value(DEEPEST)?.ok_or(Stop::Unknown)?;
    if reader.bytes.is_empty() {
        Ok(value)
    } else {
        Err(Stop::Unknown)
    }
}

/// The value as JSON, or nothing when a part of it has another kind.
pub fn value(stored: &[u8]) -> Option<Value> {
    let (version, bytes) = stored.split_first_chunk::<4>()?;
    let version = u32::from_le_bytes(*version);
    let (major, minor) = (version & 0x00ff_ffff, version >> 24);
    if major > NEWEST {
        return None;
    }
    let read_all = |two_ends| match read(bytes, two_ends, false) {
        Err(Stop::Again) => read(bytes, two_ends, true),
        other => other,
    };
    let two_ends = major >= 15 || (major, minor) == (12, 1);
    // The form of an array changed in 12 and in 14 before their numbers did, so
    // WebKit tries such a value again too.
    let mut value = read_all(two_ends);
    if value.is_err() && matches!((major, minor), (12 | 14, 0)) {
        value = read_all(true);
    }
    value.ok()
}

/// The title of a document that has a part of another kind after it.
pub fn title(stored: &[u8]) -> Option<String> {
    let (version, bytes) = stored.split_first_chunk::<4>()?;
    let mut reader = Reader {
        bytes: bytes.strip_prefix(&[2])?,
        strings: Vec::new(),
        objects: Vec::new(),
        keeps: false,
        two_ends: u32::from_le_bytes(*version) & 0x00ff_ffff >= 15,
    };
    while let Some(name) = reader.string().ok()? {
        let value = reader.value(DEEPEST).ok()?;
        if name == "title" {
            return value?.as_str().map(str::to_owned);
        }
    }
    None
}

/// A key that is a text, as WebKit stores it. Nothing else is a key here.
pub fn key(stored: &[u8]) -> Option<String> {
    let text = stored.strip_prefix(&[0, 0x60])?;
    let (length, text) = text.split_first_chunk::<4>()?;
    let length = u32::from_le_bytes(*length) as usize;
    (text.len() == length.checked_mul(2)?).then(|| utf16(text))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    const ENDS: [u8; 4] = [0xff; 4];

    /// `{"a": [1, "é", 0.5]}` with the end of an array as `ends` writes it.
    fn stored(version: u32, ends: usize) -> Vec<u8> {
        let mut bytes = version.to_le_bytes().to_vec();
        bytes.extend([2, 1, 0, 0, 0x80, b'a', 1, 3, 0, 0, 0]);
        bytes.extend([0, 0, 0, 0, 7]);
        bytes.extend([1, 0, 0, 0, 16, 1, 0, 0, 0x80, 0xe9]);
        bytes.extend([2, 0, 0, 0, 10]);
        bytes.extend(0.5_f64.to_le_bytes());
        for _ in 0..ends {
            bytes.extend(ENDS);
        }
        bytes.extend(ENDS);
        bytes
    }

    #[test]
    fn reads_the_end_of_an_array_of_each_version() {
        let wanted = Some(json!({ "a": [1, "é", 0.5] }));
        for version in [6, 11, 12, 13, 14] {
            assert_eq!(value(&stored(version, 1)), wanted, "{version}");
        }
        for version in [12, 12 | 1 << 24, 14, 15, 16, 17] {
            assert_eq!(value(&stored(version, 2)), wanted, "{version}");
        }
        assert_eq!(value(&stored(18, 2)), None);
    }

    #[test]
    fn a_part_of_a_value_is_no_value() {
        let whole = stored(15, 2);
        for length in 0..whole.len() {
            assert_eq!(value(&whole[..length]), None, "{length}");
        }
        let longer = [whole.as_slice(), &[0]].concat();
        assert_eq!(value(&longer), None);
    }

    #[test]
    fn wrong_bytes_never_stop_the_app() {
        let whole = stored(15, 2);
        for at in 4..whole.len() {
            for byte in 0..=255 {
                let mut wrong = whole.clone();
                wrong[at] = byte;
                value(&wrong);
            }
        }
        // A list that holds itself deeper than any document.
        let deep: Vec<u8> = [15, 0, 0, 0]
            .into_iter()
            .chain([1, 1, 0, 0, 0, 0, 0, 0, 0].into_iter().cycle().take(90_000))
            .collect();
        assert_eq!(value(&deep), None);
    }

    #[test]
    fn a_key_is_a_text() {
        assert_eq!(key(&[0, 0x60, 1, 0, 0, 0, b'a', 0]).as_deref(), Some("a"));
        assert_eq!(key(&[0, 0x60, 2, 0, 0, 0, b'a', 0]), None);
        assert_eq!(key(&[0, 0x20, 1, 2]), None);
    }
}
