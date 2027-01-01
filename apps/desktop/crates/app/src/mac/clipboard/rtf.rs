//! RTF as HTML, for a paste from a program that writes no HTML. macOS reads the
//! RTF. Its own HTML writer is not used: it loses the first number of a list,
//! and a long list takes it seconds.

use std::collections::HashMap;
use std::ffi::{CStr, c_char, c_void};
use std::fmt::Write as _;

use super::super::objc::{Object, class, get, objc_msgSend, sel_registerName, text};
use super::data_of;

/// A larger RTF comes in without its format, so that no paste holds the window.
/// Its pictures do not count.
const MOST: usize = 1024 * 1024;
const ITALIC: usize = 1;
const BOLD: usize = 2;
/// What stands for a picture in the letters.
const PICTURE: char = '\u{fffc}';

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Range {
    start: usize,
    length: usize,
}

type Read = unsafe extern "C" fn(Object, *const c_void, Object, *const c_void) -> Object;
type Letters = unsafe extern "C" fn(Object, *const c_void, *mut u16, Range);
type Format = unsafe extern "C" fn(Object, *const c_void, usize, *mut Range) -> Object;
type Find = unsafe extern "C" fn(Object, *const c_void, Object) -> Object;
type Nth = unsafe extern "C" fn(Object, *const c_void, usize) -> Object;
type Utf8 = unsafe extern "C" fn(Object, *const c_void) -> *const c_char;
type Is = unsafe extern "C" fn(Object, *const c_void, Object) -> bool;

/// A list around a line. Two lines of one list have the same `id`.
#[derive(Clone, Debug, PartialEq)]
struct List {
    id: usize,
    numbered: bool,
    first: usize,
}

/// Letters with one format.
#[derive(Clone, Debug, Default, PartialEq)]
struct Run {
    text: String,
    bold: bool,
    italic: bool,
    href: Option<String>,
    lists: Vec<List>,
}

/// Broken RTF, or one that is too large, gives nothing.
pub fn to_html(rtf: &[u8]) -> Option<String> {
    Some(written(&runs(&needed(rtf)?)?))
}

/// The words of RTF that go to macOS: letters, paragraphs, bold, italic, and
/// what names a font or a list.
#[rustfmt::skip]
const WORDS: [&[u8]; 64] = [
    b"ansi", b"ansicpg", b"b", b"bullet", b"cell", b"cellx", b"deff", b"emdash", b"emspace",
    b"endash", b"enspace", b"f", b"fbidi", b"fcharset", b"fdecor", b"fi", b"fmodern", b"fnil",
    b"froman", b"fscript", b"fswiss", b"ftech", b"i", b"ilvl", b"intbl", b"ldblquote",
    b"levelfollow", b"levelindent", b"leveljc", b"leveljcn", b"levelnfc", b"levelnfcn",
    b"levelspace", b"levelstartat", b"leveltemplateid", b"li", b"lin", b"line", b"listhybrid",
    b"listid", b"listoverridecount", b"listsimple", b"listtemplateid", b"lquote", b"ls", b"mac",
    b"nestcell", b"page", b"par", b"pard", b"pc", b"pca", b"plain", b"rdblquote", b"row",
    b"rquote", b"rtf", b"sect", b"softline", b"tab", b"trowd", b"tx", b"u", b"uc",
];
/// Words that count only as the name of a group.
#[rustfmt::skip]
const GROUPS: [&[u8]; 14] = [
    b"field", b"fldinst", b"fldrslt", b"fonttbl", b"levelmarker", b"levelnumbers", b"leveltext",
    b"list", b"listlevel", b"listname", b"listoverride", b"listoverridetable", b"listtable",
    b"listtext",
];
/// Groups with letters that are no text of the page. Of the groups that start
/// with `\*`, each one with an unknown name is left out.
#[rustfmt::skip]
const SILENT: [&[u8]; 13] = [
    b"NeXTGraphic", b"colortbl", b"footer", b"footerf", b"footerl", b"footerr", b"header", b"headerf",
    b"headerl", b"headerr", b"info", b"pict", b"stylesheet",
];

