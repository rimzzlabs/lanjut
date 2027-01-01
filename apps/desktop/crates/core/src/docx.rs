//! The `.docx` export, in linear reading order with no table and no column. It
//! mirrors `apps/web/src/components/editor/docx/resume-to-docx.ts`, and it
//! writes the same XML as the library that the web app uses. The parts that are
//! the same in every file are in `assets/docx-parts.txt`.

use std::fmt::Write as _;
use std::io::{Cursor, Write as _};

use serde_json::Number;
use zip::ZipWriter;
use zip::write::SimpleFileOptions;

use crate::docx_numbering::Numbering;
use crate::letter_view::{LetterBlock, printed_blocks};
use crate::letter_words::ResolvedLetter;
use crate::model::{Resume, now_iso};
use crate::photo::{PhotoKind, decode};
use crate::rich::{RichBlock, Run};
use crate::text::join_present;
use crate::view::{Block, BlockKind, HeaderView, Item, page_of};

const MUTED: &str = "525252";
/// The left edge of the next relationship id, after the shared parts.
const SHARED_RELS: usize = 6;
const RELATIONSHIPS: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
const RELS_PART: &str = "word/_rels/document.xml.rels";

/// XML text. A character that XML 1.0 does not allow is left out, because Word
/// refuses a file that holds one.
fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            '\t' | '\n' | '\r' | '\u{20}'..='\u{fffd}' | '\u{10000}'.. => out.push(c),
            _ => {}
        }
    }
    out
}

/// The library of the web app writes a weight that is set, also a regular one.
#[derive(Clone, Copy, Default)]
enum Weight {
    #[default]
    Unset,
    Regular,
    Bold,
}

/// How a piece of text looks. `size` is in half points.
#[derive(Clone, Copy, Default)]
struct Look<'a> {
    weight: Weight,
    italic: bool,
    muted: bool,
    size: Option<u32>,
    href: Option<&'a str>,
}

const PLAIN: Look = Look {
    weight: Weight::Unset,
    italic: false,
    muted: false,
    size: None,
    href: None,
};

/// What a rich text sets apart from the defaults of the document: the space
/// after a paragraph, the size in half points, and the line in 240ths.
#[derive(Clone, Copy)]
struct Prose {
    after: u32,
    size: Option<u32>,
    line: Option<u32>,
}

const RESUME: Prose = Prose {
    after: 80,
    size: None,
    line: None,
};
/// Word opens Calibri wider than the page does, so 1.25 lines look the same.
const LETTER: Prose = Prose {
    after: 200,
    size: Some(22),
    line: Some(300),
};

impl Prose {
    fn spacing(self, after: u32) -> String {
        let line = self.line.map(|line| format!(" w:line=\"{line}\""));
        let line = line.unwrap_or_default();
        format!("<w:spacing w:after=\"{after}\"{line}/>")
    }
}

#[derive(Default)]
struct Writer {
    body: String,
    /// The type, the target, and the ending of each relationship.
    links: Vec<String>,
    numbering: Numbering,
    photo: Option<(String, &'static str, Vec<u8>)>,
}

impl Writer {
    fn next_id(&self) -> String {
        let photo = usize::from(self.photo.is_some());
        format!("rIdLink{}", self.links.len() + photo + 1)
    }

    fn paragraph(&mut self, properties: &str, content: &str) {
        self.body.push_str("<w:p>");
        if !properties.is_empty() {
            let _ = write!(self.body, "<w:pPr>{properties}</w:pPr>");
        }
        self.body.push_str(content);
        self.body.push_str("</w:p>");
    }

