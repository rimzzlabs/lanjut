//! The lists of Word in the HTML that it copies. Word writes no `ul` and no
//! `ol`: an item is a paragraph with `mso-list:l0 level1 lfo1` in its style,
//! and its dot or number stands in the text, in a span with `mso-list:Ignore`.

use std::sync::Arc;

use serde_json::{Value, json};

use crate::rich_edit::Kind;

/// Word has nine levels. More of them is a broken file.
const DEEPEST: u32 = 9;

/// The level of an item, from the `mso-list` of its paragraph.
pub fn level_of(list: &str) -> Option<u32> {
    let mut parts = list.split_ascii_whitespace();
    let level: u32 = parts.find_map(|part| part.strip_prefix("level")?.parse().ok())?;
    Some(level.min(DEEPEST))
}

/// Whether a font draws signs where its text has letters.
pub fn is_sign_font(family: &str) -> bool {
    ["symbol", "wingdings", "webdings"]
        .iter()
        .any(|name| family.contains(name))
}

/// The attributes of a numbered list that does not start at 1, as the web's
/// editor writes them.
pub fn starts_at(first: u64) -> Option<Arc<Value>> {
    (first != 1).then(|| Arc::new(json!({ "start": first, "type": null })))
}

/// What Word printed before an item.
pub struct Marker {
    pub text: String,
    /// Its letters are signs: "Ø" is an arrow in Wingdings.
    pub is_sign: bool,
    /// How many elements were open around it.
    pub depth: usize,
}

impl Marker {
    fn kind(&self) -> Kind {
        let text = self.text.trim();
        // The hollow dot of Word is an "o" in Courier New.
        let is_number = !self.is_sign && text != "o" && text.contains(char::is_alphanumeric);
        if is_number {
            Kind::Number
        } else {
            Kind::Bullet
        }
    }

    /// The number, which is the last one in "2.3.".
    fn number(&self) -> Option<u64> {
        let mut parts = self.text.rsplit(|c: char| !c.is_ascii_alphanumeric());
        parts.find(|part| !part.is_empty())?.parse().ok()
    }
}

/// The lists that are open at the last item.
#[derive(Default)]
pub struct Lists(Vec<(u32, Kind)>);

impl Lists {
    pub fn clear(&mut self) {
        self.0.clear();
    }

    /// The kind and the level of the next item, and the attributes of the list
    /// that it starts. A copy can begin inside a list and skip a level, so the
    /// level counts the lists that are there.
    pub fn next(&mut self, level: u32, marker: &Marker) -> (Kind, usize, Option<Arc<Value>>) {
        let kind = marker.kind();
        while self.0.last().is_some_and(|(open, _)| *open > level) {
            self.0.pop();
        }
        let goes_on = self.0.last() == Some(&(level, kind));
        if !goes_on {
            self.0.retain(|(open, _)| *open < level);
            self.0.push((level, kind));
        }
        let first = marker
            .number()
            .filter(|_| !goes_on && kind == Kind::Number)
            .and_then(starts_at);
        (kind, self.0.len(), first)
    }
}

/// What the reader of HTML keeps for the items of Word.
#[derive(Default)]
pub struct Word {
    /// The level that the block gives.
    pub level: Option<u32>,
    /// Whether the last font draws signs.
    pub is_sign: bool,
    /// The marker that is open.
    pub marker: Option<Marker>,
    pub lists: Lists,
    /// How many lines there were after the last item.
    pub after: usize,
}

#[cfg(test)]
mod tests {
    use crate::rich_edit::{Kind, RichText};

    /// Copied from Word 16.0.17628 and from LibreOffice Writer 7.6.2.1, with
    /// invented words. Only the part between the marks of the fragment is kept.
    const WORD: &str = include_str!("../tests/fixtures/paste/word.html");
    const WRITER: &str = include_str!("../tests/fixtures/paste/writer.html");

    /// What the web's editor makes of the same HTML of Writer.
    const WRITER_ON_THE_WEB: &str = include_str!("../tests/fixtures/paste/writer.web.json");

    /// Only Word has this part, with "1.", "a.", and "i.".
    const OUTLINE: [(Kind, usize, usize, &str); 5] = [
        (Kind::Paragraph, 0, 1, "A line before the outline."),
        (Kind::Number, 1, 1, "Open the gate"),
        (Kind::Number, 2, 1, "Lift the latch"),
        (Kind::Number, 3, 1, "Oil the hinge"),
        (Kind::Number, 1, 1, "Close the gate"),
    ];

    fn read(html: &str) -> RichText {
        RichText::from_html(html).unwrap()
    }

    fn rows(html: &str) -> Vec<(Kind, usize, usize, String)> {
        let rich = read(html);
        rich.lines()
            .map(|(at, row)| (row.kind, row.level, row.start(), rich.text()[at].to_owned()))
            .collect()
    }

    /// An item in the form that Word writes.
    fn item(level: u32, font: &str, marker: &str, words: &str) -> String {
        format!(
            "<p class=MsoListParagraph style='margin-left:36.0pt;mso-list:l0 level{level}\nlfo1'>\
             <![if !supportLists]><span style='font-family:{font}'><span \
             style='mso-list:Ignore'>{marker}<span style='font:7.0pt \"Times New \
             Roman\"'>&nbsp;&nbsp; </span></span></span><![endif]>{words}<o:p></o:p></p>\n"
        )
    }

