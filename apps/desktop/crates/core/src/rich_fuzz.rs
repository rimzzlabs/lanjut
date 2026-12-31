//! Random HTML and random edits. Whatever comes, a text has a row for each
//! line and a style for each letter, and nothing panics. `settle` checks the
//! rule after each edit in a test.

use std::ops::Range;

use crate::rich_edit::{Kind, Mark, RichText, Style};

/// A small generator, so that a failure comes back with the same seed.
struct Dice(u64);

impl Dice {
    fn roll(&mut self, sides: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        usize::try_from(self.0 >> 33).unwrap_or(0) % sides.max(1)
    }

    fn pick<'a>(&mut self, from: &[&'a str]) -> &'a str {
        from[self.roll(from.len())]
    }

    fn text(&mut self, parts: &[&str], most: usize) -> String {
        (0..self.roll(most)).map(|_| self.pick(parts)).collect()
    }

    fn place(&mut self, rich: &RichText) -> usize {
        let mut at = self.roll(rich.len() + 1);
        while !rich.text().is_char_boundary(at) {
            at -= 1;
        }
        at
    }

    fn range(&mut self, rich: &RichText) -> Range<usize> {
        let (a, b) = (self.place(rich), self.place(rich));
        a.min(b)..a.max(b)
    }
}

const HTML: [&str; 53] = [
    "<p style='mso-list:l0 level1 lfo1'>",
    "<p style='mso-list:l0 level3 lfo1'>",
    "<span style='mso-list:Ignore'>",
    "3.",
    "<ol start=7>",
    "<p>",
    "</p>",
    "<ul>",
    "</ul>",
    "<ol>",
    "</ol>",
    "<li>",
    "</li>",
    "<b>",
    "</b>",
    "<i>",
    "</i>",
    "<br>",
    "<div>",
    "</div>",
    "<table>",
    "<tr>",
    "<td>",
    "</td>",
    "</tr>",
    "</table>",
    "<a href=\"a.dev\">",
    "<a href='",
    "</a>",
    "<",
    ">",
    "&",
    ";",
    "&#10;",
    "&#xA;",
    "&#13;",
    "&#x2028;",
    "&#0;",
    "&#xFFFFFFFFF;",
    "&#xD800;",
    "&nbsp;",
    "&amp;",
    "\n",
    "\r\n",
    "\t",
    " ",
    "é",
    "字",
    "👩‍💻",
    "word",
    "<!--",
    "-->",
    "<style>",
];
const TYPED: [&str; 18] = [
    "a",
    " ",
    "- ",
    "1. ",
    "9999999999. ",
    "**",
    "*",
    "__",
    "_",
    "\n",
    "\r",
    "\r\n",
    "é",
    "👩‍💻",
    "字",
    "lanjut.org ",
    "(a@b.co) ",
    "\u{2028}",
];

fn holds(rich: &RichText, seed: u64) {
    let lines = rich.text.matches('\n').count() + 1;
    assert_eq!(rich.rows.len(), lines, "seed {seed}");
    assert_eq!(rich.styles.len(), rich.text.len(), "seed {seed}");
    // What is saved is what is there.
    let read = RichText::from_doc(Some(&rich.to_doc(None)));
    let printed = rich.text.replace('\u{0}', "");
    assert_eq!(read.text.replace('\u{0}', ""), printed, "seed {seed}");
    for line in 0..=rich.len() {
        if rich.text.is_char_boundary(line) {
            rich.is_kind(&(line..line), Kind::Bullet);
        }
    }
}

fn edit(rich: &mut RichText, dice: &mut Dice) {
    let range = dice.range(rich);
    let style = Style::default();
    match dice.roll(12) {
        0..=3 => {
            let words = dice.text(&TYPED, 4);
            let before = rich.len();
            rich.replace(range.clone(), &words, &style);
            let caret = rich.len() + range.end - before;
            if rich.typed(caret).is_none() {
                rich.link_word(caret);
            }
        }
        4 => {
            rich.enter(range, &style);
        }
        5 => {
            rich.back(range.start);
        }
        6 => {
            rich.sink(&range);
        }
        7 => {
            rich.lift(&range);
        }
        8 => rich.toggle_kind(&range, Kind::Bullet),
        9 => rich.toggle_kind(&range, Kind::Number),
        10 => rich.toggle(range, Mark::Bold),
        _ => {
            let html = dice.text(&HTML, 20);
            if let Some(mut other) = RichText::from_html(&html) {
                other.link_addresses();
                rich.paste(range, &other);
            }
            let copied = dice.range(rich);
            let part = rich.slice(copied);
            let at = dice.place(rich);
            rich.paste(at..at, &part);
        }
    }
}

#[test]
fn random_html_gives_a_whole_text() {
    for seed in 0..6000 {
        if let Some(rich) = RichText::from_html(&Dice(seed).text(&HTML, 40)) {
            holds(&rich, seed);
        }
    }
}

#[test]
fn random_edits_keep_a_whole_text() {
    for seed in 0..400 {
        let mut dice = Dice(seed);
        let mut rich = RichText::default();
        for _ in 0..40 {
            edit(&mut rich, &mut dice);
            if rich.len() > 2000 {
                rich = RichText::default();
            }
            holds(&rich, seed);
        }
    }
}
