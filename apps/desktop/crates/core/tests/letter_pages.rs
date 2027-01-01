//! The pages, the PDF, the `.docx`, and the text of a cover letter, against the
//! files that the web app makes (`scripts/generate-letter-page-fixtures.ts`).

mod common;

use std::collections::BTreeMap;
use std::io::{Cursor, Read};

use common::{hash_of, lines, matches_hash, resume, text};
use lanjut_core::docx::letter_to_docx;
use lanjut_core::import::read_pdf;
use lanjut_core::layout::{letter_pages, letter_pages_on_screen, letter_pages_to_edit};
use lanjut_core::letter::Letter;
use lanjut_core::letter_view::{field_at, is_blank, is_optional, letter_to_text, on_page, opened};
use lanjut_core::letter_words::{LetterField, ResolvedLetter};
use lanjut_core::markdown::from_markdown;
use lanjut_core::model::Resume;
use lanjut_core::pdf::letter_to_pdf;
use lanjut_core::rich_edit::{RichText, Style};
use lanjut_core::scene::{Mark, Scene};
use lanjut_core::templates::Template;
use serde_json::Value;

type Letters = BTreeMap<String, Letter>;

fn letters() -> (Letters, Value, Vec<Value>) {
    let mut found = lines("letter-pages");
    let cases = found.split_off(1);
    let head = found.remove(0);
    let letters = serde_json::from_value(head["letters"].clone()).unwrap();
    (letters, head["looks"].clone(), cases)
}

fn resume_of(case: &Value, looks: &Value) -> Resume {
    let resume = resume(text(case, "language"));
    let mut value = serde_json::to_value(resume).unwrap();
    value["templateId"] = case["template"].clone();
    if let Some(look) = case["look"].as_str() {
        for (key, set) in looks[look].as_object().unwrap() {
            value[key] = set.clone();
        }
    }
    serde_json::from_value(value).unwrap()
}

/// A line of a page: its left edge, its baseline, its letters, its right edge.
struct Printed {
    x: f32,
    y: f32,
    words: String,
    right: f32,
}

/// The lines of a page as the script reads them from a PDF.
fn printed(scene: &Scene) -> Vec<Printed> {
    let mut found: Vec<Printed> = Vec::new();
    for mark in &scene.marks {
        let Mark::Text {
            x, y, text, glyphs, ..
        } = mark
        else {
            continue;
        };
        let start = glyphs.first().map_or(0, |glyph| glyph.text.start);
        let end = glyphs.last().map_or(0, |glyph| glyph.text.end);
        let words: String = text[start..end].split_whitespace().collect();
        if words.is_empty() {
            continue;
        }
        let right = x + glyphs.last().map_or(0.0, |glyph| glyph.x + glyph.advance);
        match found.iter_mut().find(|line| (line.y - y).abs() < 0.6) {
            Some(line) => {
                line.x = line.x.min(*x);
                line.words += &words;
                line.right = line.right.max(right);
            }
            None => found.push(Printed {
                x: *x,
                y: *y,
                words,
                right,
            }),
        }
    }
    found
}

/// The first line where the pages differ, if there is one.
fn first_difference(
    own: &[Vec<Printed>],
    web: &[Vec<(f32, f32, String)>],
) -> Option<(usize, usize)> {
    for (page, (own, web)) in own.iter().zip(web).enumerate() {
        for at in 0..own.len().max(web.len()) {
            let words = own.get(at).map(|line| &line.words);
            if words != web.get(at).map(|line| &line.2) {
                return Some((page, at));
            }
        }
    }
    None
}

/// The PDF of the web app has lines of 687 px, and its screen has lines of 688
/// px. The desktop app draws one page for both, with the lines of the screen.
/// So a line can break later here, only when it is wider than 687 px.
const WEB_RIGHT: f32 = 53.0 + 687.0;

