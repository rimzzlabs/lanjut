//! The `.docx` export, against the file that the web app writes.

mod common;

use std::collections::BTreeMap;
use std::io::{Cursor, Read};

use common::{lines, matches_hash, read, resume, resumes, text};
use lanjut_core::docx::to_docx;
use lanjut_core::model::Resume;
use serde_json::json;

const PHOTO: &str = "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg==";

fn parts(resume: &Resume) -> BTreeMap<String, Vec<u8>> {
    let file = to_docx(resume).unwrap();
    let mut zip = zip::ZipArchive::new(Cursor::new(file)).unwrap();
    (0..zip.len())
        .map(|index| {
            let mut part = zip.by_index(index).unwrap();
            let mut bytes = Vec::new();
            part.read_to_end(&mut bytes).unwrap();
            (part.name().unwrap().into_owned(), bytes)
        })
        .collect()
}

fn part(parts: &BTreeMap<String, Vec<u8>>, name: &str) -> String {
    String::from_utf8(parts[name].clone()).unwrap()
}

fn body(parts: &BTreeMap<String, Vec<u8>>) -> String {
    let document = part(parts, "word/document.xml");
    let start = document.find("<w:body>").unwrap() + "<w:body>".len();
    document[start..document.rfind("<w:sectPr>").unwrap()].into()
}

#[test]
fn every_file_holds_the_xml_of_the_web_app() {
    let mut resumes = resumes();
    let mut photo = resume("hard");
    photo.header.photo = Some(PHOTO.into());
    resumes.push(("photo".into(), photo));
    resumes.push(("blank".into(), Resume::blank("")));
    let cases = lines("docx");
    assert_eq!(cases.len(), resumes.len());
    let mut wrong = Vec::new();
    for (case, (name, resume)) in cases.iter().zip(&resumes) {
        assert_eq!(text(case, "name"), name);
        let parts = parts(resume);
        let rels = part(&parts, "word/_rels/document.xml.rels");
        let lists = part(&parts, "word/numbering.xml");
        for (ending, found, hash) in [
            ("xml", body(&parts), "body"),
            ("rels", rels, "rels"),
            ("lists", lists, "lists"),
        ] {
            let file = format!("{name}.{ending}");
            if !matches_hash("docx", &file, &found, text(case, hash)) {
                wrong.push(file);
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:?}");
}

#[test]
fn the_other_parts_are_those_of_the_web_app() {
    let parts = parts(&resume("en"));
    let shared = read("assets/docx-parts.txt");
    for line in shared.lines() {
        let (name, text): (String, String) = serde_json::from_str(line).unwrap();
        if !text.contains("{body}") && !text.contains("{now}") {
            assert_eq!(part(&parts, &name), text, "{name}");
        }
    }
    assert_eq!(parts.len(), shared.lines().count() + 1);
    assert!(!part(&parts, "docProps/core.xml").contains("{now}"));
}

#[test]
fn text_that_xml_does_not_allow_is_left_out() {
    let mut resume = Resume::blank("x");
    resume
        .header
        .fields
        .set_plain("firstName", "A\u{0}\u{1}\u{ffff}B{body}</w:t>");
    let found = body(&parts(&resume));
    assert!(found.contains(">AB{body}&lt;/w:t&gt;<"), "{found}");
}

#[test]
fn a_broken_photo_does_not_stop_the_export() {
    let mut resume = resume("en");
    let without = body(&parts(&resume));
    for photo in ["", "data:image/png;base64,!!", "data:image/png;base64,AAAA"] {
        resume.header.photo = Some(photo.into());
        assert_eq!(body(&parts(&resume)), without);
    }
    resume.header.photo = Some(PHOTO.into());
    resume.photo_size = serde_json::from_value(json!(72)).unwrap();
    let parts = parts(&resume);
    assert!(parts.contains_key("word/media/photo.png"));
    assert!(body(&parts).contains("cx=\"685800\""));
}
