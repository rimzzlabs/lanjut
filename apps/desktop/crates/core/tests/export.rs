//! Reads the PDF back, as an applicant tracking system would.

use lanjut_core::export_text::to_text;
use lanjut_core::fonts::CATALOG;
use lanjut_core::layout::{MARGIN, PAGE_HEIGHT, PAGE_WIDTH, pages};
use lanjut_core::model::{Resume, sample};
use lanjut_core::pdf::to_pdf;
use lanjut_core::rich::RichBlock;
use lanjut_core::rich_rows::text_lines;
use lanjut_core::scene::Mark;
use lanjut_core::store::parse_resume;
use lanjut_core::templates::Template;
use lanjut_core::view::{BlockKind, page_of};

const LANGUAGES: [&str; 7] = ["en", "id", "fr", "es", "de", "pt", "zh"];

fn hard() -> Resume {
    parse_resume(include_str!("fixtures/hard.json")).unwrap()
}

fn with_template(mut resume: Resume, template: Template) -> Resume {
    resume.template_id = template.id().into();
    resume
}

fn extract(pdf: &[u8]) -> String {
    pdf_extract::extract_text_from_mem(pdf).expect("the PDF has text")
}

/// The words, with line breaks and marks out of the way.
fn words(text: &str) -> Vec<String> {
    text.split(|c: char| c.is_whitespace() || matches!(c, '-' | '–' | '•' | '·' | '|' | ','))
        .filter(|word| !word.is_empty())
        .map(str::to_lowercase)
        .collect()
}

/// What each template prints, in its reading order.
fn reading_order(resume: &Resume, template: Template) -> Vec<String> {
    let rich = |body: &[RichBlock]| text_lines(body).join("\n");
    let mut parts: Vec<String> = Vec::new();
    for block in page_of(resume).blocks {
        match block.kind {
            BlockKind::Header(header) => {
                parts.extend([header.name, header.headline]);
                parts.extend(header.contacts.into_iter().map(|contact| contact.value));
            }
            BlockKind::Heading(title) => parts.push(title),
            BlockKind::Rich(body) => parts.push(rich(&body)),
            BlockKind::Experience(item)
            | BlockKind::Education(item)
            | BlockKind::Certificate(item) => {
                let dates = [item.start, item.end];
                let place = [item.place, item.location];
                parts.push(item.title);
                if template == Template::Ketat {
                    parts.extend(place.into_iter().chain(dates));
                } else {
                    parts.extend(dates.into_iter().chain(place));
                }
                parts.extend([item.context, rich(&item.body)]);
            }
            BlockKind::Grid { items, .. } => {
                parts.extend(items.into_iter().flat_map(|item| [item.0, item.1]));
            }
        }
    }
    words(&parts.join(" "))
}

/// The letters alone. The extractor adds a space where the font changes, so
/// spaces are checked inside each run.
fn letters(words: &[String]) -> String {
    words.concat()
}