#[test]
fn every_line_is_on_the_page_where_the_web_prints_it() {
    let (letters, looks, cases) = letters();
    let (mut same, mut wider, mut others) = (0, 0, Vec::new());
    for case in &cases {
        let resume = resume_of(case, &looks);
        let letter = ResolvedLetter::of(&letters[text(case, "letter")], &resume);
        let pages = letter_pages(&letter, &resume, Template::of(&resume));
        let look = case["look"].as_str().unwrap_or("");
        let keys = ["letter", "language", "template"].map(|key| text(case, key));
        let name = format!("{} {look}", keys.join(" "));
        let own: Vec<_> = pages.iter().map(printed).collect();
        let web: Vec<Vec<(f32, f32, String)>> =
            serde_json::from_value(case["pages"].clone()).unwrap();
        assert_eq!(own.len(), web.len(), "{name}: the count of the pages");
        let all: String = own.iter().flatten().map(|line| &*line.words).collect();
        let expected: String = web.iter().flatten().map(|line| &*line.2).collect();
        assert_eq!(all, expected, "{name}");

        let difference = first_difference(&own, &web);
        match difference {
            None => same += 1,
            Some((page, at)) if own[page][at].right > WEB_RIGHT => wider += 1,
            Some(_) => others.push(name.clone()),
        }
        let end = difference.unwrap_or((usize::MAX, 0));
        for (page, (own, web)) in own
            .iter()
            .zip(&web)
            .enumerate()
            .take_while(|(page, _)| *page <= end.0)
        {
            let count = if page == end.0 { end.1 } else { own.len() };
            for at in 0..count {
                let place = format!("{name}, page {page}, {}", web[at].2);
                // Its number stands further left here, as on the screen of the web.
                let room = if web[at].2.starts_with("10.") {
                    9.0
                } else {
                    3.1
                };
                assert!((own[at].x - web[at].0).abs() < room, "{place}: x");
                let Some(before) = at.checked_sub(1) else {
                    // The PDF of the web puts the rest of the space between two
                    // blocks at the top of the next page. Its screen does not.
                    let rest = if name.starts_with("points") {
                        16.0
                    } else {
                        1.5
                    };
                    let more = web[at].1 - own[at].y;
                    assert!(-1.5 < more && more < rest, "{place}: y");
                    continue;
                };
                // The PDF of the web app rounds the height of each text up.
                let step = own[at].y - own[before].y;
                let more = (web[at].1 - web[before].1) - step;
                // A wide number or bullet has no room beside its list item in it,
                // and the item takes the height of two lines.
                let is_wide = look == "loose" || resume.language == "zh";
                let after_marker = web[before].2.starts_with("10.")
                    || (web[before].2.starts_with(['1', '2', '•']) && is_wide);
                assert!(
                    more.abs() < 2.1 || (after_marker && more < 38.0),
                    "{place}: {more}"
                );
            }
        }
    }
    println!("{same} same, {wider} with a wider line, others {others:?}");
    // The contacts of one header.
    assert_eq!(others, ["template zh segar "]);
    assert_eq!(same + wider + others.len(), 281);
    assert!(same >= 206, "{same}");
}

fn part(file: &[u8], name: &str) -> String {
    let mut zip = zip::ZipArchive::new(Cursor::new(file)).unwrap();
    let mut part = String::new();
    let mut found = zip.by_name(name).unwrap();
    found.read_to_string(&mut part).unwrap();
    part
}

#[test]
fn the_text_and_the_docx_are_those_of_the_web() {
    let (letters, ..) = letters();
    let mut count = 0;
    for case in lines("letter-files") {
        let (letter, language) = (text(&case, "letter"), text(&case, "language"));
        let name = format!("{letter}.{language}");
        let resume = resume(language);
        let letter = ResolvedLetter::of(&letters[letter], &resume);
        assert_eq!(
            letter_to_text(&letter, &resume),
            text(&case, "text"),
            "{name}"
        );
        let file = letter_to_docx(&letter, &resume).unwrap();
        let document = part(&file, "word/document.xml");
        let start = document.find("<w:body>").unwrap() + "<w:body>".len();
        let body = &document[start..document.rfind("<w:sectPr>").unwrap()];
        let file_name = format!("{name}.xml");
        assert!(
            matches_hash("letter-docx", &file_name, body, text(&case, "body")),
            "{name}"
        );
        let lists = part(&file, "word/numbering.xml");
        let file_name = format!("{name}.lists");
        assert!(
            matches_hash("letter-docx", &file_name, &lists, text(&case, "lists")),
            "{name}"
        );
        let rels = part(&file, "word/_rels/document.xml.rels");
        assert_eq!(hash_of(&rels), text(&case, "rels"), "{name}");
        count += 1;
    }
    assert_eq!(count, 84);
}