/// The RTF with only the words that count. The reader of macOS never comes back
/// from some color tables, so a program could stop the app with one.
fn needed(rtf: &[u8]) -> Option<Vec<u8>> {
    if !rtf.starts_with(b"{\\rtf") {
        return None;
    }
    let mut kept: Vec<u8> = Vec::new();
    // How many groups are around the one that is left out.
    let mut silent: Option<usize> = None;
    let (mut depth, mut start, mut at) = (0_usize, 0, 0);
    // Whether a name now is the name of the group, and whether `\*` is before it.
    let (mut opens, mut starred) = (false, false);
    while let Some((&byte, rest)) = rtf.get(at..).and_then(<[u8]>::split_first) {
        let from = at;
        at += 1;
        let mut keeps = true;
        match byte {
            b'{' => {
                depth += 1;
                (opens, starred) = (true, false);
                start = kept.len();
            }
            b'}' => {
                depth -= 1;
                opens = false;
            }
            b'\r' | b'\n' => keeps = false,
            b'\\' if rest.first().is_some_and(u8::is_ascii_alphabetic) => {
                let (name, number) = word(rest);
                at += name.len() + number.len();
                // The space ends the word, and is no text.
                at += usize::from(rtf.get(at) == Some(&b' '));
                if name == b"bin" {
                    // The bytes of a picture follow.
                    silent?;
                    let count = str::from_utf8(number).ok()?.parse::<usize>().ok()?;
                    at += count.min(rtf.len());
                }
                let counts = WORDS.contains(&name) || opens && GROUPS.contains(&name);
                let hides = SILENT.contains(&name) || starred && !counts;
                if opens && hides && silent.is_none() {
                    kept.truncate(start);
                    silent = Some(depth - 1);
                }
                opens = false;
                keeps = false;
                if counts && silent.is_none() {
                    kept.extend([b"\\", name, number, b" "].concat());
                }
            }
            b'\\' => {
                at += 1;
                starred = opens && rest.first() == Some(&b'*');
                opens = starred;
            }
            _ => opens = false,
        }
        if silent.is_none() && keeps {
            kept.extend_from_slice(rtf.get(from..at)?);
        }
        if silent == Some(depth) {
            silent = None;
        }
        if kept.len() > MOST {
            return None;
        }
        if depth == 0 {
            return Some(kept);
        }
    }
    None
}

/// The name of a word, and the number after it.
fn word(rest: &[u8]) -> (&[u8], &[u8]) {
    let letters = rest.iter().take_while(|b| b.is_ascii_alphabetic()).count();
    let (name, rest) = rest.split_at(letters);
    let sign = usize::from(rest.first() == Some(&b'-'));
    let digits = rest[sign..].iter().take_while(|b| b.is_ascii_digit());
    (name, &rest[..sign + digits.count()])
}

#[allow(unsafe_code)]
fn runs(rtf: &[u8]) -> Option<Vec<Run>> {
    // SAFETY: each call has the types of its method. `initWithRTF:` takes care
    // of what `alloc` gave when it fails, and the release is for when it does
    // not. Nothing of the text is in use after that.
    unsafe {
        let read = std::mem::transmute::<unsafe extern "C" fn(), Read>(objc_msgSend);
        let rich = read(
            get(class(c"NSAttributedString"), c"alloc"),
            sel_registerName(c"initWithRTF:documentAttributes:".as_ptr()),
            data_of(rtf),
            std::ptr::null(),
        );
        if rich.is_null() {
            return None;
        }
        let runs = runs_of(rich);
        get(rich, c"release");
        Some(runs)
    }
}

