//! Where each printed text comes from. The layout writes these beside its
//! marks, only for a page that the person edits, so nothing that is drawn can
//! depend on them.

use std::ops::Range;
use std::sync::Arc;

use crate::letter_words::LetterField;
use crate::paragraph::Style;
use crate::scene::Rgb;

/// The color of the words in the place of an empty text.
pub(crate) const QUIET: Rgb = [0x73, 0x73, 0x73];

/// What a text of the page is, whatever the section stores it under.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Part {
    Body,
    Name,
    Headline,
    Contact,
    Heading,
    Title,
    /// The company, the institution, or another text under the title.
    Subtitle,
    Location,
    Context,
    Start,
    End,
    ItemName,
    Level,
    /// A line of a cover letter. Its body is `Body`, as every rich text.
    Letter(LetterField),
}

impl Part {
    /// A date and a level open a list.
    pub const fn is_menu(self) -> bool {
        matches!(
            self,
            Self::Start | Self::End | Self::Level | Self::Letter(LetterField::Date)
        )
    }

    /// A text that the person types in. The others are buttons.
    pub const fn is_typed(self) -> bool {
        !self.is_menu() && !matches!(self, Self::Contact)
    }

    /// The texts that leave a placeholder on the screen when they are empty,
    /// so the person finds the way back. Every other text leaves nothing.
    pub const fn has_placeholder(self) -> bool {
        match self {
            Self::Letter(field) => field.has_placeholder(),
            _ => matches!(
                self,
                Self::Name | Self::Headline | Self::Heading | Self::Title | Self::ItemName
            ),
        }
    }
}

/// Where a text is on the page. The header has no section, and a heading has
/// no entry. The entry of a contact is its field, or the id of its link. A text
/// of a letter has its part of the letter as the section.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Place {
    pub part: Part,
    pub section: Arc<str>,
    pub entry: Arc<str>,
}

impl Place {
    /// Whether two texts are in one block of the page. The items of a grid
    /// share theirs.
    pub fn shares_block(&self, other: &Self) -> bool {
        let of_grid = |part| matches!(part, Part::ItemName | Part::Level);
        let is_heading = |part| part == Part::Heading;
        self.section == other.section
            && is_heading(self.part) == is_heading(other.part)
            && (self.section.is_empty()
                || self.entry == other.entry
                || (of_grid(self.part) && of_grid(other.part)))
    }
}

/// The part of a span that prints a text of the document.
#[derive(Clone, Debug, PartialEq)]
pub struct Source {
    pub place: Arc<Place>,
    /// The bytes of the span. An empty range marks where a value would stand.
    pub range: Range<usize>,
    /// The line of the text, counted over the lines that print.
    pub row: usize,
    /// The byte of that line that the range starts at.
    pub col: usize,
    /// The byte of the text behind each byte of the span, and its length,
    /// when capital letters changed the sizes.
    pub cuts: Option<Arc<[usize]>>,
}

impl Source {
    pub fn whole(place: &Arc<Place>, text: &str) -> Self {
        Self {
            place: place.clone(),
            range: 0..text.len(),
            row: 0,
            col: 0,
            cuts: None,
        }
    }

    /// The byte of the line behind a byte of the span.
    pub(crate) fn col_at(&self, byte: usize) -> usize {
        match &self.cuts {
            Some(cuts) => self.col + cuts[byte.min(cuts.len() - 1)],
            None => self.col + byte.saturating_sub(self.range.start),
        }
    }
}

/// The bytes behind a text that was set in capital letters.
pub(crate) fn cuts_of(text: &str) -> Arc<[usize]> {
    let bytes = text.char_indices().flat_map(|(at, letter)| {
        let size: usize = letter.to_uppercase().map(char::len_utf8).sum();
        std::iter::repeat_n(at, size)
    });
    bytes.chain([text.len()]).collect()
}

/// One printed line of one text, in the coordinates of its scene.
#[derive(Clone, Debug, PartialEq)]
pub struct Spot {
    pub place: Arc<Place>,
    pub row: usize,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    /// The baseline from the top of the box.
    pub baseline: f32,
    /// The bytes of the text that a caret can stand before, each with its x
    /// from the left of the box. The last one is the end. A value that is not
    /// there has none.
    pub stops: Vec<(usize, f32)>,
    /// The width of a space, which the end of a line does not print.
    pub space: f32,
    pub style: Arc<Style>,
    /// The text prints in capital letters.
    pub upper: bool,
}

impl Spot {
    pub fn start(&self) -> usize {
        self.stops.first().map_or(0, |stop| stop.0)
    }

    pub fn end(&self) -> usize {
        self.stops.last().map_or(0, |stop| stop.0)
    }

    /// The x of a caret before a byte, from the left of the scene.
    pub fn caret(&self, col: usize) -> f32 {
        let at = self.stops.iter().find(|stop| stop.0 >= col);
        let over = col.saturating_sub(self.end()) as f32;
        self.x + at.map_or(self.width + over * self.space, |stop| stop.1)
    }

    /// The byte that is closest to an x.
    pub fn closest(&self, x: f32) -> usize {
        let far = |stop: &&(usize, f32)| (self.x + stop.1 - x).abs();
        let stop = self
            .stops
            .iter()
            .min_by(|one, other| far(one).total_cmp(&far(other)));
        stop.map_or(0, |stop| stop.0)
    }
}

impl Spot {
    /// The words that stand in the place of an empty text, with the letters of
    /// the text itself.
    pub fn placeholder(&self, words: &str) -> crate::scene::Scene {
        let style = Style {
            color: QUIET,
            underline: false,
            href: None,
            ..(*self.style).clone()
        };
        let text = if self.upper {
            words.to_uppercase()
        } else {
            words.into()
        };
        let span = crate::paragraph::Span {
            text,
            style,
            from: Vec::new(),
        };
        let mut scene = crate::scene::Scene::default();
        for line in crate::paragraph::lines(&[span], f32::INFINITY, 1.0) {
            scene.place(line.scene, self.x, self.y + self.baseline - line.baseline);
        }
        scene
    }
}
