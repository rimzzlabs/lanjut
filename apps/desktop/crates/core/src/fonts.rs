//! The document fonts, the same files that the web app serves
//! (`apps/web/public/fonts`, `apps/web/src/lib/fonts.ts`). They are part of the
//! exe, so the preview and the PDF never depend on what is installed.

use std::sync::OnceLock;

use rustybuzz::Face;

/// One font file. Faces compare by their place in the table.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct FaceId(pub usize);

pub struct FontFile {
    /// The family of the catalog, not the name inside the file.
    pub family: &'static str,
    pub weight: u16,
    pub italic: bool,
    pub data: &'static [u8],
}

macro_rules! file {
    ($family:literal, $variant:literal, $weight:literal, $italic:literal) => {
        FontFile {
            family: $family,
            weight: $weight,
            italic: $italic,
            data: include_bytes!(concat!(
                "../../../../web/public/fonts/",
                $family,
                "-",
                $variant,
                ".ttf"
            )),
        }
    };
}

macro_rules! table {
    ($($family:literal: [$($variant:ident),+]),+ $(,)?) => {
        &[$($(table!(@ $family, $variant)),+),+]
    };
    (@ $family:literal, only) => {
        FontFile {
            family: $family,
            weight: 400,
            italic: false,
            data: include_bytes!(concat!("../../../../web/public/fonts/", $family, ".ttf")),
        }
    };
    (@ $family:literal, regular) => { file!($family, "Regular", 400, false) };
    (@ $family:literal, semibold) => { file!($family, "SemiBold", 600, false) };
    (@ $family:literal, bold) => { file!($family, "Bold", 700, false) };
    (@ $family:literal, italic) => { file!($family, "Italic", 400, true) };
    (@ $family:literal, bolditalic) => { file!($family, "BoldItalic", 700, true) };
}

/// A family whose "•" is a square. It has no other character.
pub const SQUARE_BULLET: &str = "SquareBullet";

pub static FILES: &[FontFile] = table! {
    "Inter": [regular, semibold, bold, italic, bolditalic],
    "Carlito": [regular, bold, italic, bolditalic],
    "Arimo": [regular, semibold, bold, italic, bolditalic],
    "Roboto": [regular, semibold, bold, italic, bolditalic],
    "OpenSans": [regular, semibold, bold, italic, bolditalic],
    "SourceSans3": [regular, semibold, bold, italic, bolditalic],
    "Lora": [regular, bold, italic, bolditalic],
    "Tinos": [regular, bold, italic, bolditalic],
    "EBGaramond": [regular, semibold, bold, italic, bolditalic],
    "SourceSerif4": [regular, semibold, bold, italic, bolditalic],
    "Merriweather": [regular, bold, italic, bolditalic],
    "GeistMono": [regular, bold],
    "JetBrainsMono": [regular, semibold, bold, italic, bolditalic],
    "CourierPrime": [regular, bold, italic, bolditalic],
    "IBMPlexMono": [regular, semibold, bold, italic, bolditalic],
    "NotoSansSC": [regular, bold],
    "NotoSerifSC": [regular, bold],
    "SquareBullet": [only],
};

/// The id, the family, and the name in the menu of each font a person can pick.
pub const CATALOG: [(&str, &str, &str); 15] = [
    ("inter", "Inter", "Inter"),
    ("carlito", "Carlito", "Carlito"),
    ("arimo", "Arimo", "Arimo"),
    ("roboto", "Roboto", "Roboto"),
    ("open-sans", "OpenSans", "Open Sans"),
    ("source-sans-3", "SourceSans3", "Source Sans 3"),
    ("lora", "Lora", "Lora"),
    ("tinos", "Tinos", "Tinos"),
    ("eb-garamond", "EBGaramond", "EB Garamond"),
    ("source-serif-4", "SourceSerif4", "Source Serif 4"),
    ("merriweather", "Merriweather", "Merriweather"),
    ("geist-mono", "GeistMono", "Geist Mono"),
    ("jetbrains-mono", "JetBrainsMono", "JetBrains Mono"),
    ("courier-prime", "CourierPrime", "Courier Prime"),
    ("ibm-plex-mono", "IBMPlexMono", "IBM Plex Mono"),
];

const SERIF: [&str; 6] = [
    "Lora",
    "Tinos",
    "EBGaramond",
    "SourceSerif4",
    "Merriweather",
    "NotoSerifSC",
];

pub fn is_serif(family: &str) -> bool {
    SERIF.contains(&family)
}

pub fn catalog_family(id: Option<&str>) -> Option<&'static str> {
    let id = id?;
    CATALOG.iter().find(|font| font.0 == id).map(|font| font.1)
}

/// The face of a family that a browser would pick: a missing SemiBold gives
/// Bold, and a missing italic gives the upright face.
pub fn face_of(family: &str, weight: u16, italic: bool) -> FaceId {
    let matching = |italic: bool| {
        FILES
            .iter()
            .enumerate()
            .filter(move |(_, file)| file.family == family && file.italic == italic)
    };
    let pick = |italic: bool| {
        let wanted = matching(italic).find(|(_, file)| file.weight >= weight);
        wanted.or_else(|| matching(italic).next_back())
    };
    let found = if italic { pick(true) } else { None };
    FaceId(found.or_else(|| pick(false)).map_or(0, |(index, _)| index))
}

/// The faces to try after the style's own, in order.
pub fn fallbacks(family: &str, weight: u16) -> [FaceId; 2] {
    let script = if is_serif(family) {
        "NotoSerifSC"
    } else {
        "NotoSansSC"
    };
    [
        face_of("Inter", weight, false),
        face_of(script, weight, false),
    ]
}

impl FaceId {
    pub fn file(self) -> &'static FontFile {
        &FILES[self.0]
    }

    /// The parsed font. Each file is read once.
    pub fn face(self) -> &'static Face<'static> {
        static FACES: OnceLock<Vec<OnceLock<Face<'static>>>> = OnceLock::new();
        let faces = FACES.get_or_init(|| FILES.iter().map(|_| OnceLock::new()).collect());
        faces[self.0].get_or_init(|| {
            // The fonts are part of the build, and a test reads each one.
            Face::from_slice(self.file().data, 0).expect("a bundled font is valid")
        })
    }

    /// The family name inside the file, which the operating system finds it by.
    pub fn system_family(self) -> String {
        const FAMILY: u16 = 1;
        const TYPOGRAPHIC_FAMILY: u16 = 16;
        let name = |id: u16| {
            self.face()
                .names()
                .into_iter()
                .filter(|name| name.name_id == id && name.is_unicode())
                .find_map(|name| name.to_string())
        };
        name(TYPOGRAPHIC_FAMILY)
            .or_else(|| name(FAMILY))
            .unwrap_or_else(|| self.file().family.into())
    }

    pub fn has(self, c: char) -> bool {
        self.face().glyph_index(c).is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_font_file_reads_and_every_catalog_font_has_a_face() {
        for index in 0..FILES.len() {
            assert!(FaceId(index).face().units_per_em() > 0);
        }
        for (_, family, _) in CATALOG {
            assert_eq!(face_of(family, 400, false).file().family, family);
        }
    }

    #[test]
    fn a_missing_style_gives_the_nearest_one() {
        assert_eq!(face_of("Lora", 600, false).file().weight, 700);
        assert_eq!(face_of("Inter", 600, false).file().weight, 600);
        assert!(face_of("Inter", 600, true).file().italic);
        assert!(!face_of("GeistMono", 400, true).file().italic);
    }
}
