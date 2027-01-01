//! Copy, cut, and paste in a rich text field, and what typing makes of the
//! text: lists, bold, italic, and links.

use gpui::{App, ClipboardItem, Context, Window};
use lanjut_core::addresses::address;
use lanjut_core::rich_edit::RichText;
use serde_json::Value;

use super::RichField;
#[cfg(target_os = "linux")]
use crate::linux::clipboard_html;
#[cfg(target_os = "macos")]
use crate::mac::clipboard_html;

mod html;
#[cfg(windows)]
mod windows_html;

/// The HTML that another program put on the clipboard. GPUI gives plain text
/// only.
#[cfg(windows)]
#[allow(unsafe_code)] // Calls to Windows. The lock ends before the clipboard closes.
fn clipboard_html() -> Option<String> {
    use windows::Win32::Foundation::HGLOBAL;
    use windows::Win32::System::DataExchange::{
        CloseClipboard, GetClipboardData, OpenClipboard, RegisterClipboardFormatW,
    };
    use windows::Win32::System::Memory::{GlobalLock, GlobalSize, GlobalUnlock};
    use windows::core::w;

    // SAFETY: the data belongs to the clipboard, which stays open while the
    // bytes are copied out of the locked block, and only as many as it has.
    unsafe {
        let format = RegisterClipboardFormatW(w!("HTML Format"));
        if format == 0 || OpenClipboard(None).is_err() {
            return None;
        }
        let read = || {
            let block = HGLOBAL(GetClipboardData(format).ok()?.0);
            let start = GlobalLock(block).cast::<u8>().cast_const();
            if start.is_null() {
                return None;
            }
            let bytes = std::slice::from_raw_parts(start, GlobalSize(block)).to_vec();
            let _ = GlobalUnlock(block);
            Some(bytes)
        };
        let bytes = read();
        let _ = CloseClipboard();
        let bytes = bytes?;
        let end = bytes.iter().position(|byte| *byte == 0);
        let text = String::from_utf8_lossy(&bytes[..end.unwrap_or(bytes.len())]);
        // The header of the format is no HTML.
        let start = text.find('<')?;
        Some(text[start..].to_owned())
    }
}

/// A copy holds the plain text, the document for a paste in this app, and the
/// HTML for other programs.
fn write(part: &RichText, cx: &App) {
    let doc = part.to_doc(None);
    let text = part.text().to_owned();
    let item = ClipboardItem::new_string_with_metadata(text, doc.to_string());
    #[cfg(target_os = "linux")]
    crate::linux::copy(item, &html::of_doc(&doc), cx);
    #[cfg(not(target_os = "linux"))]
    cx.write_to_clipboard(item);
    // Without the HTML, the plain text is there.
    #[cfg(windows)]
    windows_html::add(&html::of_doc(&doc), part.text());
    #[cfg(target_os = "macos")]
    crate::mac::add_clipboard_html(&html::of_doc(&doc));
}

impl RichField {
    pub(super) fn copy(&self, cx: &mut Context<Self>) {
        if self.selection.is_empty() {
            return;
        }
        write(&self.text.slice(self.selection.clone()), cx);
    }

    pub(super) fn select_all(&mut self, window: &Window, cx: &mut Context<Self>) {
        self.selection = 0..self.text.len();
        self.reversed = false;
        self.moved(window, cx);
    }

    pub(super) fn cut(&mut self, window: &Window, cx: &mut Context<Self>) {
        self.copy(cx);
        if !self.selection.is_empty() {
            self.erase(self.head(), window, cx);
        }
    }

    /// Pastes with bold, italic, lists, and links, or only the words.
    pub(super) fn paste(&mut self, plain: bool, window: &Window, cx: &mut Context<Self>) {
        #[cfg(target_os = "linux")]
        let item = crate::linux::clipboard_item(cx);
        #[cfg(not(target_os = "linux"))]
        let item = cx.read_from_clipboard();
        let words = item.as_ref().and_then(ClipboardItem::text);
        let own = item.as_ref().and_then(ClipboardItem::metadata).cloned();
        #[cfg(target_os = "linux")]
        let own = own.or_else(crate::linux::own_copy);
        let own = own.and_then(|doc| serde_json::from_str::<Value>(&doc).ok());
        let own = own.filter(|doc| doc["type"] == "doc");
        let formatted = match own {
            _ if plain => None,
            Some(doc) => Some(RichText::from_doc(Some(&doc))),
            None => clipboard_html().and_then(|html| RichText::from_html(&html)),
        };
        self.paste_text(formatted, words.as_deref().unwrap_or(""), window, cx);
    }

