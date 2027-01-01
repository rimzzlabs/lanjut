//! The HTML of a copy beside its plain text on the Windows clipboard. GPUI
//! writes the plain text only.

use std::thread::sleep;
use std::time::Duration;

use windows::Win32::Foundation::{GlobalFree, HANDLE, HGLOBAL};
use windows::Win32::System::DataExchange::{
    CloseClipboard, GetClipboardData, OpenClipboard, RegisterClipboardFormatW, SetClipboardData,
};
use windows::Win32::System::Memory::{
    GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalSize, GlobalUnlock,
};
use windows::core::w;

const UNICODE_TEXT: u32 = 13;

/// A program that watches the clipboard holds it for a moment after a copy.
const TRIES: u32 = 8;
const PAUSE: Duration = Duration::from_millis(3);

/// The "HTML Format" of Windows: a header says at which byte each part starts.
fn with_header(html: &str) -> String {
    const OPEN: &str = "<html>\r\n<body>\r\n<!--StartFragment-->";
    const CLOSE: &str = "<!--EndFragment-->\r\n</body>\r\n</html>";
    let header = |at: [usize; 4]| {
        format!(
            "Version:0.9\r\nStartHTML:{:010}\r\nEndHTML:{:010}\r\nStartFragment:{:010}\r\n\
             EndFragment:{:010}\r\n",
            at[0], at[1], at[2], at[3]
        )
    };
    let start = header([0; 4]).len();
    let from = start + OPEN.len();
    let to = from + html.len();
    let header = header([start, to + CLOSE.len(), from, to]);
    format!("{header}{OPEN}{html}{CLOSE}")
}

/// GPUI writes the line ends of Windows, and a space for a zero.
fn is_same(words: &[u16], text: &str) -> bool {
    const RETURN: u16 = b'\r' as u16;
    let kept = |word: &u16| *word != RETURN;
    let text = text.encode_utf16().filter(kept);
    let text = text.map(|word| if word == 0 { b' '.into() } else { word });
    words.iter().copied().filter(kept).eq(text)
}

/// Whether the clipboard still holds this text, and not the copy of another
/// program that came in between.
#[allow(unsafe_code)] // Calls to Windows. The clipboard is open while it runs.
fn holds(text: &str) -> bool {
    // SAFETY: the caller has the clipboard open, so the block stays, and the
    // words are read out of it while it is locked, only as many as it has.
    unsafe {
        let Ok(block) = GetClipboardData(UNICODE_TEXT) else {
            return false;
        };
        let block = HGLOBAL(block.0);
        let start = GlobalLock(block).cast::<u16>().cast_const();
        if start.is_null() {
            return false;
        }
        let words = std::slice::from_raw_parts(start, GlobalSize(block) / 2);
        let end = words.iter().position(|word| *word == 0);
        let same = is_same(&words[..end.unwrap_or(words.len())], text);
        let _ = GlobalUnlock(block);
        same
    }
}

/// Puts the bytes on the open clipboard beside what is there.
#[allow(unsafe_code)] // Calls to Windows. The block belongs to it after the last one.
fn put(format: u32, bytes: &[u8]) -> bool {
    // SAFETY: the block has room for the bytes and the zero after them. Windows
    // owns it once it took it, and it is freed here only when it did not.
    unsafe {
        let Ok(block) = GlobalAlloc(GMEM_MOVEABLE, bytes.len() + 1) else {
            return false;
        };
        let start = GlobalLock(block).cast::<u8>();
        if !start.is_null() {
            start.copy_from_nonoverlapping(bytes.as_ptr(), bytes.len());
            start.add(bytes.len()).write(0);
            let _ = GlobalUnlock(block);
            if SetClipboardData(format, Some(HANDLE(block.0))).is_ok() {
                return true;
            }
        }
        let _ = GlobalFree(Some(block));
        false
    }
}

/// Adds the HTML to the copy of `text` that just went to the clipboard. When
/// that is not possible, the plain text stays there alone.
#[allow(unsafe_code)] // Calls to Windows. Each open clipboard closes again.
pub fn add(html: &str, text: &str) -> bool {
    // SAFETY: the calls take no memory of this program, and the clipboard
    // closes on each way out.
    unsafe {
        let format = RegisterClipboardFormatW(w!("HTML Format"));
        if format == 0 {
            return false;
        }
        for _ in 0..TRIES {
            if OpenClipboard(None).is_ok() {
                let added = holds(text) && put(format, with_header(html).as_bytes());
                let _ = CloseClipboard();
                return added;
            }
            sleep(PAUSE);
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use lanjut_core::rich_edit::RichText;

    #[test]
    fn the_header_says_where_the_html_is() {
        let html = "<p>五 👩</p>";
        let whole = with_header(html);
        let at = |name: &str| -> usize {
            let rest = whole.split_once(&format!("{name}:")).map(|(_, rest)| rest);
            rest.and_then(|rest| rest[..10].parse().ok()).unwrap_or(0)
        };
        assert_eq!(&whole[at("StartFragment")..at("EndFragment")], html);
        assert!(whole[at("StartHTML")..].starts_with("<html>"));
        assert_eq!(at("EndHTML"), whole.len());
    }

    #[test]
    fn a_text_is_the_same_with_other_line_ends() {
        let words = |text: &str| text.encode_utf16().collect::<Vec<_>>();
        assert!(is_same(&words("One\r\ntwo 👩"), "One\ntwo 👩"));
        assert!(is_same(&words("a b"), "a\0b"));
        assert!(!is_same(&words("One\r\ntwo"), "One\nthree"));
        assert!(!is_same(&words("One"), "One\ntwo"));
    }

    #[test]
    fn the_app_reads_the_format_that_it_writes() {
        let read = RichText::from_html(&with_header("<p>One</p><p>two</p>"));
        assert_eq!(
            read.map(|rich| rich.text().to_owned()),
            Some("One\ntwo".into())
        );
    }
}