    fn run(&mut self, text: &str, look: Look) -> String {
        let mut style = String::new();
        style.push_str(match look.weight {
            Weight::Unset => "",
            Weight::Regular => "<w:b w:val=\"false\"/><w:bCs w:val=\"false\"/>",
            Weight::Bold => "<w:b/><w:bCs/>",
        });
        if look.italic {
            style.push_str("<w:i/><w:iCs/>");
        }
        if look.muted {
            let _ = write!(style, "<w:color w:val=\"{MUTED}\"/>");
        }
        if let Some(size) = look.size {
            let _ = write!(style, "<w:sz w:val=\"{size}\"/><w:szCs w:val=\"{size}\"/>");
        }
        if look.href.is_some() {
            style.push_str("<w:u w:val=\"single\"/>");
        }
        if !style.is_empty() {
            style = format!("<w:rPr>{style}</w:rPr>");
        }
        let text = escape(text);
        let run = format!("<w:r>{style}<w:t xml:space=\"preserve\">{text}</w:t></w:r>");
        let Some(href) = look.href else {
            return run;
        };
        let id = self.next_id();
        self.links.push(format!(
            "<Relationship Id=\"{id}\" Type=\"{RELATIONSHIPS}/hyperlink\" Target=\"{}\" TargetMode=\"External\"/>",
            escape(href)
        ));
        format!("<w:hyperlink w:history=\"1\" r:id=\"{id}\">{run}</w:hyperlink>")
    }

    /// A muted piece after another one, or nothing when there is no text.
    fn tail(&mut self, prefix: &str, value: &str) -> String {
        if value.is_empty() {
            return String::new();
        }
        let look = Look {
            muted: true,
            ..PLAIN
        };
        self.run(&format!("{prefix}{value}"), look)
    }

    fn runs(&mut self, runs: &[Run], prose: Prose) -> String {
        runs.iter()
            .map(|run| {
                let look = Look {
                    weight: if run.bold {
                        Weight::Bold
                    } else {
                        Weight::Unset
                    },
                    italic: run.italic,
                    size: prose.size,
                    href: run.href.as_deref(),
                    ..PLAIN
                };
                self.run(&run.text, look)
            })
            .collect()
    }

    fn rich(&mut self, blocks: &[RichBlock], prose: Prose) {
        for block in blocks {
            match block {
                RichBlock::Paragraph(runs) => {
                    let content = self.runs(runs, prose);
                    self.paragraph(&prose.spacing(prose.after), &content);
                }
                RichBlock::List(list) => {
                    for (row, before, after) in self.numbering.rows(list) {
                        let content = self.runs(row.runs, prose);
                        let properties = format!("{before}{}{after}", prose.spacing(40));
                        self.paragraph(&properties, &content);
                    }
                }
            }
        }
    }

    /// The title of an entry, with its dates at the right edge.
    fn title_row(&mut self, item: &Item, href: Option<&str>) {
        let look = Look {
            weight: Weight::Bold,
            size: Some(19),
            href,
            ..PLAIN
        };
        let dates = if item.start.is_empty() && item.end.is_empty() {
            String::new()
        } else {
            format!("{} - {}", item.start, item.end)
        };
        let content = self.run(&item.title, look) + &self.tail("\t", &dates);
        self.paragraph(DATE_TAB, &content);
    }

    fn subtitle(&mut self, text: &str, href: Option<&str>, suffix: &str) {
        let look = Look {
            muted: true,
            href,
            ..PLAIN
        };
        let content = self.run(text, look) + &self.tail("", suffix);
        self.paragraph("<w:spacing w:after=\"40\"/>", &content);
    }

    fn optional_subtitle(&mut self, text: &str) {
        if !text.is_empty() {
            self.subtitle(text, None, "");
        }
    }

    fn picture(&mut self, photo: &str, size: f64) -> String {
        let Some((kind, bytes)) = decode(photo) else {
            return String::new();
        };
        let ending = match kind {
            PhotoKind::Png => "png",
            PhotoKind::Jpeg => "jpg",
        };
        let id = self.next_id();
        let side = (size * 9525.0).round() as u64;
        let picture = include_str!("../assets/docx-picture.txt")
            .trim_end()
            .replace("{side}", &side.to_string())
            .replace("{id}", &id);
        self.photo = Some((id, ending, bytes));
        picture
    }

