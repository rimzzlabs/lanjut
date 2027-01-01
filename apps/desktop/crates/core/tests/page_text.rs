//! The places that the page tells of its texts: they change nothing that is
//! drawn, and each one leads to the text of the document that it prints.

mod common;

use std::collections::BTreeMap;

use lanjut_core::edit;
use lanjut_core::layout::{pages_on_screen, pages_to_edit};
use lanjut_core::model::{Resume, sample};
use lanjut_core::page_text::{
    Address, Shift, TextLine, address_of, block_stop, goes_back, is_entry_blank, kind_of,
    link_behind, nearest, on_page, opened, printed_text, read_line, read_rich, single_line,
    subject, write_line, write_rich,
};
use lanjut_core::registry::SectionKind;
use lanjut_core::rich_edit::{RichText, Style};
use lanjut_core::scene::{Mark, Scene};
use lanjut_core::spot::{Part, Place, Spot};
use lanjut_core::templates::Template;
use serde_json::json;

fn squeezed(text: &str) -> String {
    text.split_whitespace().collect::<String>().to_uppercase()
}

/// The letters that are drawn in the box of a spot.
fn drawn(scene: &Scene, spot: &Spot) -> String {
    let mut text = String::new();
    for mark in &scene.marks {
        let Mark::Text {
            x,
            y,
            text: letters,
            glyphs,
            ..
        } = mark
        else {
            continue;
        };
        if (y - spot.y - spot.baseline).abs() > 0.01 {
            continue;
        }
        for glyph in glyphs {
            let left = x + glyph.x;
            if left > spot.x - 0.3 && left < spot.x + spot.width - 0.05 {
                text.push_str(&letters[glyph.text.clone()]);
            }
        }
    }
    text
}

fn check(name: &str, resume: &Resume, template: Template) {
    let plain = pages_on_screen(resume, template);
    let told = pages_to_edit(resume, template);
    let name = format!("{name} in {}", template.id());
    assert_eq!(plain.len(), told.len(), "{name}");
    let mut texts: BTreeMap<(String, usize), String> = BTreeMap::new();
    for (plain, told) in plain.iter().zip(&told) {
        assert!(plain.spots.is_empty());
        assert_eq!((&plain.marks, &plain.links), (&told.marks, &told.links));
        for spot in &told.spots {
            let address = address_of(resume, &spot.place)
                .unwrap_or_else(|| panic!("{name}: no address of {:?}", spot.place));
            if !spot.place.part.is_typed() {
                continue;
            }
            let text = opened(resume, &address).unwrap();
            let row = text.lines().nth(spot.row).unwrap().0;
            let row = &text.text()[row];
            let part = &row[spot.start()..spot.end()];
            assert_eq!(
                squeezed(part),
                squeezed(&drawn(told, spot)),
                "{name}: {spot:?}"
            );
            assert!(
                spot.stops
                    .windows(2)
                    .all(|two| two[0].0 < two[1].0 && two[0].1 <= two[1].1 + 0.5),
                "{name}: {spot:?}"
            );
            let key = (format!("{address:?}"), spot.row);
            texts.entry(key).or_default().push_str(part);
        }
    }
    // Every letter of each text has a place.
    let mut whole: BTreeMap<String, String> = BTreeMap::new();
    for ((address, _), text) in &texts {
        whole.entry(address.clone()).or_default().push_str(text);
    }
    for spot in told.iter().flat_map(|scene| &scene.spots) {
        let address = address_of(resume, &spot.place).unwrap();
        if let Some(text) = whole.get(&format!("{address:?}")) {
            let stored = opened(resume, &address).unwrap();
            assert_eq!(squeezed(text), squeezed(stored.text()), "{name}");
        }
    }
}

