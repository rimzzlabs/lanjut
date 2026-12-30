//! What a page draws, in the order that it reads. The preview and the PDF draw
//! the same marks, so they cannot differ. One unit is one CSS pixel.

use std::ops::Range;
use std::sync::Arc;

use crate::fonts::FaceId;
use crate::spot::Spot;

pub type Rgb = [u8; 3];

#[derive(Clone, Debug, PartialEq)]
pub struct Glyph {
    pub id: u16,
    /// The offset from the start of the run.
    pub x: f32,
    pub y: f32,
    pub advance: f32,
    /// The bytes of the run's text that this glyph draws.
    pub text: Range<usize>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Mark {
    Text {
        face: FaceId,
        size: f32,
        x: f32,
        /// The y of the baseline.
        y: f32,
        color: Rgb,
        text: String,
        glyphs: Vec<Glyph>,
    },
    Rect {
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        color: Rgb,
        opacity: f32,
    },
    /// A one pixel line of dashes, with a space as long as a dash after each.
    Dashes {
        x: f32,
        y: f32,
        width: f32,
        dash: f32,
        color: Rgb,
        opacity: f32,
    },
    Icon {
        name: &'static str,
        x: f32,
        y: f32,
        size: f32,
        color: Rgb,
    },
    /// The header photo, cut to a square with round corners.
    Photo {
        x: f32,
        y: f32,
        size: f32,
        radius: f32,
        data_url: String,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub struct Link {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub href: String,
}

/// The part of a page that one block of the document draws.
#[derive(Clone, Debug, PartialEq)]
pub struct Piece {
    /// The same in each layout, as long as the document has the block.
    pub id: Arc<str>,
    pub marks: Range<usize>,
    pub top: f32,
    pub bottom: f32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Scene {
    pub marks: Vec<Mark>,
    pub links: Vec<Link>,
    /// Where the texts come from, only on a page that the person edits.
    pub spots: Vec<Spot>,
    /// The blocks from top to bottom, only on a page of the screen.
    pub pieces: Vec<Piece>,
}

impl Mark {
    fn shift(&mut self, dx: f32, dy: f32) {
        let (Self::Text { x, y, .. }
        | Self::Rect { x, y, .. }
        | Self::Dashes { x, y, .. }
        | Self::Icon { x, y, .. }
        | Self::Photo { x, y, .. }) = self;
        *x += dx;
        *y += dy;
    }
}

impl Scene {
    /// Adds another scene, moved by `dx` and `dy`.
    pub fn place(&mut self, other: Scene, dx: f32, dy: f32) {
        self.marks.extend(other.marks.into_iter().map(|mut mark| {
            mark.shift(dx, dy);
            mark
        }));
        self.links.extend(other.links.into_iter().map(|mut link| {
            link.x += dx;
            link.y += dy;
            link
        }));
        self.spots.extend(other.spots.into_iter().map(|mut spot| {
            spot.x += dx;
            spot.y += dy;
            spot
        }));
    }
}
