//! The formatted text on the clipboard. GPUI reads and writes only plain text
//! and pictures on Linux, so this goes to the system beside it. If one step is
//! not possible, the plain text of GPUI is there.
//!
//! The data comes from other programs, and one of them can hang. So each read
//! has a limit for its size and its time, and runs beside the window.

use std::cell::{Cell, RefCell};
use std::fs::{File, OpenOptions};
use std::io::{self, ErrorKind, Read as _, Write as _};
use std::os::fd::{AsRawFd as _, OwnedFd};
use std::os::unix::fs::OpenOptionsExt as _;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

use gpui::{App, ClipboardItem, Window};

mod wayland;
mod x11;

const HTML: &str = "text/html";
/// The names of plain text that GPUI gives to other programs.
const TEXT: [&str; 3] = ["text/plain;charset=utf-8", "UTF8_STRING", "text/plain"];
/// Without it, some programs read an umlaut as two other letters.
const LETTERS: &str = "<meta charset=\"utf-8\">";
/// A larger text comes in without its format. The HTML of a long résumé is far
/// smaller.
const MOST: usize = 4 * 1024 * 1024;
/// How long a paste waits for the format.
const WAIT: Duration = Duration::from_secs(1);
/// How long a paste waits for a sign of the other program. GPUI waits 4 seconds
/// in Wayland, and 4 seconds for each type in X11.
const ANSWERS: Duration = Duration::from_secs(2);
/// How long another program has to take a copy.
const TAKES: Duration = Duration::from_secs(10);
/// So many programs can be slow at the same time.
const AT_ONCE: usize = 32;
/// `O_NONBLOCK` of Linux.
const COMES_BACK: i32 = 0o4000;

/// GPUI knows its own copy in Wayland by this type, and takes the document for a
/// paste in this app from its memory.
fn own_type() -> String {
    format!("pid/{}", std::process::id())
}

/// One copy of this app, as other programs get it.
struct Content {
    text: String,
    html: String,
}

impl Content {
    fn bytes(&self, kind: &str) -> Option<&[u8]> {
        if kind == HTML {
            Some(self.html.as_bytes())
        } else {
            TEXT.contains(&kind).then_some(self.text.as_bytes())
        }
    }
}

enum Side {
    Wayland(Box<wayland::Clipboard>),
    X11(x11::Clipboard),
}

thread_local! {
    static SIDE: RefCell<Option<Side>> = const { RefCell::new(None) };
    /// If the other program gave no sign at the last paste.
    static HANGS: Cell<bool> = const { Cell::new(false) };
}

/// Runs for each window, and does its work for the first one.
pub(super) fn open(window: &Window, cx: &App) {
    if SIDE.with_borrow(Option::is_some) {
        return;
    }
    let side = match cx.compositor_name() {
        "Wayland" => wayland::Clipboard::open(window).map(|side| Side::Wayland(Box::new(side))),
        "X11" => Some(Side::X11(x11::Clipboard::default())),
        _ => None,
    };
    if side.is_none() {
        return;
    }
    SIDE.set(side);
    // GPUI closes its connection after this.
    cx.on_app_quit(|cx| {
        match SIDE.take() {
            Some(Side::Wayland(clipboard)) => clipboard.close(),
            // GPUI gives its own copy to the clipboard manager at the end.
            Some(Side::X11(clipboard)) => {
                if let Some(item) = clipboard.own() {
                    cx.write_to_clipboard(item);
                }
            }
            None => {}
        }
        async {}
    })
    .detach();
}

/// Writes a copy for this app and for other programs, with its format.
pub fn copy(item: ClipboardItem, html: &str, cx: &App) {
    let text = item.text().unwrap_or_default();
    let html = format!("{LETTERS}{html}");
    let content = Content { text, html };
    SIDE.with_borrow_mut(|side| match side {
        Some(Side::Wayland(clipboard)) => {
            clipboard.copy(content, || cx.write_to_clipboard(item));
        }
        Some(Side::X11(clipboard)) => {
            if !clipboard.copy(content, item.clone()) {
                cx.write_to_clipboard(item);
            }
        }
        None => cx.write_to_clipboard(item),
    });
}

