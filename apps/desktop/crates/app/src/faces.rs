//! Gives the résumé fonts to the window's text system. The layout shapes its
//! own text, so the window needs only the same font files to draw the glyphs.

use std::borrow::Cow;
use std::collections::{HashMap, HashSet};

use gpui::{App, Font, FontId, FontStyle, FontWeight, Global, px};
use lanjut_core::fonts::{FILES, FaceId, SQUARE_BULLET};
use lanjut_core::scene::{Mark, Scene};

#[derive(Default)]
struct Faces {
    families: HashSet<&'static str>,
    ids: HashMap<FaceId, FontId>,
}

impl Global for Faces {}

fn font_of(face: FaceId) -> Font {
    let file = face.file();
    let mut font = gpui::font(face.system_family());
    font.weight = FontWeight(f32::from(file.weight));
    if file.italic {
        font.style = FontStyle::Italic;
    }
    font
}

/// Whether the text system draws a face with the outlines that the layout
/// measured. Another weight, or another font of the same name, does not.
pub fn matches(face: FaceId, id: FontId, cx: &App) -> bool {
    let outlines = face.face();
    let units = px(f32::from(outlines.units_per_em() as u16));
    // The font of the square bullet has no letters.
    let letters: &[char] = if face.file().family == SQUARE_BULLET {
        &['•']
    } else {
        &['a', 'g', 'R']
    };
    letters.iter().copied().all(|c| {
        let expected = outlines
            .glyph_index(c)
            .and_then(|glyph| outlines.glyph_bounding_box(glyph));
        let drawn = cx.text_system().typographic_bounds(id, units, c);
        match (expected, drawn) {
            (Some(expected), Ok(drawn)) => {
                (f32::from(drawn.size.width) - f32::from(expected.width())).abs() < 3.0
            }
            _ => false,
        }
    })
}

/// Faces that Windows does not offer, although their files are loaded. The
/// preview draws them with the next weight of the family. The PDF is right.
pub const DRAWN_BOLDER: [(&str, u16); 1] = [("JetBrainsMono", 600)];

/// Loads a whole family, because the text system keeps the first face that it
/// finds for a weight.
pub fn load_family(family: &'static str, cx: &mut App) {
    if !cx.default_global::<Faces>().families.insert(family) {
        return;
    }
    let faces = || {
        (0..FILES.len())
            .map(FaceId)
            .filter(|face| face.file().family == family)
    };
    let data = faces()
        .map(|face| Cow::Borrowed(face.file().data))
        .collect();
    if cx.text_system().add_fonts(data).is_err() {
        return;
    }
    for face in faces() {
        let id = cx.text_system().resolve_font(&font_of(face));
        cx.default_global::<Faces>().ids.insert(face, id);
    }
}

/// Loads the fonts that some pages draw with.
pub fn load<'a>(scenes: impl IntoIterator<Item = &'a Scene>, cx: &mut App) {
    let families: HashSet<_> = scenes
        .into_iter()
        .flat_map(|scene| &scene.marks)
        .filter_map(|mark| match mark {
            Mark::Text { face, .. } => Some(face.file().family),
            _ => None,
        })
        .collect();
    for family in families {
        load_family(family, cx);
    }
}

pub fn id(face: FaceId, cx: &App) -> Option<FontId> {
    cx.try_global::<Faces>()?.ids.get(&face).copied()
}