#[allow(unsafe_code)]
fn runs_of(rich: Object) -> Vec<Run> {
    let letters = get(rich, c"string");
    let length = get(letters, c"length") as usize;
    let mut units = vec![0_u16; length];
    let mut runs = Vec::new();
    // SAFETY: each call has the types of its method, `units` has room for every
    // letter, and each place is inside the text.
    unsafe {
        let copy = std::mem::transmute::<unsafe extern "C" fn(), Letters>(objc_msgSend);
        let name = sel_registerName(c"getCharacters:range:".as_ptr());
        copy(
            letters,
            name,
            units.as_mut_ptr(),
            Range { start: 0, length },
        );
        let format = std::mem::transmute::<unsafe extern "C" fn(), Format>(objc_msgSend);
        let name = sel_registerName(c"attributesAtIndex:effectiveRange:".as_ptr());
        let mut at = 0;
        while at < length {
            let mut range = Range::default();
            let format = format(rich, name, at, &raw mut range);
            let end = (range.start + range.length).clamp(at + 1, length);
            runs.push(run(format, String::from_utf16_lossy(&units[at..end])));
            at = end;
        }
    }
    runs
}

fn run(format: Object, text: String) -> Run {
    let font = get(find(format, c"NSFont"), c"fontDescriptor");
    let traits = get(font, c"symbolicTraits") as usize;
    let lists = get(find(format, c"NSParagraphStyle"), c"textLists");
    Run {
        text,
        bold: traits & BOLD != 0,
        italic: traits & ITALIC != 0,
        href: address(find(format, c"NSLink")),
        lists: (0..get(lists, c"count") as usize)
            .map(|at| list(nth(lists, at)))
            .collect(),
    }
}

fn list(list: Object) -> List {
    let marker = string(get(list, c"markerFormat")).unwrap_or_default();
    let numbers = ["decimal", "alpha", "latin", "roman", "hexadecimal", "octal"];
    List {
        id: list as usize,
        numbered: numbers.iter().any(|name| marker.contains(name)),
        first: get(list, c"startingItemNumber") as usize,
    }
}

#[allow(unsafe_code)]
fn find(format: Object, name: &CStr) -> Object {
    // SAFETY: the call has the types of its method, and a dictionary with no
    // such name gives nothing.
    unsafe {
        let call = std::mem::transmute::<unsafe extern "C" fn(), Find>(objc_msgSend);
        call(
            format,
            sel_registerName(c"objectForKey:".as_ptr()),
            text(name),
        )
    }
}

#[allow(unsafe_code)]
fn nth(list: Object, at: usize) -> Object {
    // SAFETY: the call has the types of its method, and `at` is below the count.
    unsafe {
        let call = std::mem::transmute::<unsafe extern "C" fn(), Nth>(objc_msgSend);
        call(list, sel_registerName(c"objectAtIndex:".as_ptr()), at)
    }
}

/// A link is an address or a text.
#[allow(unsafe_code)]
fn address(link: Object) -> Option<String> {
    // SAFETY: the call has the types of its method, and nothing is no address.
    let is_address = unsafe {
        let call = std::mem::transmute::<unsafe extern "C" fn(), Is>(objc_msgSend);
        let name = sel_registerName(c"isKindOfClass:".as_ptr());
        call(link, name, class(c"NSURL"))
    };
    string(if is_address {
        get(link, c"absoluteString")
    } else {
        link
    })
}

#[allow(unsafe_code)]
fn string(text: Object) -> Option<String> {
    // SAFETY: the letters end with a zero, and live until the event ends.
    unsafe {
        let call = std::mem::transmute::<unsafe extern "C" fn(), Utf8>(objc_msgSend);
        let start = call(text, sel_registerName(c"UTF8String".as_ptr()));
        (!start.is_null()).then(|| CStr::from_ptr(start).to_string_lossy().into_owned())
    }
}

/// The lines of the text. An empty line has no run.
fn lines(runs: &[Run]) -> Vec<Vec<Run>> {
    let mut lines: Vec<Vec<Run>> = vec![Vec::new()];
    for run in runs {
        for (index, text) in run
            .text
            .split(['\n', '\r', '\u{c}', '\u{2029}'])
            .enumerate()
        {
            if index > 0 {
                lines.push(Vec::new());
            }
            if let Some(line) = lines.last_mut().filter(|_| !text.is_empty()) {
                let text = text.to_owned();
                line.push(Run {
                    text,
                    ..run.clone()
                });
            }
        }
    }
    // The last break ends a line and starts no other one.
    lines.pop_if(|line| line.is_empty());
    lines
}

