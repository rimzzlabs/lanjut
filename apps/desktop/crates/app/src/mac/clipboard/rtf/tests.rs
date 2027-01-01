//! The samples hold invented words. `text_*.rtf` are what a text view of
//! macOS, as in TextEdit, copied to a clipboard of a test. The others are
//! written by hand.

use lanjut_core::markdown::to_markdown;
use lanjut_core::rich_edit::RichText;

use super::*;

fn read(rtf: &[u8]) -> String {
    let html = to_html(rtf).expect("the RTF");
    let rich = RichText::from_html(&html).expect("words");
    to_markdown(Some(&rich.to_doc(None)))
}

#[test]
fn the_text_of_a_text_view_keeps_its_format() {
    let text = "**Heading**\n\nLed **two** and *both* ***styles*** in München 简历 👩\u{200d}💻, see \
                [my](https://a.example/?a=1&b=2) [**page**](https://a.example/?a=1&b=2). Soft line\n\n\
                - One\n  - Two\n    - **Three**\n- End\n\n4. Four\n   1. Inner\n5. Five\n\nAfter";
    assert_eq!(read(include_bytes!("samples/text_view.rtf")), text);
    // The picture is left out, and the rest stays.
    let with_picture = include_bytes!("samples/text_view_with_picture.rtf");
    assert_eq!(read(with_picture), text);
}

/// A text view that drew the text takes "◦" and "▪" from another font, so the
/// marker is in three parts.
#[test]
fn a_marker_in_another_font_goes_too() {
    assert_eq!(
        read(include_bytes!("samples/text_edit.rtf")),
        "**Zitronenkuchen heading**\n\nLed **two** and *three* teams in München 简历 👩\u{200d}💻, see \
         [my page](https://a.example/?a=1&b=2).\n\nAfter one empty line\n\n- One\n  - Two\n    - \
         **Three**\n- End\n\n4. Four\n5. Five\n\nLast line"
    );
}

#[test]
fn the_lists_of_word_lose_their_written_marks() {
    assert_eq!(
        read(include_bytes!("samples/word.rtf")),
        "Led **two** teams soft\n\n- One\n  - Two\n\n4. Four\n   1. Letter a\n5. Five\n   1. Again a\n\n\
         After [mail](mailto:a@example.com) {x} <b>"
    );
}

#[test]
fn a_table_gives_a_line_for_each_cell_as_html_does() {
    let table = read(include_bytes!("samples/table.rtf"));
    assert_eq!(table, "A1\n\n**B1**\n\nA2\n\nB2\n\nafter");
    let html = "<table><tr><td><p>A1</p></td><td><p><b>B1</b></p></td></tr><tr><td><p>A2</p></td>\
                <td><p>B2</p></td></tr></table><p>after</p>";
    let html = RichText::from_html(html).unwrap();
    assert_eq!(to_markdown(Some(&html.to_doc(None))), table);
}

#[test]
fn no_file_and_no_unsafe_link_comes_in() {
    let html = to_html(include_bytes!("samples/pictures.rtf")).unwrap();
    // The sign stands for the picture, and "c" and "bad" for the two fields.
    assert_eq!(html, "<p>a  b ¬cbad</p>");
    assert_eq!(
        read(include_bytes!("samples/links.rtf")),
        "js file [odd](https://a.example/)"
    );
}

#[test]
fn a_broken_or_very_large_rtf_gives_nothing() {
    for broken in [
        &b""[..],
        b"words",
        b"{\\rtf1 {\\b x",
        b"{\\rtf",
        b"{\\rtf1\xff\x00",
    ] {
        assert_eq!(to_html(broken), None, "{broken:?}");
    }
    assert_eq!(to_html(include_bytes!("samples/cut.rtf")), None);
    let of = |size: usize| {
        let (start, end) = (&b"{\\rtf1 "[..], &b"}"[..]);
        [start, &vec![b'a'; size - start.len() - end.len()], end].concat()
    };
    assert!(to_html(&of(MOST)).is_some());
    assert_eq!(to_html(&of(MOST + 1)), None);
    let deep = [&b"{\\rtf1 "[..], &[b'{'; 100_000], b"x", &[b'}'; 100_001]].concat();
    assert_eq!(to_html(&deep).as_deref(), Some("<p>x</p>"));
}