    fn header(&mut self, header: &HeaderView, photo_size: f64) {
        // The photo is in the paragraph of the name, so the text that a parser
        // reads is the same with a photo and without one.
        let photo = header.photo.as_deref().unwrap_or("");
        let picture = self.picture(photo, photo_size);
        let look = Look {
            weight: Weight::Bold,
            size: Some(36),
            ..PLAIN
        };
        let content = picture + &self.run(&header.name, look);
        self.paragraph("", &content);
        let after = "<w:spacing w:after=\"80\"/>";
        if !header.headline.is_empty() {
            let look = Look {
                size: Some(21),
                muted: true,
                ..PLAIN
            };
            let content = self.run(&header.headline, look);
            self.paragraph(after, &content);
        }
        if header.contacts.is_empty() {
            return;
        }
        let mut content = String::new();
        for (index, contact) in header.contacts.iter().enumerate() {
            if index > 0 {
                content += &self.tail("", "   |   ");
            }
            let look = Look {
                href: contact.href.as_deref(),
                ..PLAIN
            };
            content += &self.run(&contact.value, look);
        }
        self.paragraph(after, &content);
    }

    fn experience(&mut self, item: &Item) {
        self.title_row(item, item.title_href.as_deref());
        if !item.place.is_empty() || !item.location.is_empty() {
            let between = if item.place.is_empty() || item.location.is_empty() {
                ""
            } else {
                ", "
            };
            let suffix = format!("{between}{}", item.location);
            self.subtitle(&item.place, item.place_href.as_deref(), &suffix);
        }
        self.optional_subtitle(&item.context);
        self.rich(&item.body, RESUME);
    }

    fn block(&mut self, block: &Block, photo_size: f64) {
        match &block.kind {
            BlockKind::Header(header) => self.header(header, photo_size),
            BlockKind::Heading(title) => {
                let look = Look {
                    weight: Weight::Bold,
                    size: Some(20),
                    ..PLAIN
                };
                let content = self.run(&title.to_uppercase(), look);
                self.paragraph(HEADING, &content);
            }
            BlockKind::Rich(blocks) => self.rich(blocks, RESUME),
            BlockKind::Experience(item) => self.experience(item),
            BlockKind::Education(item) => {
                self.title_row(item, None);
                self.optional_subtitle(&join_present(&[&item.place, &item.location], ", "));
                self.rich(&item.body, RESUME);
            }
            BlockKind::Certificate(item) => {
                // The web export prints no link on a certificate either.
                self.title_row(item, None);
                self.optional_subtitle(&item.place);
            }
            BlockKind::Grid { items, .. } => {
                for (name, level) in items {
                    let look = Look {
                        weight: Weight::Bold,
                        ..PLAIN
                    };
                    let content = self.run(name, look) + &self.tail(" - ", level);
                    self.paragraph("<w:spacing w:after=\"20\"/>", &content);
                }
            }
        }
    }

    /// Lines that belong together, with the gap after the last one.
    fn lines(&mut self, texts: &[&str], weight: Weight) {
        let texts: Vec<_> = texts.iter().filter(|text| !text.is_empty()).collect();
        for (index, text) in texts.iter().enumerate() {
            let is_last = index + 1 == texts.len();
            let look = Look {
                weight,
                size: LETTER.size,
                ..PLAIN
            };
            let content = self.run(text, look);
            let after = if is_last { LETTER.after } else { 0 };
            self.paragraph(&LETTER.spacing(after), &content);
        }
    }

    fn letter_block(&mut self, block: &LetterBlock, photo_size: f64) {
        match block {
            LetterBlock::Header(header) => self.header(header, photo_size),
            LetterBlock::Recipient(lines) => {
                let lines: Vec<_> = lines.iter().map(|(_, text)| text.as_str()).collect();
                self.lines(&lines, Weight::Regular);
            }
            LetterBlock::Body(body) => self.rich(body, LETTER),
            LetterBlock::SignOff { closing, signature } => {
                self.lines(&[closing], Weight::Regular);
                self.lines(&[signature], Weight::Regular);
            }
            LetterBlock::Subject(text) => self.lines(&[text], Weight::Bold),
            LetterBlock::Date(text) | LetterBlock::Greeting(text) => {
                self.lines(&[text], Weight::Regular);
            }
        }
    }

