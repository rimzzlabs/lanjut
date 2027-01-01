//! All of it on a clipboard with a name of its own. The one of the person stays
//! as it is.

use gpui::{ClipboardString, Entity, Focusable as _, TestAppContext, VisualTestContext};
use lanjut_core::markdown::to_markdown;
use lanjut_core::rich_edit::RichText;

use super::*;
use crate::mac::add_clipboard_html;
use crate::rich::RichField;
use crate::word::Word;

const PLAIN: &CStr = c"public.utf8-plain-text";

struct Board(Object);

impl Drop for Board {
    fn drop(&mut self) {
        get(self.0, c"releaseGlobally");
    }
}

/// One clipboard for each test, because each test has its own thread.
pub(super) fn board() -> Object {
    thread_local! {
        static OWN: Board = {
            let made = get(class(c"NSPasteboard"), c"pasteboardWithUniqueName");
            Board(get(made, c"retain"))
        };
    }
    OWN.with(|own| own.0)
}

/// What another program puts there.
fn copied(html: &[u8]) {
    get(board(), c"clearContents");
    assert!(add(board(), HTML, html));
}

fn markdown(rich: &RichText) -> String {
    to_markdown(Some(&rich.to_doc(None)))
}

fn read() -> String {
    let html = clipboard_html().unwrap();
    markdown(&RichText::from_html(&html).unwrap())
}

/// As `write_plaintext` of GPUI does it.
fn copied_by_gpui(words: &str, own: &str) {
    get(board(), c"clearContents");
    let hash = ClipboardString::text_hash(words).to_be_bytes();
    assert!(add(board(), PLAIN, words.as_bytes()));
    assert!(add(board(), c"zed-text-hash", &hash));
    assert!(add(board(), c"zed-metadata", own.as_bytes()));
}

fn field(cx: &mut TestAppContext) -> (Entity<RichField>, &mut VisualTestContext) {
    cx.update(crate::init);
    let (field, cx) = cx.add_window_view(|window, cx| {
        crate::theme::apply(crate::theme::Choice::Light, window, cx);
        RichField::new(None, Word::Own(""), Word::Own(""), window, cx)
    });
    field.update_in(cx, |field, window, cx| {
        field.focus_handle(cx).focus(window, cx);
    });
    cx.run_until_parked();
    (field, cx)
}

fn written(field: &Entity<RichField>, cx: &mut VisualTestContext) -> String {
    field.read_with(cx, |field, _| to_markdown(Some(&field.doc(None))))
}

#[test]
fn the_text_of_a_browser_keeps_its_format() {
    copied(
        "<meta charset='utf-8'><p style=\"color: rgb(0, 0, 0); font-weight: 400;\">Led \
         <strong>two</strong> teams in <em>München</em>, see <a href=\"https://example.com/a\" \
         style=\"color: blue;\">my page</a>.</p><ul style=\"margin: 0px;\"><li>First</li>\
         <li>Second 简历</li></ul>"
            .as_bytes(),
    );
    assert_eq!(
        read(),
        "Led **two** teams in *München*, see [my page](https://example.com/a).\n\n- First\n- Second 简历"
    );
}

#[test]
fn the_text_of_google_docs_keeps_its_format() {
    copied(
        b"<meta charset='utf-8'><b style=\"font-weight:normal;\" id=\"docs-internal-guid-1\">\
          <p dir=\"ltr\"><span style=\"font-weight:400;font-style:normal;\">Led </span>\
          <span style=\"font-weight:700;font-style:normal;\">two</span>\
          <span style=\"font-weight:400;font-style:italic;\"> teams</span></p>\
          <ol><li dir=\"ltr\"><p dir=\"ltr\" role=\"presentation\"><span>First</span></p></li>\
          </ol></b>",
    );
    assert_eq!(read(), "Led **two** *teams*\n\n1. First");
}

#[test]
fn the_text_of_word_keeps_its_marks_and_links() {
    copied(
        "<html xmlns:o=\"urn:schemas-microsoft-com:office:office\"><head><meta \
         http-equiv=Content-Type content=\"text/html; charset=utf-8\"><meta name=Generator \
         content=\"Microsoft Word 15\"><!--[if gte mso 9]><xml><o:OfficeDocumentSettings>\
         </o:OfficeDocumentSettings></xml><![endif]--><style><!--p.MsoNormal {margin:0cm;}-->\
         </style></head><body lang=EN-US><!--StartFragment--><p class=MsoNormal>Led \
         <b>two</b> teams in\n<i>München</i>, see <a href=\"https://example.com/a\">my \
         page</a>.<o:p></o:p></p><p class=MsoNormal><o:p>&nbsp;</o:p></p>\
         <p class=MsoNormal>Next<o:p></o:p></p><!--EndFragment--></body></html>"
            .as_bytes(),
    );
    let text = read();
    assert!(
        text.starts_with("Led **two** teams in *München*, see [my page](https://example.com/a)."),
        "{text}"
    );
    assert!(text.ends_with("Next") && !text.contains("Mso"), "{text}");
}

