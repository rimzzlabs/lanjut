//! Reads a PDF into the lines and links that the parser takes. It mirrors
//! `packages/resume/src/import/extract.ts`.

use std::collections::HashMap;
use std::sync::{LazyLock, mpsc};
use std::time::Duration;

use hayro_syntax::object::{Array, Dict, Name, Object};
use hayro_syntax::page::Page;
use hayro_syntax::{LoadPdfError, Pdf};
use regex::Regex;
use url::Url;

use super::js::{collapse, re};
use super::pdf_font::{latin, number, numbers, upright};
use super::pdf_fonts::Fonts;
use super::pdf_stream::Reads;
use super::pdf_text::{Item, PageText, Resources};
use super::urls::{PdfLink, clean_url};
use super::{Extracted, Failure, MAX_PDF_BYTES};
use crate::templates::Template;
use crate::text::{is_js_space, js_len, js_trim};

/// Room for the deepest file that the reader accepts.
const STACK: usize = 32 * 1024 * 1024;
/// Every file has limits on its work, so none should come near this.
const PATIENCE: Duration = Duration::from_secs(60);

/// Reads the text and the links of a PDF. The work runs on a thread of its
/// own, so a file that breaks the reader gives an error and nothing more.
pub fn read_pdf(bytes: Vec<u8>) -> Result<Extracted, Failure> {
    if bytes.len() > MAX_PDF_BYTES {
        return Err(Failure::Error);
    }
    let (sender, receiver) = mpsc::channel();
    std::thread::Builder::new()
        .name("pdf-import".into())
        .stack_size(STACK)
        .spawn(move || sender.send(read(bytes)))
        .map_err(|_| Failure::Error)?;
    // A thread that breaks drops its end, and that is an answer too.
    receiver
        .recv_timeout(PATIENCE)
        .unwrap_or(Err(Failure::Error))
}

fn read(bytes: Vec<u8>) -> Result<Extracted, Failure> {
    let mut reads = Reads::default();
    if !reads.check(&bytes) {
        return Err(Failure::Error);
    }
    let mut reads = Reads::default();
    let pdf = Pdf::new(bytes).map_err(|error| match error {
        LoadPdfError::Decryption(_) => Failure::Encrypted,
        LoadPdfError::Invalid => Failure::Error,
    })?;
    let mut fonts = Fonts::default();
    let mut lines = Vec::new();
    let mut links = Vec::new();
    for page in pdf.pages().iter() {
        let runs = page_runs(page, &mut fonts, &mut reads);
        let page_lines = lines_of(&runs);
        links.extend(links_of(page, &runs, &page_lines));
        let styled = |line: Line| (style_of(&line).to_owned(), line.text);
        lines.extend(page_lines.into_iter().map(styled));
        if !reads.step(1) {
            return Err(Failure::Error);
        }
    }
    let texts: Vec<&str> = lines.iter().map(|(_, text)| text.as_str()).collect();
    let text = js_trim(&texts.join("\n")).to_owned();
    if text.is_empty() {
        return Err(Failure::Empty);
    }
    let creator = pdf.metadata().creator.as_deref().map(pdf_text);
    Ok(Extracted {
        text,
        links,
        line_styles: styles_by_text(&lines),
        source: creator.and_then(|creator| template_of(&creator)),
    })
}

/// A text of the PDF's own dictionaries.
fn pdf_text(bytes: &[u8]) -> String {
    let units = |of: fn([u8; 2]) -> u16| -> String {
        let units: Vec<u16> = bytes[2..]
            .as_chunks()
            .0
            .iter()
            .map(|pair| of(*pair))
            .collect();
        String::from_utf16_lossy(&units)
    };
    match bytes {
        [0xfe, 0xff, ..] => units(u16::from_be_bytes),
        [0xff, 0xfe, ..] => units(u16::from_le_bytes),
        [0xef, 0xbb, 0xbf, rest @ ..] => String::from_utf8_lossy(rest).into_owned(),
        _ => latin(bytes),
    }
}

fn template_of(creator: &str) -> Option<&'static str> {
    let id = creator.strip_prefix("Lanjut (")?.strip_suffix(')')?;
    Template::parse(id).map(Template::id)
}

