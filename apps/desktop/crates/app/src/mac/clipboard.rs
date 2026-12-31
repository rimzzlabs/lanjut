//! The formatted text on the clipboard. GPUI reads and writes only the plain
//! text and the document of the app itself.

use std::ffi::{CStr, c_void};

use super::objc::{Object, class, get, objc_msgSend, sel_registerName, text};

const HTML: &CStr = c"public.html";
/// A larger text comes in without its format, so that no paste holds the
/// window for long. The HTML of a long résumé is far smaller.
const MOST: usize = 4 * 1024 * 1024;
/// Without it, the programs of macOS read an umlaut as two other letters.
const LETTERS: &str = "<meta charset=\"utf-8\">";

type DataFor = unsafe extern "C" fn(Object, *const c_void, Object) -> Object;
type MakeData = unsafe extern "C" fn(Object, *const c_void, *const u8, usize) -> Object;
type SetData = unsafe extern "C" fn(Object, *const c_void, Object, Object) -> bool;

/// The clipboard of the person. A test never touches it.
#[cfg(not(test))]
fn board() -> Object {
    get(class(c"NSPasteboard"), c"generalPasteboard")
}
#[cfg(test)]
use tests::board;

/// The HTML that another program put on the clipboard.
pub fn clipboard_html() -> Option<String> {
    decoded(&bytes(board(), HTML)?)
}

/// Another program can take the clipboard at any time. macOS then refuses, and
/// what is there stays.
pub fn add_html(html: &str) {
    if !html.is_empty() {
        add(board(), HTML, format!("{LETTERS}{html}").as_bytes());
    }
}

/// What a clipboard holds of one type, if it is not too large.
#[allow(unsafe_code)]
fn bytes(board: Object, kind: &CStr) -> Option<Vec<u8>> {
    // SAFETY: each call has the types of its method. The data lives until the
    // event ends, and only as many bytes are copied as it has.
    unsafe {
        let call = std::mem::transmute::<unsafe extern "C" fn(), DataFor>(objc_msgSend);
        let data = call(
            board,
            sel_registerName(c"dataForType:".as_ptr()),
            text(kind),
        );
        let length = get(data, c"length") as usize;
        let start = get(data, c"bytes").cast::<u8>().cast_const();
        if start.is_null() || length == 0 || length > MOST {
            return None;
        }
        Some(std::slice::from_raw_parts(start, length).to_vec())
    }
}

/// Puts one more type beside those of the clipboard, and clears nothing.
#[allow(unsafe_code)]
fn add(board: Object, kind: &CStr, bytes: &[u8]) -> bool {
    // SAFETY: each call has the types of its method, and the data is a copy of
    // the bytes.
    unsafe {
        let make = std::mem::transmute::<unsafe extern "C" fn(), MakeData>(objc_msgSend);
        let data = make(
            class(c"NSData"),
            sel_registerName(c"dataWithBytes:length:".as_ptr()),
            bytes.as_ptr(),
            bytes.len(),
        );
        let set = std::mem::transmute::<unsafe extern "C" fn(), SetData>(objc_msgSend);
        let name = sel_registerName(c"setData:forType:".as_ptr());
        set(board, name, data, text(kind))
    }
}

/// UTF-8, or UTF-16 with its mark. Another encoding gives nothing, because the
/// plain text beside it has the right letters.
fn decoded(bytes: &[u8]) -> Option<String> {
    let wide = |rest: &[u8], unit: fn([u8; 2]) -> u16| {
        let units: Vec<_> = rest.as_chunks().0.iter().copied().map(unit).collect();
        String::from_utf16(&units).ok()
    };
    let html = match bytes {
        [0xff, 0xfe, rest @ ..] => wide(rest, u16::from_le_bytes),
        [0xfe, 0xff, rest @ ..] => wide(rest, u16::from_be_bytes),
        [0xef, 0xbb, 0xbf, rest @ ..] | rest => String::from_utf8(rest.to_vec()).ok(),
    }?;
    let end = html.find('\0').unwrap_or(html.len());
    Some(html[..end].to_owned())
}

#[cfg(test)]
mod tests;
