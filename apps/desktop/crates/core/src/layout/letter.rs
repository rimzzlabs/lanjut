//! The pages of a cover letter: the header and the look of its résumé, and its
//! text as prose. It mirrors `letter-block-view.tsx`, `letter-gap.ts`, and
//! `letter-flow.ts` of the web app.

use std::sync::Arc;

use super::paginate::Pages;
use super::rows::{Row, stack, with_gap};
use super::{Painter, WIDTH, painter_of};
use crate::letter_view::{self, LetterBlock, blocks_to_edit, printed_blocks};
use crate::letter_words::{LetterField, ResolvedLetter, hints};
use crate::model::Resume;
use crate::page_text::HOLD;
use crate::paragraph::{Span, Style, lines};
use crate::rich::{RichBlock, is_empty};
use crate::rich_edit::run_places;
use crate::scene::{Rgb, Scene};
use crate::spot::{Part, Place, QUIET, Source};
use crate::templates::{FOREGROUND, MUTED, Template, text};
use crate::view::{Origin, Page, frame_of};
use crate::words::fill;

/// 11 points on paper.
const SIZE: f32 = 0.9167 * 16.0;
/// A letter is read as prose, so its lines stand further apart.
const LINE_HEIGHT: f32 = 1.5;
const AFTER_HEADER: f32 = 24.0;
const BETWEEN: f32 = 16.0;
const ABOVE_SIGNATURE: f32 = 24.0;
const ITEM_GAP: f32 = 4.0;
/// The space after each placeholder in the row of the recipient.
const AFTER_WORDS: f32 = 20.0;

/// The pages of a letter that the person types on.
#[derive(Clone, Debug)]
pub struct LetterSheets {
    pub pages: Vec<Scene>,
    /// The words in the place of an empty body, and the page they stand on.
    pub hints: Option<(usize, Scene)>,
}

/// A part of the letter that a page break goes around.
type Unit = Vec<Row>;

struct Writer<'a> {
    /// Draws the texts under the header.
    text: Painter<'a>,
    /// The places of the runs of the body, on a page that the person types on.
    body: Option<Origin>,
}

/// The block of the page that a line is in, for its places.
const fn block_of(field: LetterField) -> &'static str {
    match field {
        LetterField::Date => "letter-date",
        LetterField::Name | LetterField::Role | LetterField::Company | LetterField::Address => {
            "letter-recipient"
        }
        LetterField::Subject => "letter-subject",
        LetterField::Greeting => "letter-greeting",
        LetterField::Body => letter_view::BODY,
        LetterField::Closing | LetterField::Signature => "letter-sign-off",
    }
}

