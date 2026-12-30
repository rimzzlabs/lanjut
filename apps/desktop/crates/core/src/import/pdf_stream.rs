//! Unpacks the streams of a PDF within limits, so a small file cannot grow
//! until the memory is full or the app stands still.

use std::borrow::Cow;

use hayro_syntax::object::Stream;
use miniz_oxide::inflate::TINFLStatus;
use miniz_oxide::inflate::core::inflate_flags::{
    TINFL_FLAG_HAS_MORE_INPUT, TINFL_FLAG_PARSE_ZLIB_HEADER,
};
use miniz_oxide::inflate::core::{DecompressorOxide, decompress};

/// The most that one stream can unpack to. A large photo stays far below it.
const MAX_STREAM: usize = 128 * 1024 * 1024;
/// The most that all the streams of one file can unpack to.
const MAX_TOTAL: usize = 768 * 1024 * 1024;
const WINDOW: usize = 32 * 1024;

/// What one file may still cost.
#[derive(Debug)]
pub(super) struct Reads {
    bytes: usize,
    steps: usize,
    /// The file asked for more than it may.
    pub is_spent: bool,
}

impl Default for Reads {
    fn default() -> Self {
        Self {
            bytes: MAX_TOTAL,
            steps: 5_000_000,
            is_spent: false,
        }
    }
}

impl Reads {
    /// Counts work, and says whether there is any left.
    pub fn step(&mut self, count: usize) -> bool {
        self.steps = self.steps.saturating_sub(count);
        self.is_spent |= self.steps == 0;
        !self.is_spent
    }

    fn take(&mut self, bytes: usize) -> bool {
        self.is_spent |= bytes > MAX_STREAM || bytes > self.bytes;
        self.bytes = self.bytes.saturating_sub(bytes);
        !self.is_spent
    }

    pub fn decode<'a>(&mut self, stream: &Stream<'a>) -> Option<Cow<'a, [u8]>> {
        let raw = stream.raw_data();
        let mut packed = unpacked_size(&raw);
        // The crate shows this type only by its name.
        if format!("{:?}", stream.filters()).contains("LzwDecode") {
            packed = packed.max(lzw_size(&raw));
        }
        if !self.take(packed.max(raw.len())) {
            return None;
        }
        stream.decoded_data().ok()
    }

    /// Unpacks each stream of the file once, without keeping it. The reader
    /// of the file unpacks some of them itself, and it knows no limit.
    pub fn check(&mut self, file: &[u8]) -> bool {
        let mut ends: Vec<usize> = Vec::new();
        let mut at = 0;
        while let Some(found) = find(&file[at..], b"endstream") {
            ends.push(at + found);
            at += found + b"endstream".len();
        }
        let mut at = 0;
        while let Some(found) = find(&file[at..], b"stream") {
            at += found + b"stream".len();
            let breaks = file[at..].iter().take(2);
            let start = at + breaks.filter(|byte| matches!(byte, b'\r' | b'\n')).count();
            if start == at || file[..at].ends_with(b"endstream") {
                continue;
            }
            let end = ends.get(ends.partition_point(|end| *end < start));
            let data = &file[start..end.copied().unwrap_or(file.len())];
            let mut size = unpacked_size(data).max(data.len());
            let dict = &file[at.saturating_sub(512)..at];
            if find(dict, b"LZW").is_some() {
                size = size.max(lzw_size(data));
            }
            if !self.take(size) {
                return false;
            }
        }
        true
    }
}

fn find(data: &[u8], needle: &[u8]) -> Option<usize> {
    let first = *needle.first()?;
    let mut at = 0;
    while let Some(found) = data[at..].iter().position(|byte| *byte == first) {
        at += found;
        if data[at..].starts_with(needle) {
            return Some(at);
        }
        at += 1;
    }
    None
}

fn is_zlib(data: &[u8]) -> bool {
    data.len() > 2
        && data[0] & 0x0f == 8
        && (u16::from(data[0]) << 8 | u16::from(data[1])).is_multiple_of(31)
}

