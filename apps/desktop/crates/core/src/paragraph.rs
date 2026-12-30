//! Turns styled text into lines of placed glyphs.

use std::ops::Range;
use std::sync::OnceLock;

use rustybuzz::{Direction, Feature, UnicodeBuffer};
use unicode_linebreak::{BreakOpportunity, linebreaks};

use crate::fonts::{FaceId, face_of, fallbacks};
use crate::scene::{Glyph, Link, Mark, Rgb, Scene};
use crate::spot::{Source, Spot};

#[derive(Clone, Debug, PartialEq)]
pub struct Style {
    pub family: &'static str,
    pub weight: u16,
    pub italic: bool,
    pub size: f32,
    pub color: Rgb,
    pub underline: bool,
    pub href: Option<String>,
    pub letter_spacing: f32,
    pub kerning: bool,
    /// Digits of one width.
    pub tabular: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Span {
    pub text: String,
    pub style: Style,
    /// The texts of the document that this one prints, in their order.
    pub from: Vec<Source>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextAlign {
    Left,
    Center,
    Right,
}

/// One line of text, with its own top left corner as the origin.
#[derive(Clone, Debug, Default)]
pub struct Line {
    pub scene: Scene,
    pub width: f32,
    pub height: f32,
    pub baseline: f32,
}

/// A piece of the paragraph with one style and one font.
struct Piece {
    span: usize,
    face: FaceId,
    text: Range<usize>,
    glyphs: Vec<Glyph>,
}

fn features(style: &Style) -> &'static [Feature] {
    static FEATURES: OnceLock<[Vec<Feature>; 4]> = OnceLock::new();
    let sets = FEATURES.get_or_init(|| {
        let set = |kerning: bool, tabular: bool| {
            let feature = |tag: &[u8; 4], value| {
                Feature::new(rustybuzz::ttf_parser::Tag::from_bytes(tag), value, ..)
            };
            // A ligature is one glyph for several letters, and many résumé
            // parsers then lose the letters.
            let mut features = [b"liga", b"clig", b"dlig", b"hlig", b"calt", b"rlig"]
                .map(|tag| feature(tag, 0))
                .to_vec();
            if !kerning {
                features.push(feature(b"kern", 0));
            }
            if tabular {
                features.push(feature(b"tnum", 1));
            }
            features
        };
        [
            set(false, false),
            set(false, true),
            set(true, false),
            set(true, true),
        ]
    });
    &sets[usize::from(style.kerning) * 2 + usize::from(style.tabular)]
}

/// White space as CSS shows it: each run is one space, and none at the start.
fn collapse(spans: &[Span]) -> (String, Vec<Range<usize>>) {
    let mut text = String::new();
    let mut ranges = Vec::new();
    for span in spans {
        let start = text.len();
        for c in span.text.chars() {
            if matches!(c, ' ' | '\t' | '\n' | '\r' | '\u{c}') {
                if !text.is_empty() && !text.ends_with(' ') {
                    text.push(' ');
                }
            } else if !c.is_control() {
                text.push(c);
            }
        }
        ranges.push(start..text.len());
    }
    (text, ranges)
}

/// Marks that belong to the character before them, so they never start a font.
fn joins_previous(c: char) -> bool {
    matches!(c, ' ' | '\u{200d}' | '\u{fe00}'..='\u{fe0f}' | '\u{300}'..='\u{36f}')
}

fn face_for(c: char, style: &Style, previous: Option<FaceId>) -> FaceId {
    let own = face_of(style.family, style.weight, style.italic);
    if let Some(previous) = previous
        && joins_previous(c)
        && (previous.has(c) || !own.has(c))
    {
        return previous;
    }
    std::iter::once(own)
        .chain(fallbacks(style.family, style.weight))
        .find(|face| face.has(c))
        .unwrap_or(own)
}

fn shape(text: &str, face: FaceId, style: &Style) -> Vec<Glyph> {
    let mut buffer = UnicodeBuffer::new();
    buffer.push_str(text);
    buffer.guess_segment_properties();
    buffer.set_direction(Direction::LeftToRight);
    let font = face.face();
    let scale = style.size / font.units_per_em() as f32;
    let shaped = rustybuzz::shape(font, features(style), buffer);
    let infos = shaped.glyph_infos();
    let mut x = 0.0;
    infos
        .iter()
        .zip(shaped.glyph_positions())
        .enumerate()
        .map(|(index, (info, position))| {
            let start = info.cluster as usize;
            let end = infos[index..]
                .iter()
                .map(|next| next.cluster as usize)
                .find(|next| *next > start)
                .unwrap_or(text.len());
            let last_of_cluster = infos
                .get(index + 1)
                .is_none_or(|next| next.cluster != info.cluster);
            let spacing = if last_of_cluster {
                style.letter_spacing
            } else {
                0.0
            };
            let advance = position.x_advance as f32 * scale + spacing;
            let glyph = Glyph {
                id: info.glyph_id as u16,
                x: x + position.x_offset as f32 * scale,
                y: -(position.y_offset as f32) * scale,
                advance,
                text: start..end,
            };
            x += advance;
            glyph
        })
        .collect()
}

fn pieces(text: &str, ranges: &[Range<usize>], spans: &[Span]) -> Vec<Piece> {
    let mut pieces: Vec<Piece> = Vec::new();
    for (span, range) in ranges.iter().enumerate() {
        let style = &spans[span].style;
        for (offset, c) in text[range.clone()].char_indices() {
            let at = range.start + offset;
            let end = at + c.len_utf8();
            let open = pieces.last_mut().filter(|piece| piece.span == span);
            let face = face_for(c, style, open.as_ref().map(|piece| piece.face));
            match open {
                Some(piece) if piece.face == face => piece.text.end = end,
                _ => pieces.push(Piece {
                    span,
                    face,
                    text: at..end,
                    glyphs: Vec::new(),
                }),
            }
        }
    }
    for piece in &mut pieces {
        piece.glyphs = shape(
            &text[piece.text.clone()],
            piece.face,
            &spans[piece.span].style,
        );
    }
    pieces
}

/// The x of each byte that starts a glyph cluster, and of the end.
fn positions(text: &str, pieces: &[Piece]) -> Vec<(usize, f32)> {
    let mut x = 0.0;
    let mut out: Vec<(usize, f32)> = Vec::new();
    for piece in pieces {
        for glyph in &piece.glyphs {
            let at = piece.text.start + glyph.text.start;
            if out.last().is_none_or(|last| last.0 < at) {
                out.push((at, x));
            }
            x += glyph.advance;
        }
    }
    out.push((text.len(), x));
    out
}

fn x_at(positions: &[(usize, f32)], byte: usize) -> f32 {
    let index = positions.partition_point(|position| position.0 < byte);
    positions[index.min(positions.len() - 1)].1
}

/// Whether a break here would cut a web address in two. A parser reads the
/// halves as two addresses.
fn cuts_address(text: &str, at: usize) -> bool {
    let start = text[..at].rfind(' ').map_or(0, |space| space + 1);
    let end = text[at..].find(' ').map_or(text.len(), |space| at + space);
    start < at && at < end && text[start..end].contains("://")
}

/// Fits the text into lines, first at the places where a line may break, and
/// inside a word only when the word alone is wider than the line.
fn break_lines(text: &str, positions: &[(usize, f32)], width: f32) -> Vec<Range<usize>> {
    // A rounding error must not wrap a line that was measured to fit.
    let limit = width + 0.01;
    let mut lines = Vec::new();
    let mut start = 0;
    let mut fits: Option<usize> = None;
    let trimmed = |start: usize, end: usize| start + text[start..end].trim_end_matches(' ').len();
    let measure =
        |start: usize, end: usize| x_at(positions, trimmed(start, end)) - x_at(positions, start);
    for (at, kind) in linebreaks(text).filter(|(at, _)| !cuts_address(text, *at)) {
        while measure(start, at) > limit {
            let end = fits.take().unwrap_or_else(|| {
                let cut = positions
                    .iter()
                    .map(|position| position.0)
                    .filter(|byte| *byte > start && *byte < at)
                    .take_while(|byte| measure(start, *byte) <= limit)
                    .last();
                let first = positions.iter().map(|p| p.0).find(|byte| *byte > start);
                cut.or(first).unwrap_or(at)
            });
            lines.push(start..trimmed(start, end));
            start = end;
            if start >= at {
                break;
            }
        }
        if kind == BreakOpportunity::Mandatory && at < text.len() {
            lines.push(start..trimmed(start, at));
            start = at;
            fits = None;
        } else {
            fits = (at > start).then_some(at);
        }
    }
    if start < text.len() {
        lines.push(start..trimmed(start, text.len()));
    }
    lines.retain(|line| !line.is_empty());
    lines
}

struct Metrics {
    ascent: f32,
    descent: f32,
}

fn metrics(style: &Style) -> Metrics {
    let face = face_of(style.family, style.weight, style.italic).face();
    let scale = style.size / face.units_per_em() as f32;
    Metrics {
        ascent: f32::from(face.ascender()) * scale,
        descent: -f32::from(face.descender()) * scale,
    }
}

fn underline(face: FaceId, size: f32) -> (f32, f32) {
    let font = face.face();
    let scale = size / font.units_per_em() as f32;
    font.underline_metrics()
        .map_or((size * 0.1, size * 0.05), |line| {
            let thickness = (f32::from(line.thickness) * scale).max(0.5);
            // A few fonts put the line at the feet of the letters. A browser
            // always leaves a gap there.
            let offset = -f32::from(line.position) * scale - thickness / 2.0;
            (offset.max(size * 0.1), thickness)
        })
}

/// Draws the part of a piece that is on the line.
fn draw_piece(line: &mut Line, piece: &Piece, part: Range<usize>, context: (&str, &Style)) {
    let (text, style) = context;
    let inside = |glyph: &&Glyph| part.contains(&(piece.text.start + glyph.text.start));
    let glyphs: Vec<_> = piece.glyphs.iter().filter(inside).cloned().collect();
    let Some(origin) = piece.glyphs.iter().find(inside).map(|first| {
        // The pen position, which an offset of the first glyph does not move.
        let before = piece.glyphs.iter().take_while(|glyph| !inside(glyph));
        let pen: f32 = before.map(|glyph| glyph.advance).sum();
        (pen, first.text.start)
    }) else {
        return;
    };
    let width: f32 = glyphs.iter().map(|glyph| glyph.advance).sum();
    let glyphs = glyphs
        .into_iter()
        .map(|glyph| Glyph {
            x: glyph.x - origin.0,
            text: glyph.text.start - origin.1..glyph.text.end - origin.1,
            ..glyph
        })
        .collect();
    let x = line.width;
    line.scene.marks.push(Mark::Text {
        face: piece.face,
        size: style.size,
        x,
        y: line.baseline,
        color: style.color,
        text: text[part].to_owned(),
        glyphs,
    });
    if style.underline {
        let (offset, thickness) = underline(piece.face, style.size);
        line.scene.marks.push(Mark::Rect {
            x,
            y: line.baseline + offset,
            width,
            height: thickness,
            color: style.color,
            opacity: 1.0,
        });
    }
    if let Some(href) = &style.href {
        match line.scene.links.last_mut() {
            Some(link) if link.href == *href && (link.x + link.width - x).abs() < 0.01 => {
                link.width += width;
            }
            _ => line.scene.links.push(Link {
                x,
                y: 0.0,
                width,
                height: line.height,
                href: href.clone(),
            }),
        }
    }
    line.width += width;
}

/// The width that a space takes at the end of a line.
fn space_of(style: &Style) -> f32 {
    let font = face_of(style.family, style.weight, style.italic).face();
    let advance = font
        .glyph_index(' ')
        .and_then(|space| font.glyph_hor_advance(space));
    let em = font.units_per_em() as f32;
    advance.map_or(0.0, |advance| {
        f32::from(advance) * style.size / em + style.letter_spacing
    })
}

/// Tells which text of the document each part of a line prints.
struct Origins<'a> {
    spans: &'a [Span],
    text: &'a str,
    ranges: &'a [Range<usize>],
    positions: &'a [(usize, f32)],
    /// The byte of its span behind each byte of the text.
    bytes: Vec<usize>,
}