/// The document of the last copy, if GPUI cannot know it.
pub fn own_copy() -> Option<String> {
    SIDE.with_borrow(|side| match side {
        Some(Side::X11(clipboard)) => clipboard.own()?.metadata().cloned(),
        _ => None,
    })
}

fn read(kind: &'static str, time: Duration) -> Option<Vec<u8>> {
    SIDE.with_borrow(|side| match side.as_ref()? {
        Side::Wayland(clipboard) => clipboard.read(kind, time),
        Side::X11(_) => within(time, move || x11::read(kind, Instant::now() + time)),
    })
}

/// What is on the clipboard, or nothing if the other program hangs.
pub fn clipboard_item(cx: &App) -> Option<ClipboardItem> {
    let start = Instant::now();
    read(TEXT[0], ANSWERS);
    let hangs = start.elapsed() >= ANSWERS;
    HANGS.set(hangs);
    if hangs {
        return None;
    }
    cx.read_from_clipboard()
}

/// The HTML that another program put on the clipboard.
pub fn clipboard_html() -> Option<String> {
    if HANGS.get() {
        return None;
    }
    decoded(&read(HTML, WAIT)?)
}

/// How many threads wait for another program.
static WAITING: AtomicUsize = AtomicUsize::new(0);

/// Runs work that can hang beside the window.
fn aside(work: impl FnOnce() + Send + 'static) -> bool {
    if WAITING.fetch_add(1, Ordering::Relaxed) >= AT_ONCE {
        WAITING.fetch_sub(1, Ordering::Relaxed);
        return false;
    }
    let thread = thread::Builder::new().name("Clipboard format".into());
    let started = thread.spawn(move || {
        work();
        WAITING.fetch_sub(1, Ordering::Relaxed);
    });
    if started.is_err() {
        WAITING.fetch_sub(1, Ordering::Relaxed);
    }
    started.is_ok()
}

/// What the work gives, if it ends in time. If not, it goes on alone.
fn within<T: Send + 'static>(
    time: Duration,
    work: impl FnOnce() -> Option<T> + Send + 'static,
) -> Option<T> {
    let (give, take) = mpsc::channel();
    let started = aside(move || {
        give.send(work()).ok();
    });
    started.then(|| take.recv_timeout(time).ok())??
}

/// The same end of a pipe, for a read or a write that never waits. The standard
/// library can set this only when it opens a file. What is no pipe stays as it
/// is, and can wait.
fn patient(end: OwnedFd, writes: bool) -> File {
    let path = format!("/proc/self/fd/{}", end.as_raw_fd());
    let mut options = OpenOptions::new();
    options.read(!writes).write(writes).custom_flags(COMES_BACK);
    options.open(path).unwrap_or_else(|_| end.into())
}

/// One step of a pipe: how many bytes went, or nothing at the end of the time.
fn step(end: Instant, mut go: impl FnMut() -> io::Result<usize>) -> Option<usize> {
    while Instant::now() < end {
        match go() {
            Ok(count) => return Some(count),
            Err(error) if error.kind() == ErrorKind::Interrupted => {}
            Err(error) if error.kind() == ErrorKind::WouldBlock => {
                thread::sleep(Duration::from_millis(2));
            }
            Err(_) => return None,
        }
    }
    None
}

/// All bytes, or nothing if they are too many or too late.
fn all_of(from: OwnedFd, end: Instant) -> Option<Vec<u8>> {
    let mut from = patient(from, false);
    let (mut bytes, mut part) = (Vec::new(), vec![0; 64 * 1024]);
    loop {
        match step(end, || from.read(&mut part))? {
            0 => return (!bytes.is_empty()).then_some(bytes),
            count => bytes.extend_from_slice(&part[..count]),
        }
        if bytes.len() > MOST {
            return None;
        }
    }
}

/// Writes for a program that can be slow.
fn give(to: OwnedFd, mut bytes: &[u8], end: Instant) {
    let mut to = patient(to, true);
    while !bytes.is_empty() {
        match step(end, || to.write(bytes)) {
            Some(count) if count > 0 => bytes = &bytes[count..],
            _ => return,
        }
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