#[test]
fn the_places_change_nothing_that_is_drawn_and_cover_every_text() {
    let all = common::resumes();
    std::thread::scope(|scope| {
        for part in all.chunks(all.len().div_ceil(4)) {
            scope.spawn(move || {
                for (name, resume) in part {
                    for template in Template::ALL {
                        check(name, resume, template);
                        // A dense page with other fonts breaks lines elsewhere.
                        let mut other = resume.clone();
                        other.font = Some("jetbrains-mono".into());
                        other.body_scale = serde_json::Number::from_f64(1.2);
                        other.letter_spacing = serde_json::Number::from_f64(0.5);
                        check(name, &other, template);
                    }
                }
            });
        }
    });
}

fn entry(resume: &Resume, kind: SectionKind, at: usize, key: &'static str) -> Address {
    let section = resume.section_of(kind).unwrap();
    Address::Entry {
        section: section.id.clone(),
        entry: section.entries[at].id.clone(),
        key,
    }
}

fn spots(resume: &Resume, template: Template) -> Vec<Spot> {
    let pages = pages_to_edit(resume, template);
    pages.into_iter().flat_map(|scene| scene.spots).collect()
}

fn of(spots: &[Spot], resume: &Resume, address: &Address) -> Vec<Spot> {
    let found = spots
        .iter()
        .filter(|spot| address_of(resume, &spot.place).as_ref() == Some(address));
    found.cloned().collect()
}

#[test]
fn a_core_heading_and_a_hidden_section_have_no_place() {
    let mut resume = sample("en", "Sample");
    let id = edit::add_custom_section(&mut resume, true, "Awards");
    let first = resume.section_mut(&id).unwrap().id.clone();
    let entry_id = edit::add_entry(&mut resume, &first).unwrap();
    edit::set_plain(&mut resume, (&first, &entry_id), "title", "Prize");
    let headings = |resume: &Resume| {
        let all = spots(resume, Template::ALL[0]);
        let found = all
            .into_iter()
            .filter(|spot| spot.place.part == Part::Heading);
        found.map(|spot| spot.place).collect::<Vec<_>>()
    };
    let found = headings(&resume);
    assert_eq!(found.len(), 1);
    assert_eq!(
        address_of(&resume, &found[0]),
        Some(Address::SectionTitle(id.clone()))
    );
    edit::set_hidden(&mut resume, &id, true);
    assert!(headings(&resume).is_empty());
    assert_eq!(address_of(&resume, &found[0]), None);
    let core = resume.section_of(SectionKind::Skills).unwrap();
    let core = Place {
        part: Part::Heading,
        section: core.id.as_str().into(),
        entry: "".into(),
    };
    assert_eq!(address_of(&resume, &core), None);
}

#[test]
fn a_missing_date_and_level_have_a_place_in_every_template() {
    let mut resume = sample("en", "Sample");
    let start = entry(&resume, SectionKind::Experience, 0, "startDate");
    let end = entry(&resume, SectionKind::Experience, 0, "endDate");
    let level = entry(&resume, SectionKind::Skills, 0, "level");
    write_line(&mut resume, &level, "");
    for template in Template::ALL {
        for (gone, left) in [(&start, &end), (&end, &start)] {
            let mut resume = resume.clone();
            write_line(&mut resume, gone, "");
            let all = spots(&resume, template);
            let (gone, left) = (of(&all, &resume, gone), of(&all, &resume, left));
            assert_eq!((gone.len(), left.len()), (1, 1), "{}", template.id());
            assert!(gone[0].stops.is_empty() && gone[0].width == 0.0);
            assert!((gone[0].y - left[0].y).abs() < 0.01);
        }
        let mut resume = resume.clone();
        write_line(&mut resume, &start, "");
        write_line(&mut resume, &end, "");
        let all = spots(&resume, template);
        let dates = of(&all, &resume, &start);
        assert_eq!(dates.len(), 1);
        assert!(of(&all, &resume, &end).is_empty());
        assert_eq!(of(&all, &resume, &level).len(), 1, "{}", template.id());
    }
}

