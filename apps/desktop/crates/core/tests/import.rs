//! Compares the PDF import with the web app's own output.

mod common;

use lanjut_core::import::{
    Extracted, Imported, Options, PdfLink, import_pdf, parse_text, read_pdf,
};
use lanjut_core::model::Resume;
use std::collections::HashMap;
use std::path::PathBuf;

use lanjut_core::templates::Template;
use serde_json::{Value, json};

/// The result as the script of the fixtures writes it: with no ids.
fn shown(made: &Imported) -> Value {
    let links = made.resume.header.links.iter().flatten();
    let sections = made.resume.sections.iter().map(|section| {
        let entries = section.entries.iter().map(|entry| &entry.fields);
        json!({
            "type": section.type_id,
            "title": section.title,
            "variant": section.variant,
            "entries": entries.collect::<Vec<_>>(),
        })
    });
    json!({
        "header": made.resume.header.fields,
        "links": links.map(|link| json!([link["platform"], link["url"]])).collect::<Vec<_>>(),
        "sections": sections.collect::<Vec<_>>(),
        "leftovers": made.leftovers,
    })
}

fn extracted(read: &Value) -> Extracted {
    let links = read["links"].as_array().unwrap().iter();
    let styles = read["lineStyles"].as_object().unwrap().iter();
    let source = read["source"].as_str();
    Extracted {
        text: common::text(read, "text").into(),
        links: links
            .map(|link| PdfLink {
                url: common::text(link, "url").into(),
                label: common::text(link, "label").into(),
                line: common::text(link, "line").into(),
            })
            .collect(),
        line_styles: styles
            .map(|(line, style)| (line.clone(), style.as_str().unwrap().into()))
            .collect(),
        source: source.map(|id| Template::parse(id).unwrap().id()),
    }
}

fn options(language: &str) -> Options {
    Options {
        title: "Import".into(),
        language: language.into(),
        template_id: "awal".into(),
    }
}

#[test]
fn parses_odd_texts_as_the_web_does() {
    let cases = common::lines("import-texts");
    assert!(cases.len() >= 400);
    let mut wrong = 0;
    for case in &cases {
        let made = shown(&parse_text(&extracted(case), &options("en")));
        let text = serde_json::to_string(&made).unwrap();
        if common::hash_of(&text) != common::text(case, "hash") {
            wrong += 1;
            if wrong < 4 {
                eprintln!(
                    "--- TEXT\n{}\n{}",
                    common::text(case, "text"),
                    case["links"]
                );
                eprintln!(
                    "--- RUST {text}\n--- WEB  {}",
                    case["result"].as_str().unwrap_or("")
                );
            }
        }
    }
    assert_eq!(wrong, 0, "of {}", cases.len());
}

/// What differs between two reads. The two apps number the fonts in their own
/// way, so each font of one must stand for one font of the other.
fn difference(ours: &Extracted, web: &Extracted) -> Option<String> {
    if ours.text != web.text {
        let mut lines = ours.text.lines().zip(web.text.lines());
        let first = lines.find(|(ours, web)| ours != web);
        return Some(format!("text: {first:?}"));
    }
    if ours.links != web.links {
        return Some(format!("links: {:?}\n{:?}", ours.links, web.links));
    }
    if ours.source != web.source {
        return Some(format!("source: {:?}", ours.source));
    }
    let (mut there, mut back) = (HashMap::new(), HashMap::new());
    for (line, style) in &web.line_styles {
        let own = ours.line_styles.get(line)?;
        let (font, size) = style.split_once(' ').unwrap_or(("", ""));
        let (own_font, own_size) = own.split_once(' ').unwrap_or(("", ""));
        let same = *there.entry(font).or_insert(own_font) == own_font
            && *back.entry(own_font).or_insert(font) == font;
        if size != own_size || !same {
            return Some(format!("style of {line:?}: {own} for {style}"));
        }
    }
    (ours.line_styles.len() != web.line_styles.len()).then(|| "styles".into())
}

/// What our read of a PDF and the web's differ in, failures included.
fn differs(pdf: Vec<u8>, web: &Value) -> Option<String> {
    let ours = read_pdf(pdf);
    match (&ours, web["ok"].as_bool()) {
        (Ok(ours), Some(true)) => difference(ours, &extracted(web)),
        (Err(failure), Some(false)) => {
            let reason = format!("{failure:?}").to_lowercase();
            (reason != web["reason"]).then_some(reason)
        }
        _ => Some(format!("{ours:?} for {web}")),
    }
}

/// A PDF of the web app in each language, from the file to the résumé.
#[test]
fn imports_the_pdfs_of_the_web_app() {
    let cases = common::lines("import-web-pdfs");
    assert_eq!(cases.len(), 8);
    for case in &cases {
        let name = common::text(case, "name");
        let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/parity/pdf");
        let pdf = std::fs::read(folder.join(format!("{name}.pdf"))).unwrap();
        assert_eq!(differs(pdf.clone(), &case["read"]), None, "{name}");
        let made = import_pdf(pdf, &options(common::text(case, "language"))).unwrap();
        assert_eq!(shown(&made), case["parsed"], "{name}");
    }
}