/// The reader of macOS does not come back from some of these by itself.
#[test]
fn a_damaged_rtf_never_holds_the_app() {
    let good = include_bytes!("samples/text_view.rtf");
    let table = br"{\rtf1{\*\expandedcolortbl;;\cssrgb\c0 x}";
    assert_eq!(to_html(table), None);
    for at in (0..good.len()).step_by(37) {
        assert_eq!(to_html(&good[..at]), None);
        let mut wrong = good.to_vec();
        wrong[at] = b"{}\\\xff"[at % 4];
        if let Some(html) = to_html(&wrong) {
            let _ = RichText::from_html(&html);
        }
    }
}

#[test]
fn only_the_groups_that_count_go_to_macos() {
    let kept = |rtf: &[u8]| needed(rtf).map(|rtf| String::from_utf8(rtf).unwrap());
    for (rtf, left) in [
        (
            &br"{\rtf1{\colortbl;\red1;}{\*\expandedcolortbl;{a}}\b\cf2 x\}{\pict 00{\*\b y}}z}rest"[..],
            r"{\rtf1 \b x\}z}",
        ),
        (br"{\rtf1 a\expandedcolortbl b\*\listtable c}", r"{\rtf1 ab\*c}"),
        (br"{\rtf1 {\*\own a}{\own b}{\*\fldinst c}\u-10 ?}", r"{\rtf1 {b}{\*\fldinst c}\u-10 ?}"),
        // The bytes of a picture can hold any letter.
        (br"{\rtf1 a{\pict\bin4 }}{{}b}", r"{\rtf1 ab}"),
    ] {
        assert_eq!(kept(rtf).as_deref(), Some(left));
    }
    for broken in [
        &br"{\rtf1 a\bin4 }}{{}"[..],
        br"{\rtf1{\pict\bin99999999999999999999 }}",
        br"{\rtf1{\pict\bin99 }}",
        br"{\rtf1{\pict\bin-1 }}",
        br"{\rtf1 a\",
    ] {
        assert_eq!(kept(broken), None);
    }
    let picture = [&b"{\\rtf1 a{\\pict "[..], &vec![b'0'; MOST], b"}}"].concat();
    assert_eq!(to_html(&picture).as_deref(), Some("<p>a</p>"));
}

fn item(words: &str, lists: &[(usize, bool, usize)]) -> Run {
    Run {
        text: format!("\t*\t{words}\n"),
        lists: lists
            .iter()
            .map(|(id, numbered, first)| List {
                id: *id,
                numbered: *numbered,
                first: *first,
            })
            .collect(),
        ..Run::default()
    }
}

#[test]
fn a_list_goes_on_after_another_one_and_starts_again_in_the_next_item() {
    let (outer, inner, other) = ((1, true, 2), (2, true, 1), (3, false, 1));
    let html = written(&[
        item("a", &[outer]),
        item("b", &[outer, inner]),
        item("c", &[outer, inner]),
        item("d", &[outer]),
        item("e", &[outer, inner]),
        item("f", &[other]),
        item("g", &[outer]),
    ]);
    assert_eq!(
        html,
        "<ol start=\"2\"><li>a</li><ol start=\"1\"><li>b</li><li>c</li></ol><li>d</li>\
         <ol start=\"1\"><li>e</li></ol></ol><ul><li>f</li></ul><ol start=\"4\"><li>g</li></ol>"
    );
}

#[test]
fn a_tab_in_the_words_of_an_item_stays() {
    for (text, numbered, rest) in [
        ("\t•\tOne\ttwo", false, "One\ttwo"),
        ("•\tOne", false, "One"),
        ("12.\tOne", true, "One"),
        ("One\ttwo", false, "One\ttwo"),
        (
            "\tMore than a marker\ttwo",
            false,
            "More than a marker\ttwo",
        ),
    ] {
        assert_eq!(without_marker(text, numbered), rest);
    }
}

#[test]
fn letters_of_html_stay_letters() {
    let html = written(&[Run {
        text: "a <b> & \"c\"\u{2028}d\u{7}\u{fffc}".into(),
        href: Some("https://a.example/\"><i>&".into()),
        ..Run::default()
    }]);
    assert_eq!(
        html,
        "<p><a href=\"https://a.example/&quot;&gt;&lt;i&gt;&amp;\">a &lt;b&gt; &amp; \
         &quot;c&quot;<br>d</a></p>"
    );
}