struct Run {
    text: String,
    /// The middle of the baseline, which lies inside a link's rectangle.
    x: f64,
    left: f64,
    right: f64,
    y: f64,
    ends_line: bool,
    style: String,
}

struct Line<'r> {
    text: String,
    runs: &'r [Run],
}

fn page_runs(page: &Page, fonts: &mut Fonts, reads: &mut Reads) -> Vec<Run> {
    let content = page_content(page, reads);
    let view = page.intersected_crop_box();
    let view = if view.x1 > view.x0 && view.y1 > view.y0 {
        view
    } else {
        page.media_box()
    };
    let own = page.resources();
    let resources = Resources {
        fonts: own.fonts.clone(),
        forms: own.x_objects.clone(),
        states: own.ext_g_states.clone(),
    };
    let mut text = PageText {
        fonts,
        reads,
        view: [view.x0, view.y0, view.x1, view.y1],
        items: Vec::new(),
    };
    text.read(&content, &resources);
    text.items.into_iter().map(run_of).collect()
}

fn page_content(page: &Page, reads: &mut Reads) -> Vec<u8> {
    match page.raw().get::<Object>("Contents") {
        Some(Object::Stream(stream)) => reads
            .decode(&stream)
            .map(|content| content.into_owned())
            .unwrap_or_default(),
        Some(Object::Array(streams)) => {
            let mut content = Vec::new();
            for stream in streams.iter::<Object>() {
                let Object::Stream(stream) = stream else {
                    continue;
                };
                if let Some(part) = reads.decode(&stream) {
                    content.extend_from_slice(&part);
                    content.push(b' ');
                }
            }
            content
        }
        _ => Vec::new(),
    }
}

fn run_of(item: Item) -> Run {
    let [a, b, _, _, x, y] = item.transform;
    // `hypot` of Linux rounds the last digit in another way, and then a size on
    // the edge gets another name.
    let length = if cfg!(target_os = "linux") {
        (a * a + b * b).sqrt()
    } else {
        a.hypot(b)
    };
    let size = (length * 10.0 + 0.5).floor() / 10.0;
    Run {
        text: item.text,
        x: x + item.width / 2.0,
        left: x,
        right: x + item.width,
        y: y + 1.0,
        ends_line: item.ends_line,
        style: format!("f{} {size}", item.font),
    }
}

/// The page's lines, split where one ends, each with its runs.
fn lines_of(runs: &[Run]) -> Vec<Line<'_>> {
    runs.split_inclusive(|run| run.ends_line)
        .filter_map(|runs| {
            let text: String = runs.iter().map(|run| run.text.as_str()).collect();
            let text = js_trim(&collapse(&text)).to_owned();
            (!text.is_empty()).then_some(Line { text, runs })
        })
        .collect()
}

/// The style of a line's longest run, which carries most of its text.
fn style_of<'r>(line: &Line<'r>) -> &'r str {
    let mut longest: Option<&Run> = None;
    for run in line.runs {
        if longest.is_none_or(|longest| js_len(&run.text) > js_len(&longest.text)) {
            longest = Some(run);
        }
    }
    longest.map_or("", |run| &run.style)
}

fn styles_by_text(lines: &[(String, String)]) -> HashMap<String, String> {
    let mut styles: HashMap<String, String> = HashMap::new();
    for (style, text) in lines {
        styles
            .entry(text.clone())
            .and_modify(|known| {
                if known != style {
                    known.clear();
                }
            })
            .or_insert_with(|| style.clone());
    }
    styles
}

/// Left, bottom, right, and top.
fn rectangle(annotation: &Dict) -> [f64; 4] {
    let sides = numbers(annotation.get("Rect"));
    sides.try_into().map_or([0.0; 4], upright)
}

/// The text drawn inside a link's rectangle, joined as the page reads it.
fn label_under([left, bottom, right, top]: [f64; 4], runs: &[Run]) -> String {
    let is_under = |run: &&Run| (left..=right).contains(&run.x) && (bottom..=top).contains(&run.y);
    let text: String = runs
        .iter()
        .filter(is_under)
        .map(|run| run.text.as_str())
        .collect();
    collapse(&text)
        .trim_matches(|c| is_js_space(c) || matches!(c, '|' | '•' | '·' | ',' | ';'))
        .to_owned()
}

