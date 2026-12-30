//! Reads a résumé out of a PDF: its text and links, and then the header, the
//! sections, and the entries. It mirrors `packages/resume/src/import`.

mod bidi;
mod entry_fields;
mod entry_split;
mod header;
mod headings;
mod js;
mod parse;
mod pdf_cmap;
mod pdf_encoding;
mod pdf_font;
mod pdf_fonts;
mod pdf_read;
mod pdf_state;
mod pdf_stream;
mod pdf_tables;
mod pdf_text;
mod rich_lines;
mod sections;
mod urls;

use std::collections::HashMap;

pub use parse::parse_text;
pub use pdf_read::read_pdf;
pub use urls::PdfLink;

use crate::model::Resume;

/// What the new résumé starts with.
#[derive(Clone, Debug)]
pub struct Options {
    pub title: String,
    pub language: String,
    pub template_id: String,
}

/// The text of a PDF, one line for each printed one.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Extracted {
    pub text: String,
    pub links: Vec<PdfLink>,
    /// The font and size of each line, by its text. A text in two styles maps
    /// to an empty one.
    pub line_styles: HashMap<String, String>,
    /// The template that made the PDF, when Lanjut made it.
    pub source: Option<&'static str>,
}

#[derive(Clone, Debug)]
pub struct Imported {
    pub resume: Resume,
    /// Text that found no place in the résumé, for the person to look at.
    pub leftovers: Vec<String>,
}

/// The largest file that the import takes, as in the web app.
pub const MAX_PDF_BYTES: usize = 10 * 1024 * 1024;

/// Why a PDF gives no résumé.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Failure {
    /// The PDF holds no text, as a scan does.
    Empty,
    /// The PDF needs a password.
    Encrypted,
    /// The file is broken, too large, or no PDF at all.
    Error,
}

/// Reads a résumé out of a PDF file.
pub fn import_pdf(bytes: Vec<u8>, options: &Options) -> Result<Imported, Failure> {
    read_pdf(bytes).map(|extracted| parse_text(&extracted, options))
}