impl<'a> Origins<'a> {
    fn new(
        spans: &'a [Span],
        (text, ranges): (&'a str, &'a [Range<usize>]),
        positions: &'a [(usize, f32)],
    ) -> Option<Self> {
        if spans.iter().all(|span| span.from.is_empty()) {
            return None;
        }
        // The same walk as `collapse`.
        let mut bytes = Vec::with_capacity(text.len());
        let mut ends_with_space = true;
        for span in spans {
            for (at, c) in span.text.char_indices() {
                if matches!(c, ' ' | '\t' | '\n' | '\r' | '\u{c}') {
                    if !ends_with_space {
                        bytes.push(at);
                    }
                    ends_with_space = true;
                } else if !c.is_control() {
                    bytes.extend(at..at + c.len_utf8());
                    ends_with_space = false;
                }
            }
        }
        (bytes.len() == text.len()).then_some(Self {
            spans,
            text,
            ranges,
            positions,
            bytes,
        })
    }

    /// The part of the text that a source prints.
    fn printed(&self, span: usize, source: &Source) -> Range<usize> {
        let range = self.ranges[span].clone();
        let bytes = &self.bytes[range.clone()];
        let from = bytes.partition_point(|byte| *byte < source.range.start);
        let to = bytes.partition_point(|byte| *byte < source.range.end);
        range.start + from..range.start + to
    }