/// The whole line that a link sits on: the lowest one with a run that
/// overlaps the link's rectangle across and down.
fn line_under([left, bottom, right, top]: [f64; 4], lines: &[Line]) -> String {
    let mut lowest: Option<(f64, &str)> = None;
    for line in lines {
        let height = line
            .runs
            .iter()
            .filter(|run| {
                !js_trim(&run.text).is_empty()
                    && run.right >= left
                    && run.left <= right
                    && (bottom..=top).contains(&run.y)
            })
            .map(|run| run.y)
            .min_by(f64::total_cmp);
        if let Some(height) = height
            && lowest.is_none_or(|(lowest, _)| height < lowest)
        {
            lowest = Some((height, &line.text));
        }
    }
    lowest.map(|(_, text)| text.to_owned()).unwrap_or_default()
}

const HIDDEN: i64 = 32;

fn links_of(page: &Page, runs: &[Run], lines: &[Line]) -> Vec<PdfLink> {
    let mut links = Vec::new();
    // The list can stand in the page tree above the page.
    let mut holder = page.raw().clone();
    for _ in 0..32 {
        if holder.contains_key("Annots") {
            break;
        }
        let Some(parent) = holder.get::<Dict>("Parent") else {
            break;
        };
        holder = parent;
    }
    let Some(annotations) = holder.get::<Array>("Annots") else {
        return links;
    };
    for annotation in annotations.iter::<Object>() {
        let Object::Dict(annotation) = annotation else {
            continue;
        };
        if annotation.get::<Name>("Subtype").as_deref() != Some(b"Link") {
            continue;
        }
        let flags = annotation
            .get::<Object>("F")
            .and_then(number)
            .unwrap_or(0.0);
        if flags > 0.0 && flags as i64 & HIDDEN != 0 {
            continue;
        }
        let Some(address) = address_of(&annotation) else {
            continue;
        };
        let url = clean_url(&address);
        if url.is_empty() {
            continue;
        }
        let place = rectangle(&annotation);
        links.push(PdfLink {
            url: url.to_owned(),
            label: label_under(place, runs),
            line: line_under(place, lines),
        });
    }
    links
}

/// Where a link goes, if it is to the web, an email address, or a phone.
fn address_of(annotation: &Dict) -> Option<String> {
    let action = annotation.get::<Dict>("A").or_else(|| {
        if annotation.contains_key("Dest") {
            return annotation.get("Dest");
        }
        let actions = annotation.get::<Dict>("AA")?;
        actions.get("D").or_else(|| actions.get("U"))
    })?;
    let raw = match &*action.get::<Name>("S")? {
        b"URI" => match action.get::<Object>("URI")? {
            Object::String(address) => latin(address.as_bytes()),
            Object::Name(name) => format!("/{}", latin(&name)),
            _ => return None,
        },
        b"Launch" | b"GoToR" => match action.get::<Object>("F")? {
            Object::String(address) => latin(address.as_bytes()),
            _ => return None,
        },
        b"JavaScript" => {
            let script = match action.get::<Object>("JS")? {
                Object::String(script) => pdf_text(script.as_bytes()),
                Object::Stream(script) => pdf_text(&script.raw_data()),
                _ => return None,
            };
            static OPENS: LazyLock<Regex> = LazyLock::new(|| {
                re(
                    r#"(?i)^\s*(?:app\.launchURL|window\.open|xfa\.host\.gotoURL)\((?:'|")([^'"]*)(?:'|")(?:,\s*\w+)?\)"#,
                )
            });
            OPENS.captures(&script)?[1].to_owned()
        }
        _ => return None,
    };
    let raw = if raw.starts_with("www.") && raw.matches('.').count() >= 2 {
        format!("http://{raw}")
    } else {
        raw
    };
    // The bytes are often UTF-8, although the format says otherwise.
    let bytes: Option<Vec<u8>> = raw.chars().map(|c| u8::try_from(c).ok()).collect();
    let decoded = bytes.and_then(|bytes| String::from_utf8(bytes).ok());
    let url = Url::parse(&decoded.unwrap_or(raw)).ok()?;
    matches!(url.scheme(), "http" | "https" | "ftp" | "mailto" | "tel").then(|| url.into())
}
