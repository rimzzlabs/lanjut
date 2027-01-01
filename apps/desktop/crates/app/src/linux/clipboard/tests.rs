use std::io::pipe;

use lanjut_core::rich_edit::RichText;

use super::*;

const SHORT: Duration = Duration::from_millis(50);

fn soon() -> Instant {
    Instant::now() + SHORT
}

fn later() -> Instant {
    Instant::now() + Duration::from_secs(20)
}

#[test]
fn a_copy_has_the_same_words_under_each_name() {
    let content = Content {
        text: "Grüße".into(),
        html: "<p>Grüße</p>".into(),
    };
    assert_eq!(content.bytes(HTML), Some("<p>Grüße</p>".as_bytes()));
    for kind in TEXT {
        assert_eq!(content.bytes(kind), Some("Grüße".as_bytes()));
    }
    assert_eq!(content.bytes("image/png"), None);
}

#[test]
fn the_letters_of_html_come_out_right() {
    let html = "<p>Grüße 五 👩</p>";
    let wide = |mark: [u8; 2], unit: fn(u16) -> [u8; 2]| {
        let units = html.encode_utf16().flat_map(unit);
        mark.into_iter().chain(units).collect::<Vec<_>>()
    };
    let marked = [&[0xef, 0xbb, 0xbf], html.as_bytes()].concat();
    let ended = [html.as_bytes(), b"\0rest"].concat();
    for bytes in [
        html.as_bytes().to_vec(),
        marked,
        ended,
        wide([0xff, 0xfe], u16::to_le_bytes),
        wide([0xfe, 0xff], u16::to_be_bytes),
    ] {
        assert_eq!(decoded(&bytes).as_deref(), Some(html));
    }
    assert_eq!(decoded(b"<p>Gr\xfc\xdfe</p>"), None);
}

#[test]
fn the_mark_of_the_letters_is_no_text_of_a_paste() {
    let html = "<p>Led <strong>four</strong></p><ul><li>One</li></ul>";
    let copy = RichText::from_html(&format!("{LETTERS}{html}"));
    assert!(copy.is_some());
    assert_eq!(copy, RichText::from_html(html));
}

#[test]
fn a_slow_program_still_gives_and_gets_all() {
    let (from, to) = pipe().expect("a pipe");
    let sent = vec![b'a'; 300_000];
    let bytes = sent.clone();
    let writer = thread::spawn(move || give(to.into(), &bytes, later()));
    thread::sleep(SHORT);
    assert_eq!(all_of(from.into(), later()), Some(sent));
    writer.join().expect("the writer");
}

#[test]
fn a_program_that_hangs_ends_the_read_and_the_write() {
    let (from, to) = pipe().expect("a pipe");
    let start = Instant::now();
    assert_eq!(all_of(from.into(), soon()), None);
    drop(to);
    // Nobody reads, and a pipe holds 64 KB.
    let (from, to) = pipe().expect("a pipe");
    give(to.into(), &vec![b'a'; 300_000], soon());
    drop(from);
    assert!(start.elapsed() < Duration::from_secs(5));
}

#[test]
fn a_program_that_ends_early_stops_nothing() {
    let (from, to) = pipe().expect("a pipe");
    drop(from);
    give(to.into(), b"text", later());
    let (from, to) = pipe().expect("a pipe");
    drop(to);
    assert_eq!(all_of(from.into(), later()), None);
}

#[test]
fn a_very_large_text_comes_without_its_format() {
    for (size, comes) in [(MOST, true), (MOST + 1, false)] {
        let (from, to) = pipe().expect("a pipe");
        let writer = thread::spawn(move || give(to.into(), &vec![b'a'; size], later()));
        assert_eq!(all_of(from.into(), later()).is_some(), comes);
        writer.join().expect("the writer");
    }
}

#[test]
fn work_that_hangs_does_not_hold_the_window() {
    assert_eq!(within(Duration::from_secs(20), || Some(1)), Some(1));
    assert_eq!(within(Duration::from_secs(20), || None::<u8>), None);
    let (end, ended) = mpsc::channel::<()>();
    let hangs = within(SHORT, move || ended.recv().ok());
    assert_eq!(hangs, None);
    drop(end);
}