/// The bytes of data that is written in letters: as hexadecimal digits, or in
/// base 85. Nothing says that it is not.
fn from_letters(data: &[u8]) -> Option<Vec<u8>> {
    let end = data.iter().position(|byte| *byte == b'~' || *byte == b'>');
    let is_85 = end.is_some_and(|end| data[end] == b'~');
    let (base, size, first) = if is_85 { (85, 5, b'!') } else { (16, 2, b'0') };
    let mut bytes = Vec::new();
    let (mut value, mut count) = (0u32, 0);
    for byte in data[..end?]
        .iter()
        .filter(|byte| !byte.is_ascii_whitespace())
    {
        if is_85 && *byte == b'z' && count == 0 {
            bytes.extend([0; 4]);
            continue;
        }
        let digit = if is_85 {
            u32::from(byte.checked_sub(first)?)
        } else {
            char::from(*byte).to_digit(16)?
        };
        value = value.wrapping_mul(base).wrapping_add(digit);
        count += 1;
        if count == size {
            let four = value.to_be_bytes();
            bytes.extend_from_slice(if is_85 { &four } else { &four[3..] });
            (value, count) = (0, 0);
        }
    }
    Some(bytes)
}

/// How large the data is once it is unpacked, layer by layer. It stops as
/// soon as one layer is over the limit.
fn unpacked_size(data: &[u8]) -> usize {
    let mut layer = from_letters(data)
        .filter(|bytes| is_zlib(bytes))
        .map_or(Cow::Borrowed(data), Cow::Owned);
    let mut largest = 0;
    while is_zlib(&layer) {
        let (size, head) = inflated_size(&layer);
        largest = largest.max(size);
        if size > MAX_STREAM || !is_zlib(&head) {
            break;
        }
        let limit = MAX_STREAM;
        layer = match miniz_oxide::inflate::decompress_to_vec_zlib_with_limit(&layer, limit) {
            Ok(inner) => Cow::Owned(inner),
            Err(broken) => Cow::Owned(broken.output),
        };
    }
    largest
}

/// The size of zlib data, and its first bytes, without holding all of it.
fn inflated_size(data: &[u8]) -> (usize, Vec<u8>) {
    let mut state = DecompressorOxide::new();
    let mut window = vec![0; WINDOW];
    let (mut read, mut size) = (0, 0);
    let mut head = Vec::new();
    loop {
        let flags = TINFL_FLAG_PARSE_ZLIB_HEADER | TINFL_FLAG_HAS_MORE_INPUT;
        let at = size % WINDOW;
        let (status, used, wrote) = decompress(&mut state, &data[read..], &mut window, at, flags);
        if head.is_empty() {
            head = window[at..at + wrote.min(4)].to_vec();
        }
        read += used;
        size += wrote;
        if status != TINFLStatus::HasMoreOutput || size > MAX_STREAM {
            return (size, head);
        }
    }
}

/// The largest size that LZW data can have: it counts the codes, and each
/// table entry is at most one byte longer than the one before.
fn lzw_size(data: &[u8]) -> usize {
    const CLEAR: u32 = 256;
    let written = from_letters(data);
    let data = written.as_deref().unwrap_or(data);
    let mut lengths: Vec<usize> = Vec::new();
    let (mut size, mut last) = (0usize, 0usize);
    let (mut bits, mut held) = (0u32, 0u32);
    for byte in data {
        bits = bits << 8 | u32::from(*byte);
        held += 8;
        let width = match lengths.len() + 258 {
            0..511 => 9,
            511..1023 => 10,
            1023..2047 => 11,
            _ => 12,
        };
        if held < width {
            continue;
        }
        held -= width;
        let code = bits >> held & ((1 << width) - 1);
        bits &= (1 << held) - 1;
        if code == CLEAR {
            lengths.clear();
            last = 0;
            continue;
        }
        let length = match code {
            0..=255 => 1,
            _ => lengths
                .get(code.saturating_sub(258) as usize)
                .copied()
                .unwrap_or(last + 1),
        };
        if last > 0 && lengths.len() < 4096 - 258 {
            lengths.push(last + 1);
        }
        size = size.saturating_add(length);
        last = length;
        if size > MAX_STREAM {
            break;
        }
    }
    size
}