/// `textutil` of macOS wrote this one from a rich text.
#[test]
fn the_text_that_macos_writes_keeps_its_format() {
    copied(
        "<!DOCTYPE html PUBLIC \"-//W3C//DTD HTML 4.01//EN\" \"http://www.w3.org/TR/html4/strict.dtd\">\n\
         <html>\n<head>\n<meta http-equiv=\"Content-Type\" content=\"text/html; charset=utf-8\">\n\
         <title></title>\n<meta name=\"Generator\" content=\"Cocoa HTML Writer\">\n\
         <style type=\"text/css\">\nul.ul1 {list-style-type: disc}\n</style>\n</head>\n<body>\n\
         <p class=\"p1\">Led <b>two</b> teams in <i>München</i>.</p>\n<ul class=\"ul1\">\n\
         <li class=\"li1\">First point</li>\n<li class=\"li1\">Second <b>point</b><b></b></li>\n\
         </ul>\n</body>\n</html>\n"
            .as_bytes(),
    );
    assert_eq!(
        read(),
        "Led **two** teams in *München*.\n\n- First point\n- Second **point**"
    );
}

#[test]
fn each_encoding_gives_the_right_letters_or_nothing() {
    let html = "<b>é 简</b>";
    let units = |unit: fn(u16) -> [u8; 2]| html.encode_utf16().flat_map(unit).collect::<Vec<_>>();
    let marked = |mark: &[u8], rest: &[u8]| [mark, rest].concat();
    for bytes in [
        html.as_bytes().to_vec(),
        marked(&[0xef, 0xbb, 0xbf], html.as_bytes()),
        marked(&[0xff, 0xfe], &units(u16::to_le_bytes)),
        marked(&[0xfe, 0xff], &units(u16::to_be_bytes)),
        marked(html.as_bytes(), b"\0rest"),
    ] {
        copied(&bytes);
        assert_eq!(clipboard_html().as_deref(), Some(html));
    }
    for broken in [&b"<b>\xe9</b>"[..], b"\xff\xfe\x00\xd8", b"\xff\xfe<"] {
        copied(broken);
        let text = clipboard_html().unwrap_or_default();
        assert!(RichText::from_html(&text).is_none(), "{text:?}");
    }
}

#[test]
fn a_clipboard_without_html_or_with_too_much_gives_nothing() {
    get(board(), c"clearContents");
    assert_eq!(clipboard_html(), None);
    copied_by_gpui("words", "{}");
    assert_eq!(clipboard_html(), None);
    copied(&vec![b'a'; MOST]);
    assert_eq!(clipboard_html().map(|html| html.len()), Some(MOST));
    copied(&vec![b'a'; MOST + 1]);
    assert_eq!(clipboard_html(), None);
}

#[test]
fn the_html_comes_beside_all_that_gpui_wrote() {
    let own = r#"{"type":"doc","content":[]}"#;
    copied_by_gpui("München", own);
    let count = get(board(), c"changeCount");
    add_clipboard_html("<p><b>München</b></p>");
    assert_eq!(get(board(), c"changeCount"), count);
    let hash = ClipboardString::text_hash("München").to_be_bytes();
    let has = |kind: &CStr| bytes(board(), kind).unwrap();
    assert_eq!(has(PLAIN), "München".as_bytes());
    assert_eq!(has(c"zed-text-hash"), hash);
    assert_eq!(has(c"zed-metadata"), own.as_bytes());
    assert_eq!(read(), "**München**");

    // The next copy without HTML leaves none of the old one.
    copied_by_gpui("next", own);
    add_clipboard_html("");
    assert_eq!(clipboard_html(), None);
}

#[gpui::test]
fn cmd_v_brings_the_format_into_a_long_text(cx: &mut TestAppContext) {
    let (field, cx) = field(cx);
    copied(
        b"<p>Led <b>two</b> <a href=\"https://example.com/a\">teams</a></p><ul><li>One</li></ul>",
    );
    cx.write_to_clipboard(gpui::ClipboardItem::new_string("Led two teams".into()));
    cx.simulate_keystrokes("cmd-v");
    assert_eq!(
        written(&field, cx),
        "Led **two** [teams](https://example.com/a)\n\n- One"
    );
    cx.simulate_keystrokes("cmd-a cmd-shift-v");
    assert_eq!(written(&field, cx), "Led two teams");
}

#[gpui::test]
fn a_copy_inside_the_app_wins_over_the_html(cx: &mut TestAppContext) {
    let (field, cx) = field(cx);
    cx.simulate_input("words");
    cx.simulate_keystrokes("cmd-a cmd-b cmd-c");
    copied(b"<p><i>other</i></p>");
    cx.simulate_keystrokes("cmd-a cmd-v");
    assert_eq!(written(&field, cx), "**words**");
}