/// The items that a list had so far.
#[derive(Default)]
struct Items {
    count: usize,
    /// The number of its last item among all items, and of the item around it.
    last: usize,
    around: usize,
}

/// The letters after the dot or the number, which the HTML writes itself. macOS
/// puts a tab on both sides of it, and Word only one after it.
fn without_marker(text: &str, numbered: bool) -> &str {
    let (inner, most) = match text.strip_prefix('\t') {
        Some(inner) => (inner, 16),
        None if numbered => (text, 8),
        None => (text, 1),
    };
    match inner.split_once('\t') {
        Some((marker, rest)) if marker.chars().count() <= most => rest,
        _ => inner,
    }
}

/// The marker can stand in more than one run: TextEdit takes a sign that the
/// font of the text does not have from another font.
fn drop_marker(line: &mut [Run], numbered: bool) {
    let text: String = line.iter().map(|run| run.text.as_str()).collect();
    let mut left = text.len() - without_marker(&text, numbered).len();
    for run in line {
        let gone = left.min(run.text.len());
        run.text.drain(..gone);
        left -= gone;
    }
}

fn written(runs: &[Run]) -> String {
    let mut html = String::new();
    let mut open: Vec<List> = Vec::new();
    let mut items: HashMap<usize, Items> = HashMap::new();
    for (number, mut line) in (1..).zip(lines(runs)) {
        let lists = line.first().map(|run| run.lists.clone());
        let lists = lists.unwrap_or_default();
        let same = open.iter().zip(&lists).take_while(|(a, b)| a == b).count();
        while open.len() > same {
            html.push_str(closing(open.pop().is_some_and(|list| list.numbered)));
        }
        let mut around = 0;
        for (level, list) in lists.iter().enumerate() {
            let had = items.entry(list.id).or_default();
            // A list goes on with its numbers after a paragraph, and starts
            // again in the next item of the list around it.
            if had.around != around {
                *had = Items {
                    around,
                    ..Items::default()
                };
            }
            around = had.last;
            if level >= same {
                let first = list.first.saturating_add(had.count);
                if list.numbered {
                    let _ = write!(html, "<ol start=\"{first}\">");
                } else {
                    html.push_str("<ul>");
                }
                open.push(list.clone());
            }
            if level + 1 == lists.len() {
                had.count += 1;
                had.last = number;
            }
        }
        if let Some(list) = lists.last() {
            drop_marker(&mut line, list.numbered);
        }
        let name = if lists.is_empty() { "p" } else { "li" };
        let _ = write!(html, "<{name}>");
        for run in &line {
            write_run(&mut html, run);
        }
        let _ = write!(html, "</{name}>");
    }
    while let Some(list) = open.pop() {
        html.push_str(closing(list.numbered));
    }
    html
}

fn closing(numbered: bool) -> &'static str {
    if numbered { "</ol>" } else { "</ul>" }
}

fn write_run(html: &mut String, run: &Run) {
    if run.text.is_empty() {
        return;
    }
    let marks = [(run.bold, "b"), (run.italic, "i")];
    if let Some(href) = &run.href {
        html.push_str("<a href=\"");
        write_text(html, href);
        html.push_str("\">");
    }
    for (_, mark) in marks.iter().filter(|(on, _)| *on) {
        let _ = write!(html, "<{mark}>");
    }
    write_text(html, &run.text);
    for (_, mark) in marks.iter().rev().filter(|(on, _)| *on) {
        let _ = write!(html, "</{mark}>");
    }
    if run.href.is_some() {
        html.push_str("</a>");
    }
}

fn write_text(html: &mut String, text: &str) {
    for letter in text.chars() {
        match letter {
            '&' => html.push_str("&amp;"),
            '<' => html.push_str("&lt;"),
            '>' => html.push_str("&gt;"),
            '"' => html.push_str("&quot;"),
            '\u{2028}' | '\u{b}' => html.push_str("<br>"),
            PICTURE => {}
            letter if letter.is_control() && letter != '\t' => {}
            letter => html.push(letter),
        }
    }
}

#[cfg(test)]
mod tests;
