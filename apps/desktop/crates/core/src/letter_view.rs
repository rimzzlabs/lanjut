//! What a cover letter prints, as blocks in reading order. The page, the PDF,
//! the `.docx`, and the plain text all read this one list. It mirrors
//! `letter-to-preview.ts`, `letter-blocks.ts`, `letter-held.ts`, and
//! `letter-to-text.ts` of the web app.

use crate::letter_words::{LetterField, ResolvedLetter, letter_date};
use crate::model::Resume;
use crate::page_text::{HOLD, printed_text, with_held_lines};
use crate::rich::{RichBlock, blocks_of, is_empty};
use crate::rich_edit::RichText;
use crate::rich_rows::text_lines;
use crate::spot::{Part, Place};
use crate::text::js_trim;
use crate::view::{BlockKind, HeaderView, frame_of};

/// A part of a letter. Nothing changes their order.
#[derive(Clone, Debug, PartialEq)]
pub enum LetterBlock {
    Header(HeaderView),
    Date(String),
    /// All four lines in print order, the empty ones too.
    Recipient(Vec<(LetterField, String)>),
    Subject(String),
    Greeting(String),
    Body(Vec<RichBlock>),
    SignOff {
        closing: String,
        signature: String,
    },
}

impl LetterBlock {
    fn is_blank(&self) -> bool {
        match self {
            Self::Header(_) => false,
            Self::Body(body) => is_empty(body),
            Self::Recipient(lines) => lines.iter().all(|(_, text)| text.is_empty()),
            Self::SignOff { closing, signature } => closing.is_empty() && signature.is_empty(),
            Self::Date(text) | Self::Subject(text) | Self::Greeting(text) => text.is_empty(),
        }
    }
}

/// Every part, the empty ones too, for a page that the person types on.
pub(crate) fn all_blocks(letter: &ResolvedLetter, resume: &Resume) -> Vec<LetterBlock> {
    let line = |field| js_trim(letter.line(field).unwrap_or("")).to_owned();
    let mut blocks: Vec<_> = frame_of(resume)
        .blocks
        .into_iter()
        .filter_map(|block| match block.kind {
            BlockKind::Header(header) => Some(LetterBlock::Header(header)),
            _ => None,
        })
        .collect();
    let recipient = LetterField::RECIPIENT.map(|field| (field, line(field)));
    blocks.extend([
        LetterBlock::Date(letter_date(
            &resume.language,
            letter.line(LetterField::Date).unwrap_or(""),
        )),
        LetterBlock::Recipient(recipient.into()),
        LetterBlock::Subject(line(LetterField::Subject)),
        LetterBlock::Greeting(line(LetterField::Greeting)),
        LetterBlock::Body(blocks_of(Some(letter.body()))),
        LetterBlock::SignOff {
            closing: line(LetterField::Closing),
            signature: line(LetterField::Signature),
        },
    ]);
    blocks
}

/// The parts that hold text: what prints and what every export writes.
pub fn printed_blocks(letter: &ResolvedLetter, resume: &Resume) -> Vec<LetterBlock> {
    let mut blocks = all_blocks(letter, resume);
    blocks.retain(|block| !block.is_blank());
    blocks
}

/// The parts of a page that the person types on. Every empty line keeps its
/// place, so its placeholder has room. The empty lines of the recipient share
/// one row, so they stay empty here.
pub(crate) fn blocks_to_edit(letter: &ResolvedLetter, resume: &Resume) -> Vec<LetterBlock> {
    let mut blocks = all_blocks(letter, resume);
    let hold = |text: &mut String| {
        if js_trim(text).is_empty() {
            *text = HOLD.into();
        }
    };
    for block in &mut blocks {
        match block {
            LetterBlock::Header(header) => hold(&mut header.headline),
            LetterBlock::Date(text) | LetterBlock::Subject(text) | LetterBlock::Greeting(text) => {
                hold(text);
            }
            LetterBlock::SignOff { closing, signature } => {
                hold(closing);
                hold(signature);
            }
            LetterBlock::Recipient(_) | LetterBlock::Body(_) => {}
        }
    }
    blocks
}