/// A résumé that the desktop app exports comes back with its text and links.
#[test]
fn imports_the_pdfs_of_the_desktop_app() {
    let mut resume = common::resume("en");
    for template in Template::ALL {
        resume.template_id = template.id().into();
        let pdf = lanjut_core::pdf::to_pdf(&resume).unwrap();
        let read = read_pdf(pdf.clone()).unwrap();
        assert_eq!(read.source, Some(template.id()));
        let made = import_pdf(pdf, &options("en")).unwrap();
        // Some templates print the name in capitals, and then it comes back so,
        // as in the web app.
        let header = |resume: &Resume| json!(resume.header.fields).to_string().to_lowercase();
        assert_eq!(header(&made.resume), header(&resume), "{}", template.id());
        let links = |resume: &Resume| {
            let links = resume.header.links.iter().flatten();
            // The PDF holds whole addresses, also of a link that was typed
            // without "https://".
            let bare = |url: &str| url.trim_start_matches("https://").to_owned();
            links
                .map(|link| bare(link["url"].as_str().unwrap()))
                .collect::<Vec<_>>()
        };
        assert_eq!(links(&made.resume), links(&resume), "{}", template.id());
        let kinds = |resume: &Resume| {
            let sections = resume.sections.iter();
            let kinds = sections.map(|section| (section.type_id.clone(), section.entries.len()));
            kinds.collect::<std::collections::BTreeMap<_, _>>()
        };
        assert_eq!(kinds(&made.resume), kinds(&resume), "{}", template.id());
    }
}

/// The files hold every operator and kind of font that other apps write.
#[test]
fn reads_odd_pdfs_as_the_web_does() {
    let cases = common::lines("import-pdfs");
    assert!(cases.len() >= 150);
    let mut wrong = 0;
    for case in &cases {
        let pdf: Vec<u8> = common::text(case, "pdf").chars().map(|c| c as u8).collect();
        let found = differs(pdf.clone(), &case["read"]);
        if let Some(found) = found {
            wrong += 1;
            if let Ok(out) = std::env::var("PARITY_OUT") {
                let folder = PathBuf::from(out).join("odd");
                std::fs::create_dir_all(&folder).unwrap();
                std::fs::write(folder.join(format!("{wrong}.pdf")), pdf).unwrap();
            }
            if wrong < 9 {
                eprintln!("{wrong}: {found}\n");
            }
        }
    }
    assert_eq!(wrong, 0, "of {}", cases.len());
}

fn corpus() -> PathBuf {
    PathBuf::from(std::env::var("PARITY_OUT").unwrap()).join("pdf")
}

/// The PDFs of the desktop app, for the script to read with the web code.
#[test]
#[ignore = "fills PARITY_OUT for generate-pdf-fixtures.ts with READ_ONLY"]
fn writes_the_desktop_pdfs() {
    std::fs::create_dir_all(corpus()).unwrap();
    for (name, mut resume) in common::resumes() {
        for template in Template::ALL {
            resume.template_id = template.id().into();
            let path = corpus().join(format!("{name}.{}.pdf", template.id()));
            std::fs::write(path, lanjut_core::pdf::to_pdf(&resume).unwrap()).unwrap();
        }
    }
}

#[test]
#[ignore = "needs PARITY_OUT, filled by generate-pdf-fixtures.ts"]
fn reads_the_whole_corpus_as_the_web_does() {
    let (mut count, mut wrong) = (0, 0);
    for file in std::fs::read_dir(corpus()).unwrap() {
        let path = file.unwrap().path();
        if path.extension().is_none_or(|kind| kind != "pdf") {
            continue;
        }
        let web = std::fs::read_to_string(path.with_extension("read.json")).unwrap();
        let web: Value = serde_json::from_str(&web).unwrap();
        count += 1;
        let found = differs(std::fs::read(&path).unwrap(), &web);
        if let Some(found) = found {
            wrong += 1;
            if wrong < 12 {
                eprintln!("{}: {found}", path.display());
            }
        }
    }
    assert!(count > 0);
    assert_eq!(wrong, 0, "of {count}");
}

/// Every sample from every template, from the folder that the script fills.
#[test]
#[ignore = "needs PARITY_OUT, filled by generate-pdf-fixtures.ts"]
fn parses_the_whole_corpus_as_the_web_does() {
    let folder = corpus();
    let (mut count, mut wrong) = (0, Vec::new());
    for file in std::fs::read_dir(&folder).unwrap() {
        let path = file.unwrap().path();
        let name = path.file_name().unwrap().to_str().unwrap().to_owned();
        let Some(name) = name.strip_suffix(".read.json") else {
            continue;
        };
        let load = |kind: &str| -> Value {
            let text = std::fs::read_to_string(folder.join(format!("{name}.{kind}.json")));
            serde_json::from_str(&text.unwrap()).unwrap()
        };
        if load("read")["ok"] == false {
            continue;
        }
        let parts: Vec<&str> = name.split('.').collect();
        let language = match parts[parts.len() - 2] {
            "hard" => "id",
            language => language,
        };
        let made = shown(&parse_text(&extracted(&load("read")), &options(language)));
        count += 1;
        if made != load("parsed") {
            let text = serde_json::to_string(&made).unwrap();
            std::fs::write(folder.join(format!("{name}.rust.json")), text).unwrap();
            wrong.push(name.to_owned());
        }
    }
    assert!(count > 0);
    assert!(wrong.is_empty(), "{} of {count}: {wrong:?}", wrong.len());
}