/// One plain space for each run of white space. An extractor can write more
/// than one for the no-break space of a French number.
fn spaced(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn runs(resume: &Resume, template: Template) -> Vec<String> {
    let marks = pages(resume, template)
        .into_iter()
        .flat_map(|scene| scene.marks);
    marks
        .filter_map(|mark| match mark {
            Mark::Text { text, .. } => Some(text),
            _ => None,
        })
        .collect()
}

#[test]
fn the_pdf_text_is_in_reading_order_in_each_template() {
    for template in Template::ALL {
        for language in LANGUAGES.into_iter().filter(|language| *language != "zh") {
            let resume = with_template(sample(language, "Test"), template);
            let text = extract(&to_pdf(&resume).unwrap());
            let text = spaced(&text);
            let context = format!("{} {language}", template.id());
            let expected = letters(&reading_order(&resume, template));
            assert_eq!(letters(&words(&text)), expected, "{context}");
            for run in runs(&resume, template) {
                assert!(text.contains(&spaced(&run)), "{context}: {run}");
            }
        }
    }
}

#[test]
fn chinese_text_reads_back_whole() {
    let strip = |text: &str| -> String {
        text.chars()
            .filter(|c| c.is_alphanumeric())
            .flat_map(char::to_lowercase)
            .collect()
    };
    for template in Template::ALL {
        let resume = with_template(sample("zh", "Test"), template);
        let text = strip(&extract(&to_pdf(&resume).unwrap()));
        for line in to_text(&resume).lines() {
            for part in line.split(" - ") {
                assert!(text.contains(&strip(part)), "{}: {part}", template.id());
            }
        }
    }
}

#[test]
fn the_pdf_has_no_ligatures_in_any_font() {
    for (id, _, name) in CATALOG {
        let mut resume = Resume::blank("Test");
        resume.font = Some(id.into());
        let text = "Office workflow affine fjord -> != efficient";
        resume.header.fields.set_plain("firstName", text);
        let extracted = extract(&to_pdf(&resume).unwrap());
        for word in ["Office", "workflow", "affine", "fjord", "efficient"] {
            assert!(extracted.contains(word), "{name}: {word} in {extracted}");
        }
    }
}

#[test]
fn every_font_is_embedded_and_the_file_names_only_the_template() {
    for template in Template::ALL {
        let pdf = to_pdf(&with_template(sample("en", "Private title"), template)).unwrap();
        let document = lopdf::Document::load_mem(&pdf).unwrap();
        let mut embedded = 0;
        for object in document.objects.values() {
            let Ok(dictionary) = object.as_dict() else {
                continue;
            };
            if dictionary.has_type(b"FontDescriptor") {
                let keys = [b"FontFile".as_slice(), b"FontFile2", b"FontFile3"];
                assert!(keys.iter().any(|key| dictionary.has(key)));
                embedded += 1;
            }
        }
        assert!(embedded > 0);
        let info = document.trailer.get(b"Info").unwrap();
        let info = document.dereference(info).unwrap().1.as_dict().unwrap();
        let creator = info.get(b"Creator").unwrap().as_str().unwrap();
        assert_eq!(creator, format!("Lanjut ({})", template.id()).as_bytes());
        assert!(!info.has(b"Title") && !info.has(b"Author"));
    }
}

#[test]
fn the_links_of_the_header_are_in_the_file() {
    let pdf = to_pdf(&hard()).unwrap();
    let document = lopdf::Document::load_mem(&pdf).unwrap();
    let mut targets = Vec::new();
    for object in document.objects.values() {
        let action = object.as_dict().and_then(|dictionary| dictionary.get(b"A"));
        let Ok(action) = action.and_then(|action| document.dereference(action)) else {
            continue;
        };
        let uri = action.1.as_dict().and_then(|action| action.get(b"URI"));
        if let Ok(uri) = uri.and_then(lopdf::Object::as_str) {
            targets.push(String::from_utf8_lossy(uri).into_owned());
        }
    }
    for expected in [
        "mailto:zoe@example.com",
        "tel:+33612345678",
        "https://zoe.example.com",
        "https://example.com/a(b)c",
    ] {
        assert!(
            targets.iter().any(|uri| uri == expected),
            "{expected}: {targets:?}"
        );
    }
}

#[test]
fn a_photo_and_icons_do_not_change_the_text() {
    for template in Template::ALL {
        let with = with_template(hard(), template);
        let mut without = with.clone();
        without.header.photo = None;
        without.show_icons = Some(true);
        assert_eq!(runs(&with, template), runs(&without, template));
        assert_eq!(
            words(&extract(&to_pdf(&with).unwrap())),
            words(&extract(&to_pdf(&without).unwrap()))
        );
    }
}

/// A résumé with enough entries for several pages.
fn long_resume() -> Resume {
    let mut resume = sample("en", "Long");
    for section in &mut resume.sections {
        if section.type_id == "experience" {
            let entries = section.entries.clone();
            for _ in 0..4 {
                section.entries.extend(entries.iter().cloned());
            }
        }
    }
    resume
}

#[test]
fn an_entry_never_splits_and_nothing_leaves_the_page() {
    for template in Template::ALL {
        let resume = with_template(long_resume(), template);
        let scenes = pages(&resume, template);
        assert!(scenes.len() > 2, "{}", scenes.len());
        // Each page starts with a heading or with the first line of an entry,
        // which is never in the muted color of the lines under it.
        for scene in &scenes[1..] {
            let first = scene.marks.iter().find_map(|mark| match mark {
                Mark::Text { color, y, .. } => Some((*color, *y)),
                _ => None,
            });
            let muted_heading = template == Template::Ringkas;
            assert!(muted_heading || first.unwrap().0 == [10, 10, 10]);
        }
        for mark in scenes.iter().flat_map(|scene| &scene.marks) {
            if let Mark::Text { x, y, glyphs, .. } = mark {
                let width: f32 = glyphs.iter().map(|glyph| glyph.advance).sum();
                assert!(*x >= MARGIN - 0.5 && x + width <= PAGE_WIDTH - MARGIN + 0.5);
                assert!(*y >= MARGIN && *y <= PAGE_HEIGHT - MARGIN);
            }
        }
    }
}

#[test]
fn a_body_taller_than_a_page_continues_on_the_next_one() {
    let mut resume = Resume::blank("Test");
    let text: Vec<_> = (0..200).map(|n| format!("Paragraph{n}")).collect();
    let ids = (resume.sections[0].id.clone(), String::new());
    lanjut_core::edit::ensure_body(&mut resume, &ids.0);
    let entry = resume.sections[0].entries[0].id.clone();
    let markdown = text.join("\n\n");
    lanjut_core::edit::set_markdown(&mut resume, (&ids.0, &entry), "body", &markdown);
    for template in Template::ALL {
        let scenes = pages(&resume, template);
        assert!(scenes.len() > 2);
        assert_eq!(runs(&resume, template)[1..], text);
        for mark in scenes.iter().flat_map(|scene| &scene.marks) {
            if let Mark::Text { y, .. } = mark {
                assert!(*y <= PAGE_HEIGHT - MARGIN);
            }
        }
    }
}

#[test]
fn a_word_wider_than_the_page_breaks_and_keeps_its_letters() {
    let mut resume = Resume::blank("Test");
    let long = "abcdefghij".repeat(40);
    resume.header.fields.set_plain("firstName", &long);
    for template in Template::ALL {
        assert_eq!(runs(&resume, template).concat().to_lowercase(), long);
    }
}

#[test]
fn an_address_wraps_whole() {
    let resume = with_template(sample("en", "Test"), Template::Klasik);
    let address = "https://github.com/johndoe".to_owned();
    assert!(runs(&resume, Template::Klasik).contains(&address));
}

#[test]
fn a_broken_photo_does_not_stop_the_export() {
    let mut resume = hard();
    resume.header.photo = Some("data:image/png;base64,iVBORw0KGgo=".into());
    assert!(to_pdf(&resume).is_ok());
}

#[test]
fn text_that_no_font_has_still_exports() {
    let mut resume = Resume::blank("Test");
    resume
        .header
        .fields
        .set_plain("firstName", "A 🧗 \u{200d} ✅ é e\u{301} \u{202e}x");
    for template in Template::ALL {
        assert!(
            !to_pdf(&with_template(resume.clone(), template))
                .unwrap()
                .is_empty()
        );
    }
    assert!(!to_pdf(&Resume::blank("")).unwrap().is_empty());
}

#[test]
fn a_certificate_keeps_its_link_in_each_template() {
    let resume = sample("en", "Links");
    for template in Template::ALL {
        let links: Vec<_> = pages(&resume, template)
            .into_iter()
            .flat_map(|page| page.links)
            .map(|link| link.href)
            .collect();
        let certificate = |href: &String| href.contains("hashicorp.com/certification");
        assert!(links.iter().any(certificate), "{}", template.id());
    }
}