impl Writer<'_> {
    fn style(&self, color: Rgb) -> Style {
        self.text.body(color)
    }

    fn line(&self, field: LetterField, text: &str) -> Unit {
        let color = match field {
            LetterField::Date => MUTED,
            _ => FOREGROUND,
        };
        let mut style = self.style(color);
        if field == LetterField::Subject {
            style.weight = 600;
        }
        self.text.spans(&[Span {
            text: text.into(),
            style,
            from: self.source(field, text),
        }])
    }

    fn source(&self, field: LetterField, text: &str) -> Vec<Source> {
        if self.body.is_none() || text.is_empty() {
            return Vec::new();
        }
        let place = Arc::new(Place {
            part: Part::Letter(field),
            section: block_of(field).into(),
            entry: "".into(),
        });
        vec![Source::whole(&place, text)]
    }

    /// The lines that print. On a page that the person types on, one row more
    /// holds a place for each line that the recipient does not have.
    fn recipient(&self, lines: &[(LetterField, String)]) -> Unit {
        let (missing, shown): (Vec<_>, Vec<_>) =
            lines.iter().partition(|(_, text)| text.is_empty());
        let mut rows: Unit = shown
            .into_iter()
            .flat_map(|(field, text)| self.line(*field, text))
            .collect();
        if self.body.is_some() {
            rows.extend(self.missing(missing.into_iter().map(|(field, _)| *field)));
        }
        rows
    }

    fn missing(&self, fields: impl Iterator<Item = LetterField>) -> Unit {
        let mut rows: Unit = Vec::new();
        let mut x = 0.0;
        for field in fields {
            let words = Span {
                text: fill(field.label_key(), &[]),
                style: self.style(QUIET),
                from: Vec::new(),
            };
            let words = lines(&[words], f32::INFINITY, self.text.line_height);
            let width = words.first().map_or(0.0, |line| line.width) + AFTER_WORDS;
            let Some(held) = self.line(field, HOLD).pop() else {
                continue;
            };
            if rows.is_empty() || (x > 0.0 && x + width > WIDTH) {
                x = 0.0;
                rows.push(Row {
                    height: held.height,
                    ..Row::default()
                });
            }
            if let Some(row) = rows.last_mut() {
                row.scene.place(held.scene, x, 0.0);
            }
            x += width;
        }
        rows
    }

    fn body(&self, body: &[RichBlock]) -> Vec<Unit> {
        let painter = Painter {
            origin: self.body.as_ref(),
            ..self.text
        };
        let mut units = Vec::new();
        let mut run = 0;
        for block in body {
            let gap = if units.is_empty() { 0.0 } else { BETWEEN };
            match block {
                RichBlock::Paragraph(runs) => {
                    let rows = painter.spans(&painter.run_spans(runs, &mut run));
                    units.push(with_gap(rows, gap));
                }
                RichBlock::List { ordered, items } => {
                    for (index, runs) in items.iter().enumerate() {
                        let marker = if *ordered {
                            format!("{}.", index + 1)
                        } else {
                            "•".into()
                        };
                        let spans = painter.run_spans(runs, &mut run);
                        let gap = if index == 0 { gap } else { ITEM_GAP };
                        units.push(with_gap(painter.list_item(marker, false, &spans), gap));
                    }
                }
            }
        }
        units
    }

    /// The parts that a page break goes around, with the space above each one.
    fn units(&self, header: &Painter, blocks: &[LetterBlock]) -> Vec<Unit> {
        let mut out = Vec::new();
        for (index, block) in blocks.iter().enumerate() {
            let gap = match index {
                0 => 0.0,
                1 => AFTER_HEADER,
                _ => BETWEEN,
            };
            let mut units = match block {
                LetterBlock::Header(view) => vec![vec![stack(header.header(view))]],
                LetterBlock::Date(text) => vec![self.line(LetterField::Date, text)],
                LetterBlock::Recipient(lines) => vec![self.recipient(lines)],
                LetterBlock::Subject(text) => vec![self.line(LetterField::Subject, text)],
                LetterBlock::Greeting(text) => vec![self.line(LetterField::Greeting, text)],
                LetterBlock::Body(body) if is_empty(body) => vec![self.empty_body()],
                LetterBlock::Body(body) => self.body(body),
                LetterBlock::SignOff { closing, signature } => {
                    let mut rows = self.line(LetterField::Closing, closing);
                    // With no closing, the two spaces above it are one.
                    let above = if rows.is_empty() {
                        ABOVE_SIGNATURE - gap
                    } else {
                        ABOVE_SIGNATURE
                    };
                    let signature = self.line(LetterField::Signature, signature);
                    rows.extend(with_gap(signature, above));
                    vec![rows]
                }
            };
            if let Some(first) = units.first_mut() {
                *first = with_gap(std::mem::take(first), gap);
            }
            out.append(&mut units);
        }
        out
    }

    /// The words in the place of an empty body: what each paragraph can say.
    fn hints(&self, language: &str) -> Row {
        let mut rows: Unit = Vec::new();
        for words in hints(language) {
            let words = Span {
                text: words.clone(),
                style: self.style(QUIET),
                from: Vec::new(),
            };
            let next = self.text.spans(&[words]);
            // An empty line parts two of them.
            let gap = rows.last().map_or(0.0, |row| row.height);
            rows.extend(with_gap(next, gap));
        }
        stack(rows)
    }

    /// The room of the hints, with the place of the body on their first line.
    fn empty_body(&self) -> Unit {
        let place = Arc::new(Place {
            part: Part::Body,
            section: letter_view::BODY.into(),
            entry: "".into(),
        });
        let mut rows = self.text.spans(&[Span {
            text: HOLD.into(),
            style: self.style(FOREGROUND),
            from: vec![Source::whole(&place, HOLD)],
        }]);
        if let Some(row) = rows.first_mut() {
            row.height = self.hints(&self.text.page.language).height;
        }
        rows
    }
}

fn writer_of(page: &Page, template: Template, on_screen: bool) -> (Painter<'_>, Writer<'_>) {
    let header = painter_of(page, template, on_screen);
    let text = Painter {
        prose: text(template.look().body, SIZE),
        line_height: page.line_height.unwrap_or(LINE_HEIGHT),
        ..header
    };
    (header, Writer { text, body: None })
}

fn lay_out(
    letter: &ResolvedLetter,
    resume: &Resume,
    template: Template,
    on_screen: bool,
) -> Vec<Scene> {
    let page = frame_of(resume);
    let (header, writer) = writer_of(&page, template, on_screen);
    let mut pages = Pages::default();
    for unit in writer.units(&header, &printed_blocks(letter, resume)) {
        pages.flow(unit);
    }
    pages.next();
    pages.done
}

/// The pages of a letter as a file draws them. Their count is the length of the
/// letter that the app tells.
pub fn letter_pages(letter: &ResolvedLetter, resume: &Resume, template: Template) -> Vec<Scene> {
    lay_out(letter, resume, template, false)
}

/// The same pages with the letter spacing of the template in the header.
pub fn letter_pages_on_screen(
    letter: &ResolvedLetter,
    resume: &Resume,
    template: Template,
) -> Vec<Scene> {
    lay_out(letter, resume, template, true)
}

/// The pages of the screen with the place of each text of the letter. Every
/// empty text has a place too, so the page can be longer than the printed one.
/// The letter comes from `letter_view::on_page`.
pub fn letter_pages_to_edit(
    letter: &ResolvedLetter,
    resume: &Resume,
    template: Template,
) -> LetterSheets {
    let page = frame_of(resume);
    let (header, mut writer) = writer_of(&page, template, true);
    writer.body = Some(Origin {
        section: letter_view::BODY.into(),
        runs: run_places(Some(letter.body())),
        ..Origin::default()
    });
    let mut pages = Pages::default();
    for unit in writer.units(&header, &blocks_to_edit(letter, resume)) {
        pages.flow(unit);
    }
    pages.next();
    let pages = pages.done;
    let is_blank = letter_view::is_blank(letter, LetterField::Body);
    let hints = pages.iter().enumerate().filter(|_| is_blank);
    let mut hints = hints.filter_map(|(index, page)| {
        let mut spots = page.spots.iter();
        let spot = spots.find(|spot| spot.place.part == Part::Body)?;
        let mut words = Scene::default();
        words.place(writer.hints(&resume.language).scene, spot.x, spot.y);
        Some((index, words))
    });
    let hints = hints.next();
    LetterSheets { pages, hints }
}