    fn relationships(&self) -> String {
        let shared = [
            "styles",
            "numbering",
            "footnotes",
            "endnotes",
            "settings",
            "comments",
        ];
        let mut out = String::from(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?><Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">",
        );
        let mut add = |id: &str, kind: &str, target: &str| {
            let _ = write!(
                out,
                "<Relationship Id=\"{id}\" Type=\"{RELATIONSHIPS}/{kind}\" Target=\"{target}\"/>"
            );
        };
        for (index, part) in shared.iter().enumerate() {
            add(&format!("rId{}", index + 1), part, &format!("{part}.xml"));
        }
        out.push_str(&self.links.concat());
        let mut count = SHARED_RELS + self.links.len();
        let mut add = |id: &str, kind: &str, target: &str| {
            let _ = write!(
                out,
                "<Relationship Id=\"{id}\" Type=\"{RELATIONSHIPS}/{kind}\" Target=\"{target}\"/>"
            );
        };
        if let Some((id, ending, _)) = &self.photo {
            add(id, "image", &format!("media/photo.{ending}"));
            count += 1;
        }
        add(&format!("rId{}", count + 1), "fontTable", "fontTable.xml");
        out.push_str("</Relationships>");
        out
    }
}

/// The right edge of an A4 page with margins of one inch.
const DATE_TAB: &str = "<w:tabs><w:tab w:val=\"right\" w:pos=\"9026\"/></w:tabs>";
const HEADING: &str = "<w:pBdr><w:bottom w:val=\"single\" w:color=\"A3A3A3\" w:sz=\"4\" w:space=\"2\"/></w:pBdr><w:spacing w:after=\"100\" w:before=\"220\"/>";

/// The file of a résumé. Only a file too large for a zip gives an error.
pub fn to_docx(resume: &Resume) -> Result<Vec<u8>, String> {
    let size = photo_size(resume);
    let mut writer = Writer::default();
    for block in &page_of(resume).blocks {
        writer.block(block, size);
    }
    package(&writer).map_err(|error| error.to_string())
}

/// The file of a cover letter.
pub fn letter_to_docx(letter: &ResolvedLetter, resume: &Resume) -> Result<Vec<u8>, String> {
    let size = photo_size(resume);
    let mut writer = Writer::default();
    for block in &printed_blocks(letter, resume) {
        writer.letter_block(block, size);
    }
    package(&writer).map_err(|error| error.to_string())
}

fn photo_size(resume: &Resume) -> f64 {
    let size = resume.photo_size.as_ref().and_then(Number::as_f64);
    size.unwrap_or(56.0).clamp(40.0, 96.0)
}

fn package(writer: &Writer) -> zip::result::ZipResult<Vec<u8>> {
    let mut file = ZipWriter::new(Cursor::new(Vec::new()));
    let options = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
    let now = now_iso();
    for line in include_str!("../assets/docx-parts.txt").lines() {
        // The parts are part of the build, and a test reads them all.
        let (name, text): (String, String) =
            serde_json::from_str(line).expect("a bundled part is valid");
        let text = match name.as_str() {
            "word/document.xml" => text.replace("{body}", &writer.body),
            "docProps/core.xml" => text.replace("{now}", &now),
            "word/numbering.xml" => writer.numbering.part(&text),
            _ => text,
        };
        file.start_file(name, options)?;
        file.write_all(text.as_bytes())?;
    }
    file.start_file(RELS_PART, options)?;
    file.write_all(writer.relationships().as_bytes())?;
    if let Some((_, ending, bytes)) = &writer.photo {
        file.start_file(format!("word/media/photo.{ending}"), options)?;
        file.write_all(bytes)?;
    }
    Ok(file.finish()?.into_inner())
}