#[gpui::test]
fn a_copy_of_a_long_text_takes_its_format_to_other_programs(cx: &mut TestAppContext) {
    const SAMPLE: &str = "<p>Led <strong>two <em>big</em></strong> teams in München 简历 &amp; <a \
                          href=\"https://a.example/?a=1&amp;b=2\">A</a></p><ul><li>One<ol><li>Two<ul>\
                          <li>Deep <em>one</em></li></ul></li></ol></li></ul><ol><li>Three</li><li>Four</li></ol>";
    let sample = RichText::from_html(SAMPLE).unwrap();
    let (field, cx) = field(cx);
    field.update(cx, |field, cx| {
        field.show(Some(&sample.to_doc(None)), cx);
    });
    let now = |cx: &mut VisualTestContext| {
        let doc = field.read_with(cx, |field, _| field.doc(None));
        RichText::from_doc(Some(&doc))
    };
    let of_others = || RichText::from_html(&clipboard_html().unwrap()).unwrap();
    assert_eq!(now(cx), sample);

    // The window of a test has a clipboard of its own, so GPUI writes its part
    // there. The same part goes to this one first, as in the real app.
    cx.simulate_keystrokes("cmd-a cmd-c");
    let item = cx.read_from_clipboard().unwrap();
    let (words, own) = (item.text().unwrap(), item.metadata().unwrap().clone());
    copied_by_gpui(&words, &own);
    cx.simulate_keystrokes("cmd-c");
    assert_eq!(cx.read_from_clipboard().unwrap(), item);
    let has = |kind: &CStr| String::from_utf8(bytes(board(), kind).unwrap()).unwrap();
    assert_eq!((has(PLAIN), has(c"zed-metadata")), (words.clone(), own));
    assert!(has(HTML).starts_with(LETTERS) && has(HTML).contains("München 简历 &amp; <a"));
    assert_eq!(of_others(), sample);

    // Back into the app: by its own document, and then as from another program.
    cx.simulate_keystrokes("cmd-a cmd-v");
    assert_eq!(now(cx), sample);
    cx.write_to_clipboard(gpui::ClipboardItem::new_string(words));
    cx.simulate_keystrokes("cmd-a cmd-v");
    assert_eq!(now(cx), sample);

    // A cut writes the same.
    get(board(), c"clearContents");
    cx.simulate_keystrokes("cmd-a cmd-x");
    assert_eq!(of_others(), sample);
    assert_eq!(written(&field, cx), "");
}

/// What TextEdit puts there.
fn copied_as_rtf(rtf: &[u8], words: &str) {
    get(board(), c"clearContents");
    assert!(add(board(), RTF, rtf) && add(board(), PLAIN, words.as_bytes()));
}

#[test]
fn html_comes_before_rtf_and_rtf_before_the_words() {
    copied_as_rtf(br"{\rtf1 {\b rtf}}", "words");
    assert_eq!(read(), "**rtf**");
    assert!(add(board(), HTML, b"<i>html</i>"));
    assert_eq!(read(), "*html*");
    for broken in [&b"no rtf"[..], br"{\rtf1 {\b cut"] {
        copied_as_rtf(broken, "words");
        assert_eq!(clipboard_html(), None);
    }
}

#[gpui::test]
fn cmd_v_brings_the_format_of_an_rtf_into_a_long_text(cx: &mut TestAppContext) {
    let (field, cx) = field(cx);
    // Broken RTF leaves the words.
    cx.write_to_clipboard(gpui::ClipboardItem::new_string("the plain words".into()));
    copied_as_rtf(include_bytes!("rtf/samples/cut.rtf"), "the plain words");
    cx.simulate_keystrokes("cmd-v");
    assert_eq!(written(&field, cx), "the plain words");

    let sample = include_bytes!("rtf/samples/list_goes_on.rtf");
    copied_as_rtf(sample, "the plain words");
    cx.simulate_keystrokes("cmd-a cmd-shift-v");
    assert_eq!(written(&field, cx), "the plain words");
    // A copy inside the app wins.
    cx.simulate_keystrokes("cmd-a cmd-b cmd-c");
    copied_as_rtf(br"{\rtf1 {\i rtf}}", "rtf");
    cx.simulate_keystrokes("cmd-a cmd-v");
    assert_eq!(written(&field, cx), "**the plain words**");

    copied_as_rtf(sample, "the plain words");
    cx.write_to_clipboard(gpui::ClipboardItem::new_string("the plain words".into()));
    cx.simulate_keystrokes("cmd-a cmd-v");
    assert_eq!(
        written(&field, cx),
        "3. three\n4. four\n\nbetween\n\n5. five"
    );
}
