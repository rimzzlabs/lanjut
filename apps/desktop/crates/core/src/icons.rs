//! The contact icons of the header, from Phosphor (MIT). The fixture script
//! writes the files.

macro_rules! icons {
    ($($name:literal),+ $(,)?) => {
        /// The name and the SVG file of each icon.
        pub const ICONS: &[(&str, &str)] = &[
            $(($name, include_str!(concat!("../assets/icons/", $name, ".svg")))),+
        ];
    };
}

icons! {
    "artstation",
    "behance",
    "dribbble",
    "email",
    "figma",
    "github",
    "gitlab",
    "huggingface",
    "instagram",
    "kaggle",
    "link",
    "linkedin",
    "location",
    "medium",
    "orcid",
    "other",
    "phone",
    "researchgate",
    "scholar",
    "soundcloud",
    "stackoverflow",
    "substack",
    "tiktok",
    "vimeo",
    "website",
    "x",
    "youtube",
}

/// The side of the square that each icon is drawn in.
pub const VIEW_BOX: f32 = 256.0;

pub fn svg(name: &str) -> Option<&'static str> {
    ICONS.iter().find(|icon| icon.0 == name).map(|icon| icon.1)
}

/// The path data of an icon. Each file has one path.
pub fn path_data(name: &str) -> Option<&'static str> {
    let start = svg(name)?.split_once(" d=\"")?.1;
    start.split_once('"').map(|parts| parts.0)
}