const FIELDS: [LetterField; 10] = [
    LetterField::Date,
    LetterField::Name,
    LetterField::Role,
    LetterField::Company,
    LetterField::Address,
    LetterField::Subject,
    LetterField::Greeting,
    LetterField::Body,
    LetterField::Closing,
    LetterField::Signature,
];

fn stored(name: &str) -> Letter {
    letters().0.remove(name).unwrap()
}

/// The fields that have a place on the pages, each one once.
fn places(pages: &[Scene]) -> Vec<LetterField> {
    let mut found = Vec::new();
    for spot in pages.iter().flat_map(|page| &page.spots) {
        // Nothing of the header is a text of the letter.
        let field = field_at(&spot.place).expect("only texts of the letter");
        if !found.contains(&field) {
            found.push(field);
        }
    }
    found
}

#[test]
fn every_text_has_one_place_on_the_page_also_in_an_empty_letter() {
    let empty = stored("empty");
    let mut named = empty.clone();
    named.recipient.company = "Northwind".into();
    let full = stored("template");
    for template in Template::ALL {
        for (letter, is_named) in [(&empty, false), (&named, true), (&full, true)] {
            let mut resume = Resume::blank("Mine");
            resume.template_id = template.id().into();
            let letter = ResolvedLetter::of(letter, &resume);
            let sheets = letter_pages_to_edit(&letter, &resume, template);
            let mut found = places(&sheets.pages);
            found.sort_by_key(|field| FIELDS.iter().position(|other| other == field));
            assert_eq!(found, FIELDS, "{template:?}");
            let is_empty = is_blank(&letter, LetterField::Body);
            assert_eq!(sheets.hints.is_some(), is_empty);
            if is_empty {
                let spots = sheets.pages.iter().flat_map(|page| &page.spots);
                assert_eq!(spots.count(), 10, "{template:?}");
                assert_eq!(is_optional(&letter, LetterField::Name), is_named);
            }
        }
    }
}

#[test]
fn a_complete_letter_draws_the_same_page_while_a_person_edits_it() {
    let resume = resume("en");
    let mut letter = stored("list");
    letter.recipient.role = "Lead".into();
    letter.recipient.address = "Berlin".into();
    let letter = ResolvedLetter::of(&letter, &resume);
    for template in Template::ALL {
        let screen = letter_pages_on_screen(&letter, &resume, template);
        let sheets = letter_pages_to_edit(&letter, &resume, template);
        assert_eq!(screen.len(), sheets.pages.len());
        for (one, other) in screen.iter().zip(&sheets.pages) {
            assert_eq!((&one.marks, &one.links), (&other.marks, &other.links));
        }
        assert!(sheets.hints.is_none());
    }
}

/// The room of an empty body is the room of its hints.
#[test]
fn the_hints_stand_between_the_greeting_and_the_closing() {
    for language in ["en", "zh"] {
        let resume = resume(language);
        let mut letter = stored("template");
        letter.body = Some(from_markdown(""));
        let letter = ResolvedLetter::of(&letter, &resume);
        let sheets = letter_pages_to_edit(&letter, &resume, Template::Awal);
        let (page, words) = sheets.hints.unwrap();
        let top_of = |field| {
            let mut spots = sheets.pages[page].spots.iter();
            let spot = spots.find(|spot| field_at(&spot.place) == Some(field));
            spot.map(|spot| (spot.y, spot.y + spot.height)).unwrap()
        };
        let ys: Vec<_> = printed(&words).iter().map(|line| line.y).collect();
        assert!(ys.len() >= 3);
        assert!(ys.iter().all(|y| *y > top_of(LetterField::Greeting).1));
        assert!(
            ys.iter()
                .all(|y| *y < top_of(LetterField::Closing).0 - 15.0)
        );
    }
}

