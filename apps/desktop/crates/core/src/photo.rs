//! The header photo, stored in the résumé as a JPEG or PNG data URL.

use base64::Engine;
use base64::engine::general_purpose::STANDARD;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PhotoKind {
    Jpeg,
    Png,
}

/// The bytes of a photo, or nothing for a data URL of another kind and for an
/// image that is broken. A broken photo must not stop an export.
pub fn decode(data_url: &str) -> Option<(PhotoKind, Vec<u8>)> {
    let (kind, bytes) = bytes_of(data_url)?;
    image::load_from_memory_with_format(&bytes, kind.format()).ok()?;
    Some((kind, bytes))
}

/// The photo cut to a square, as the page shows it.
pub fn square(data_url: &str) -> Option<image::RgbaImage> {
    let (kind, bytes) = bytes_of(data_url)?;
    let photo = image::load_from_memory_with_format(&bytes, kind.format()).ok()?;
    let side = photo.width().min(photo.height());
    let x = (photo.width() - side) / 2;
    let y = (photo.height() - side) / 2;
    Some(photo.crop_imm(x, y, side, side).to_rgba8())
}

fn bytes_of(data_url: &str) -> Option<(PhotoKind, Vec<u8>)> {
    let kinds = [
        ("data:image/jpeg;base64,", PhotoKind::Jpeg),
        ("data:image/png;base64,", PhotoKind::Png),
    ];
    kinds.into_iter().find_map(|(prefix, kind)| {
        let data = data_url.strip_prefix(prefix)?;
        STANDARD.decode(data).ok().map(|bytes| (kind, bytes))
    })
}

impl PhotoKind {
    fn format(self) -> image::ImageFormat {
        match self {
            Self::Jpeg => image::ImageFormat::Jpeg,
            Self::Png => image::ImageFormat::Png,
        }
    }
}