    fn mark(&self, line: &mut Line, range: &Range<usize>, is_last: bool) {
        let left = x_at(self.positions, range.start);
        for (index, span) in self.spans.iter().enumerate() {
            for source in &span.from {
                let printed = self.printed(index, source);
                let spot = |from: usize, to: usize| Spot {
                    place: source.place.clone(),
                    row: source.row,
                    x: x_at(self.positions, from) - left,
                    y: 0.0,
                    width: x_at(self.positions, to) - x_at(self.positions, from),
                    height: line.height,
                    baseline: line.baseline,
                    stops: Vec::new(),
                    space: space_of(&span.style),
                    style: span.style.clone().into(),
                    upper: source.cuts.is_some(),
                };
                if source.range.is_empty() {
                    let at = printed.start;
                    if range.contains(&at) || (is_last && at >= range.end) {
                        let at = at.min(range.end);
                        line.scene.spots.push(spot(at, at));
                    }
                    continue;
                }
                let from = printed.start.max(range.start);
                let to = printed.end.min(range.end);
                if from >= to {
                    continue;
                }
                let mut next = spot(from, to);
                let mut stops: Vec<(usize, f32)> = self
                    .positions
                    .iter()
                    .filter(|(byte, _)| (from..to).contains(byte))
                    .map(|(byte, x)| (source.col_at(self.bytes[*byte]), x - left - next.x))
                    .collect();
                let last = self.text[..to]
                    .chars()
                    .next_back()
                    .map_or(0, char::len_utf8);
                let end = source.col_at(self.bytes[to - last]);
                let end = match &source.cuts {
                    None => end + last,
                    Some(cuts) => {
                        let more = cuts.iter().find(|cut| source.col + **cut > end);
                        more.map_or(end, |cut| source.col + cut)
                    }
                };
                stops.push((end, next.width));
                stops.dedup_by_key(|stop| stop.0);
                match line.scene.spots.last_mut() {
                    Some(open) if open.place == source.place && open.row == source.row => {
                        let shift = next.x - open.x;
                        open.stops.pop();
                        open.stops
                            .extend(stops.into_iter().map(|(col, x)| (col, x + shift)));
                        open.stops.dedup_by_key(|stop| stop.0);
                        open.width = shift + next.width;
                    }
                    _ => {
                        next.stops = stops;
                        line.scene.spots.push(next);
                    }
                }
            }
        }
    }
}