#[test]
fn an_empty_text_keeps_its_place_only_on_the_screen() {
    let mut resume = sample("en", "Sample");
    let title = entry(&resume, SectionKind::Experience, 0, "title");
    let company = entry(&resume, SectionKind::Experience, 0, "company");
    let headline = Address::Header("jobTitle");
    for address in [&title, &company, &headline] {
        write_line(&mut resume, address, " ");
    }
    for template in Template::ALL {
        let held = |held: &[Address]| {
            let page = on_page(&resume, held, None);
            let all = spots(&page, template);
            [&title, &company, &headline].map(|address| {
                let spots = of(&all, &page, address);
                for spot in &spots {
                    let spacing = spot.style.letter_spacing.abs();
                    assert!(spot.width.abs() <= spacing + 0.01, "{spot:?}");
                    assert!(spot.height > 5.0, "{spot:?}");
                }
                spots.len()
            })
        };
        // An optional text leaves nothing, and stays while it is in use.
        assert_eq!(held(&[]), [1, 0, 1], "{}", template.id());
        assert_eq!(held(std::slice::from_ref(&company)), [1, 1, 1]);
    }
}

#[test]
fn the_empty_lines_of_a_text_in_use_have_a_place() {
    let mut resume = sample("en", "Sample");
    let body = entry(&resume, SectionKind::Experience, 0, "description");
    let doc = json!({ "type": "doc", "content": [
        { "type": "paragraph", "content": [{ "type": "text", "text": "One" }] },
        { "type": "paragraph" },
        { "type": "bulletList", "content": [
            { "type": "listItem", "content": [{ "type": "paragraph" }] },
            { "type": "listItem", "content": [{ "type": "paragraph", "content": [{ "type": "text", "text": "Two" }] }] },
        ] },
    ] });
    let text = RichText::from_doc(Some(&doc));
    assert_eq!(printed_text(Some(&doc)).text(), "One\nTwo");
    write_rich(&mut resume, &body, &text);
    assert_eq!(*read_rich(&resume, &body).unwrap(), doc);
    let page = on_page(&resume, &[], Some((&body, &text)));
    let all = spots(&page, Template::ALL[3]);
    let rows: Vec<_> = of(&all, &page, &body)
        .iter()
        .map(|spot| (spot.row, spot.width > 0.1))
        .collect();
    assert_eq!(rows, [(0, true), (1, false), (2, false), (3, true)]);
    // Without the visit, the page leaves the empty lines out.
    let all = spots(&on_page(&resume, &[], None), Template::ALL[3]);
    let rows: Vec<_> = of(&all, &resume, &body)
        .iter()
        .map(|spot| spot.row)
        .collect();
    assert_eq!(rows, [0, 1]);
}

#[test]
fn an_entry_that_was_emptied_keeps_its_place_until_it_is_gone() {
    let mut resume = sample("en", "Sample");
    let keys = ["title", "company"].map(|key| entry(&resume, SectionKind::Experience, 0, key));
    let body = entry(&resume, SectionKind::Experience, 0, "description");
    for address in &keys {
        write_line(&mut resume, address, "");
    }
    assert!(!is_entry_blank(&resume, &body));
    write_rich(&mut resume, &body, &RichText::default());
    assert!(is_entry_blank(&resume, &body));
    let count = |held: &[Address]| {
        let page = on_page(&resume, held, None);
        of(&spots(&page, Template::ALL[0]), &page, &keys[0]).len()
    };
    assert_eq!((count(&[]), count(std::slice::from_ref(&body))), (0, 1));
}

#[test]
fn the_names_and_the_link_of_a_text_are_those_of_its_entry() {
    let resume = sample("en", "Sample");
    let company = entry(&resume, SectionKind::Experience, 0, "company");
    let title = entry(&resume, SectionKind::Experience, 0, "title");
    assert_eq!(
        subject(&resume, &company),
        read_line(&resume, &title).unwrap()
    );
    let body = entry(&resume, SectionKind::Experience, 0, "description");
    assert_eq!(subject(&resume, &body).matches(", ").count(), 1);
    assert_eq!(
        link_behind(&resume, &company),
        Some(entry(&resume, SectionKind::Experience, 0, "website"))
    );
    assert_eq!(link_behind(&resume, &title), None);
    assert_eq!(kind_of(&resume, &title), Some(SectionKind::Experience));
    assert!(goes_back(&Address::Name, " \u{a0}") && !goes_back(&title, ""));
}

