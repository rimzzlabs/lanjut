//! The font of the code. No Mac has the one of Windows.

use gpui::App;

/// The name of the font in the files of the templates.
const FAMILY: &str = "GeistMono";

/// Runs before the first window, because gpui remembers a font that it did not
/// find.
pub fn load(cx: &mut App) {
    crate::faces::load_family(FAMILY, cx);
}

#[cfg(test)]
mod tests {
    use lanjut_core::fonts::{FILES, FaceId};

    use super::*;
    use crate::editor::code::MONO;

    /// `cargo test` has no text system of macOS, so this reads the files.
    #[test]
    fn each_letter_of_the_code_is_equally_wide() {
        let faces: Vec<_> = (0..FILES.len())
            .map(FaceId)
            .filter(|face| face.file().family == FAMILY)
            .collect();
        assert_eq!(faces.len(), 2);
        for id in faces {
            assert_eq!(id.system_family(), MONO);
            let face = id.face();
            let wide = |c| face.glyph_hor_advance(face.glyph_index(c).unwrap());
            for c in "iWm .#{}\"äöüÄÖÜßéèçñãõ".chars() {
                assert_eq!(wide(c), wide('0'), "{c:?}");
            }
        }
    }
}