/// Lays text out in lines of at most `width`. Text with nothing to show gives
/// no line, as an empty paragraph has no height in the web app.
pub fn lines(spans: &[Span], width: f32, line_height: f32) -> Vec<Line> {
    let (text, ranges) = collapse(spans);
    let Some(first) = spans.first().filter(|_| !text.trim().is_empty()) else {
        return Vec::new();
    };
    let pieces = pieces(&text, &ranges, spans);
    let positions = positions(&text, &pieces);
    let metrics = metrics(&first.style);
    let height = first.style.size * line_height;
    let baseline = (height - metrics.ascent - metrics.descent) / 2.0 + metrics.ascent;
    let origins = Origins::new(spans, (&text, &ranges), &positions);
    let broken = break_lines(&text, &positions, width);
    let count = broken.len();
    broken
        .into_iter()
        .enumerate()
        .map(|(index, range)| {
            let mut line = Line {
                height,
                baseline,
                ..Line::default()
            };
            for piece in &pieces {
                let start = piece.text.start.max(range.start);
                let end = piece.text.end.min(range.end);
                if start < end {
                    let style = &spans[piece.span].style;
                    draw_piece(&mut line, piece, start..end, (&text, style));
                }
            }
            if let Some(origins) = &origins {
                origins.mark(&mut line, &range, index + 1 == count);
            }
            line
        })
        .collect()
}

/// Where a line of `inner` width starts in a box of `outer` width.
pub fn align_x(align: TextAlign, inner: f32, outer: f32) -> f32 {
    match align {
        TextAlign::Left => 0.0,
        TextAlign::Center => (outer - inner) / 2.0,
        TextAlign::Right => outer - inner,
    }
}