#[test]
fn a_city_and_an_older_province_are_one_value() {
    let mut resume = sample("en", "Sample");
    resume.header.fields.set_plain("city", "Bandung ");
    resume.header.fields.set_plain("province", "West Java");
    let city = Address::Header("city");
    assert_eq!(read_line(&resume, &city).unwrap(), "Bandung, West Java");
    write_line(&mut resume, &city, "Bogor");
    assert_eq!(read_line(&resume, &city).unwrap(), "Bogor");
    assert_eq!(resume.header.fields.plain("province"), "");
}

#[test]
fn a_place_in_an_older_text_leads_to_the_new_one_and_back() {
    let typed = Shift::between("one two", "one big two", 8);
    assert_eq!(
        (typed.to_old(8), typed.to_old(3), typed.to_old(11)),
        (4, 3, 7)
    );
    assert_eq!(
        (typed.to_new(3), typed.to_new(4), typed.to_new(7)),
        (3, 8, 11)
    );
    assert_eq!((typed.to_new_start(4), typed.to_new_start(7)), (4, 11));
    // The caret says which of the same letters is the new one.
    assert_eq!(Shift::between("aaa", "aaaa", 3).to_old(3), 2);
    assert_eq!(Shift::between("aaa", "aaaa", 4).to_old(4), 3);
    let erased = Shift::between("one two", "one", 3);
    assert_eq!(
        (erased.to_old(3), erased.to_new(7), erased.to_new(5)),
        (3, 3, 3)
    );
    let same = Shift::between("林晓雯", "林晓雯", 3);
    assert_eq!((same.to_new(6), same.to_old(9)), (6, 9));
    // Two letters that share their first bytes never cut each other.
    let other = Shift::between("a晓b", "a晔b", 4);
    assert_eq!(
        (other.to_old(1), other.to_old(4), other.to_old(5)),
        (1, 4, 5)
    );
}

#[test]
fn a_click_beside_the_texts_goes_to_the_row_at_its_height() {
    let line = |left, right, top, bottom| TextLine {
        left,
        right,
        top,
        bottom,
    };
    let lines = [
        line(10.0, 60.0, 0.0, 20.0),
        line(100.0, 160.0, 2.0, 16.0),
        line(10.0, 200.0, 30.0, 50.0),
    ];
    assert_eq!(nearest((90.0, 10.0), &lines), Some(1));
    assert_eq!(nearest((70.0, 10.0), &lines), Some(0));
    assert_eq!(nearest((300.0, 29.0), &lines), Some(2));
    assert_eq!(nearest((150.0, 500.0), &lines), Some(2));
    assert_eq!(nearest((155.0, -90.0), &lines), Some(1));
    assert_eq!(nearest((0.0, 0.0), &[]), None);
}

#[test]
fn the_arrow_keys_stop_at_the_first_and_the_last_text() {
    assert_eq!(block_stop("right", 3, 1), Some(2));
    assert_eq!(block_stop("down", 3, 2), Some(2));
    assert_eq!(block_stop("left", 3, 0), Some(0));
    assert_eq!(block_stop("home", 3, 2), Some(0));
    assert_eq!(block_stop("end", 3, 0), Some(2));
    assert_eq!(block_stop("tab", 3, 0), None);
    assert_eq!(block_stop("end", 0, 0), Some(0));
}

#[test]
fn a_paste_in_a_line_has_no_line_breaks() {
    assert_eq!(single_line(" one\r\n\ttwo  three\n"), "one two three");
    let mut text = RichText::default();
    text.replace(0..0, "a", &Style::default());
    assert_eq!(single_line("a b"), "a b");
}