    pub fn paste_text(
        &mut self,
        formatted: Option<RichText>,
        words: &str,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        if self.is_one_line() {
            if !words.trim().is_empty() {
                self.insert(words, window, cx);
            }
            return;
        }
        // An address on selected words links them.
        if !self.selection.is_empty()
            && let Some(href) = address(words.trim())
        {
            self.text.set_link(self.selection.clone(), Some(&href));
            return self.changed(window, cx);
        }
        let mut pasted =
            formatted.unwrap_or_else(|| RichText::from_plain(words, &self.typing_style()));
        if pasted.is_blank() {
            return;
        }
        pasted.link_addresses();
        let caret = self.text.paste(self.selection.clone(), &pasted);
        self.selection = caret..caret;
        self.reversed = false;
        self.next_style = None;
        self.changed(window, cx);
    }

    /// What a letter that was just typed makes of the text before it.
    pub(super) fn after_typing(&mut self, typed: &str, window: &Window, cx: &mut Context<Self>) {
        if self.is_one_line() {
            return;
        }
        let mut letters = typed.chars();
        let (Some(letter), None) = (letters.next(), letters.next()) else {
            return;
        };
        let caret = self.head();
        let before = (self.text.clone(), self.selection.clone());
        if let Some(rule) = self.text.typed(caret) {
            self.selection = rule.caret..rule.caret;
            if let Some(mark) = rule.ends {
                let mut style = self.typing_style();
                style.set(mark, false);
                self.next_style = Some(style);
            }
            self.changed(window, cx);
            self.rule = Some(before);
        } else if letter.is_whitespace()
            && self
                .text
                .text()
                .get(..caret)
                .is_some_and(|text| text.ends_with(letter))
            && self.text.link_word(caret - letter.len_utf8())
        {
            self.changed(window, cx);
        }
    }

    /// Backspace right after a rule brings back what was typed.
    pub(super) fn undo_rule(&mut self, window: &Window, cx: &mut Context<Self>) -> bool {
        let Some((text, selection)) = self.rule.take() else {
            return false;
        };
        (self.text, self.selection) = (text, selection);
        self.next_style = None;
        self.changed(window, cx);
        true
    }
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    const HTML: &str = "<p>Led <strong>four <em>teams</em></strong> &amp; 五 👩 at <a \
                        href=\"https://a.example/?a=1&amp;b=2\">A</a></p><ul><li>One<ol \
                        start=\"3\"><li>Two</li></ol></li></ul><p>End</p>";

    /// The clipboard belongs to the person who works on this computer, so this
    /// runs only in a window station of its own: `scripts/own-clipboard.ps1`.
    #[test]
    #[ignore = "scripts/own-clipboard.ps1 runs it with a clipboard of its own"]
    fn a_copy_takes_its_format_to_other_programs() {
        let Ok(last) = std::env::var("LANJUT_OWN_CLIPBOARD") else {
            return;
        };
        gpui_platform::application().run(move |cx| {
            let part = RichText::from_html(HTML).expect("a text");
            write(&part, cx);
            let item = cx.read_from_clipboard().expect("a copy");
            assert_eq!(item.text().as_deref(), Some(part.text()));
            let doc = item
                .metadata()
                .map(|doc| serde_json::from_str::<Value>(doc));
            let doc = doc.expect("the document").expect("a document");
            assert_eq!(RichText::from_doc(Some(&doc)), part);
            let html = clipboard_html().expect("the HTML");
            assert_eq!(RichText::from_html(&html), Some(part.clone()));

            // The copy of another program came in between.
            cx.write_to_clipboard(ClipboardItem::new_string("Words only".into()));
            assert!(clipboard_html().is_none(), "plain text has HTML");
            assert!(!windows_html::add("<p>One</p>", "One"));
            assert!(clipboard_html().is_none(), "HTML went to another text");
            if last == "copy" {
                write(&part, cx);
            }
            println!("the last one was {last}");
            cx.quit();
        });
    }
}