    #[test]
    fn a_level_past_the_ninth_is_the_ninth() {
        let html = item(9, "Symbol", "·", "Nine") + &item(12, "Symbol", "·", "Twelve");
        let read = rows(&html);
        assert_eq!((read[0].1, read[1].1), (1, 1), "{read:?}");
    }

    #[test]
    fn the_lists_of_writer_are_those_of_the_web() {
        let web = serde_json::from_str(WRITER_ON_THE_WEB).unwrap();
        assert_eq!(read(WRITER), RichText::from_doc(Some(&web)));
    }

    #[test]
    fn the_lists_of_word_are_those_of_writer() {
        let (word, writer) = (read(WORD), read(WRITER));
        let start = word.text().find(OUTLINE[0].3).unwrap();
        let end = word.text().find("A line before the third step.").unwrap();
        assert_eq!(word.slice(0..start), writer.slice(0..start));
        assert_eq!(
            word.slice(end..word.len()),
            writer.slice(start..writer.len())
        );
        let outline = OUTLINE.map(|(kind, level, start, words)| (kind, level, start, words.into()));
        assert_eq!(rows(WORD)[12..17], outline);
    }

    #[test]
    fn a_letter_in_a_font_of_signs_is_a_dot() {
        for (font, marker, kind) in [
            ("Wingdings", "Ø", Kind::Bullet),
            ("Wingdings", "v", Kind::Bullet),
            ("Symbol", "·", Kind::Bullet),
            ("\"Courier New\"", "o", Kind::Bullet),
            ("Calibri", "–", Kind::Bullet),
            ("Calibri", "<img src=x>", Kind::Bullet),
            ("Calibri", "(1)", Kind::Number),
            ("Calibri", "a)", Kind::Number),
            ("Calibri", "iv.", Kind::Number),
            ("SimSun", "一、", Kind::Number),
        ] {
            let html = item(1, font, marker, "words");
            assert_eq!(rows(&html), [(kind, 1, 1, "words".into())], "{marker}");
        }
    }

    #[test]
    fn a_copy_can_begin_inside_a_list_and_skip_a_level() {
        let html = [
            item(2, "Calibri", "2.3.", "a"),
            item(2, "Calibri", "2.4.", "b"),
            item(1, "Calibri", "3.", "c"),
            item(3, "Symbol", "·", "d"),
            item(3, "Symbol", "·", "e"),
            item(1, "Symbol", "·", "f"),
        ];
        assert_eq!(
            rows(&html.concat()),
            [
                (Kind::Number, 1, 3, "a".into()),
                (Kind::Number, 1, 1, "b".into()),
                (Kind::Number, 1, 3, "c".into()),
                (Kind::Bullet, 2, 1, "d".into()),
                (Kind::Bullet, 2, 1, "e".into()),
                (Kind::Bullet, 1, 1, "f".into()),
            ]
        );
    }

    #[test]
    fn a_paragraph_with_no_mark_of_word_stays() {
        for words in ["· one", "- one", "1. one", "o one"] {
            let html = format!("<p class=MsoNormal style='mso-list:none'>{words}</p>");
            assert_eq!(rows(&html), [(Kind::Paragraph, 0, 1, words.into())]);
        }
        let between = [
            &item(1, "Calibri", "1.", "a"),
            "<p>b</p>",
            &item(1, "Calibri", "2.", "c"),
        ];
        let kinds: Vec<_> = rows(&between.concat())
            .into_iter()
            .map(|row| (row.0, row.2))
            .collect();
        assert_eq!(
            kinds,
            [(Kind::Number, 1), (Kind::Paragraph, 1), (Kind::Number, 2)]
        );
    }

    /// Written by hand in the known form of each program.
    #[test]
    fn real_lists_stay_right() {
        let docs = "<b style=\"font-weight:normal;\" id=\"docs-internal-guid-1\"><ul><li dir=\"ltr\" \
                    style=\"list-style-type:disc\" aria-level=\"1\"><p dir=\"ltr\"><span \
                    style=\"font-weight:700\">a</span></p></li><ul><li aria-level=\"2\"><p>b</p></li>\
                    </ul></ul></b>";
        assert_eq!(
            rows(docs),
            [
                (Kind::Bullet, 1, 1, "a".into()),
                (Kind::Bullet, 2, 1, "b".into())
            ]
        );
        let browser = "<ol start=\"3\">\n<li>a</li>\n<li>b</li>\n</ol><ol><li>c</li></ol>";
        assert_eq!(rows(browser)[0].2, 3);
        // Word writes this form when it saves a page for the web.
        let page = "<ul type=disc><li class=MsoNormal style='mso-list:l0 level1 lfo1'>a</li></ul>";
        assert_eq!(rows(page), [(Kind::Bullet, 1, 1, "a".into())]);
    }

    #[test]
    fn a_broken_item_keeps_the_words_after_it() {
        let open =
            "<p style='mso-list:l0 level1 lfo1'><span style='mso-list:Ignore'>1.<p>words</p>";
        let last = rows(open).pop().unwrap();
        assert_eq!((last.0, last.3.as_str()), (Kind::Paragraph, "words"));
        let mut deep = String::new();
        for level in 1..4000 {
            deep += &item(level, "Symbol", "·", "a");
        }
        deep += &item(u32::MAX, "Calibri", "99999999999999999999999.", "b");
        assert_eq!(read(&deep).lines().count(), 4000);
    }
}