/// The letter as the page draws it while a text is in use. An empty line of the
/// body keeps its height, and a line that becomes empty keeps its place. For
/// the screen only: never save it.
pub fn on_page(letter: &ResolvedLetter, open: Option<(LetterField, &RichText)>) -> ResolvedLetter {
    let mut page = letter.clone();
    let Some((field, text)) = open else {
        return page;
    };
    let is_blank = js_trim(text.text()).is_empty();
    if field != LetterField::Body {
        page.set_line(field, if is_blank { HOLD } else { text.text() });
    } else if is_blank {
        // Its hints keep the room.
        page.set_body(RichText::default().to_doc(None));
    } else {
        page.set_body(with_held_lines(text).to_doc(Some(letter.body())));
    }
    page
}

/// The text of a field as an editor opens it. Nothing for the date, which opens
/// a calendar.
pub fn opened(letter: &ResolvedLetter, field: LetterField) -> Option<RichText> {
    match field {
        LetterField::Date => None,
        LetterField::Body => Some(printed_text(Some(letter.body()))),
        _ => Some(crate::page_text::one_line(js_trim(letter.line(field)?))),
    }
}

/// The text of the letter at a place of its page. Nothing for its header, which
/// is the one of the résumé.
pub fn field_at(place: &Place) -> Option<LetterField> {
    match place.part {
        Part::Letter(field) => Some(field),
        Part::Body if place.section.as_ref() == BODY => Some(LetterField::Body),
        _ => None,
    }
}

/// The section that the places of the body name.
pub(crate) const BODY: &str = "letter-body";

/// Whether a text prints nothing, so its placeholder shows, or the hints.
pub fn is_blank(letter: &ResolvedLetter, field: LetterField) -> bool {
    match letter.line(field) {
        Some(line) => js_trim(&line.replace(HOLD, "")).is_empty(),
        None => is_empty(&blocks_of(Some(letter.body()))),
    }
}

/// Whether the letter can do without an empty line. Its placeholder shows only
/// while the pointer or the focus is at that part of the letter.
pub fn is_optional(letter: &ResolvedLetter, field: LetterField) -> bool {
    let mut recipient = LetterField::RECIPIENT.into_iter();
    field == LetterField::Subject
        || (LetterField::RECIPIENT.contains(&field)
            && recipient.any(|other| !is_blank(letter, other)))
}

fn lines<'a>(texts: impl IntoIterator<Item = &'a str>) -> String {
    let texts: Vec<_> = texts.into_iter().filter(|text| !text.is_empty()).collect();
    texts.join("\n")
}

fn block_text(block: &LetterBlock) -> String {
    match block {
        LetterBlock::Header(header) => {
            let contacts = header.contacts.iter().map(|contact| &*contact.address);
            lines(
                [&*header.name, &header.headline]
                    .into_iter()
                    .chain(contacts),
            )
        }
        LetterBlock::Recipient(recipient) => lines(recipient.iter().map(|(_, text)| &**text)),
        // A blank line parts two paragraphs. The items of a list stay together.
        LetterBlock::Body(body) => body
            .iter()
            .map(|block| text_lines(std::slice::from_ref(block)).join("\n"))
            .filter(|text| !text.is_empty())
            .collect::<Vec<_>>()
            .join("\n\n"),
        LetterBlock::SignOff { closing, signature } => lines([&**closing, signature]),
        LetterBlock::Date(text) | LetterBlock::Subject(text) | LetterBlock::Greeting(text) => {
            text.clone()
        }
    }
}

/// The letter as plain text in reading order, ready to paste into a form.
pub fn letter_to_text(letter: &ResolvedLetter, resume: &Resume) -> String {
    let blocks = printed_blocks(letter, resume);
    let texts: Vec<_> = blocks
        .iter()
        .map(block_text)
        .filter(|text| !text.is_empty())
        .collect();
    texts.join("\n\n") + "\n"
}