/// Each spot of the body names the bytes of the text that it prints.
#[test]
fn the_places_of_the_body_lead_to_its_text() {
    let resume = resume("en");
    let letter = ResolvedLetter::of(&stored("list"), &resume);
    let text = opened(&letter, LetterField::Body).unwrap();
    let lines: Vec<_> = text.lines().map(|(range, _)| &text.text()[range]).collect();
    let sheets = letter_pages_to_edit(&letter, &resume, Template::Awal);
    let spots = sheets.pages.iter().flat_map(|page| &page.spots);
    let mut seen = vec![0; lines.len()];
    for spot in spots.filter(|spot| field_at(&spot.place) == Some(LetterField::Body)) {
        assert!(lines[spot.row].is_char_boundary(spot.end()));
        seen[spot.row] = seen[spot.row].max(spot.end());
    }
    let ends: Vec<_> = lines.iter().map(|line| line.len()).collect();
    assert_eq!(seen, ends);
}

#[test]
fn a_text_in_use_keeps_its_place_when_it_becomes_empty() {
    let resume = resume("en");
    let letter = ResolvedLetter::of(&stored("template"), &resume);
    for field in FIELDS
        .into_iter()
        .filter(|field| *field != LetterField::Date)
    {
        let page = on_page(&letter, Some((field, &RichText::default())));
        assert!(is_blank(&page, field), "{field:?}");
        let sheets = letter_pages_to_edit(&page, &resume, Template::Awal);
        assert!(places(&sheets.pages).contains(&field), "{field:?}");
        assert_eq!(sheets.hints.is_some(), field == LetterField::Body);
    }
    // A new line at the end of the body has room before a letter is typed.
    let mut text = opened(&letter, LetterField::Body).unwrap();
    let rows = |page: &ResolvedLetter| {
        let sheets = letter_pages_to_edit(page, &resume, Template::Awal);
        let spots = sheets.pages.iter().flat_map(|page| &page.spots);
        let body = spots.filter(|spot| field_at(&spot.place) == Some(LetterField::Body));
        body.map(|spot| spot.row).max().unwrap()
    };
    let before = rows(&letter);
    let end = text.text().len();
    text.replace(end..end, "\n", &Style::default());
    assert_eq!(
        rows(&on_page(&letter, Some((LetterField::Body, &text)))),
        before + 1
    );
    assert_eq!(rows(&on_page(&letter, None)), before);
}

#[test]
fn a_pdf_names_its_template_and_reads_in_order() {
    let resume = resume("en");
    let letter = ResolvedLetter::of(&stored("long"), &resume);
    let file = letter_to_pdf(&letter, &resume).unwrap();
    let read = read_pdf(file).unwrap();
    assert_eq!(read.source, Some(Template::of(&resume).id()));
    // The words stay in order over the pages.
    let marks = ["START0", "END0", "START6", "END11", "Sincerely,"];
    let found = marks.map(|mark| read.text.find(mark).unwrap());
    assert!(found.is_sorted(), "{found:?}");
}

#[test]
fn odd_letters_make_files() {
    let resume = resume("en");
    let mut letter = stored("template");
    letter.recipient.address = "word ".repeat(9_000);
    letter.greeting = Some("x".repeat(20_000));
    letter.signature = Some("\u{0}\u{200b}\u{202e}".into());
    letter.body = Some(from_markdown(&"- item\n".repeat(400)));
    let resolved = ResolvedLetter::of(&letter, &resume);
    assert!(letter_to_docx(&resolved, &resume).is_ok());
    assert!(letter_to_text(&resolved, &resume).ends_with('\n'));
    let pages = letter_pages(&resolved, &resume, Template::Awal);
    assert!(pages.len() > 10);
    // Nothing goes past the foot of a sheet.
    let lowest = pages.iter().flat_map(printed).map(|line| line.y);
    assert!(lowest.fold(0.0, f32::max) < 1123.0 - 53.0 + 1.0);
    letter_pages_to_edit(&resolved, &resume, Template::Awal);
    assert!(letter_to_pdf(&resolved, &resume).is_ok());
}
