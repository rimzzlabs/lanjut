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

/// An image as a browser shows it. A phone saves the picture as its sensor saw
/// it, with a note that says how to turn it.
fn upright(bytes: &[u8]) -> Option<image::DynamicImage> {
    use image::ImageDecoder as _;
    let reader = image::ImageReader::new(std::io::Cursor::new(bytes));
    let mut decoder = reader.with_guessed_format().ok()?.into_decoder().ok()?;
    let turn = decoder.orientation();
    let mut photo = image::DynamicImage::from_decoder(decoder).ok()?;
    if let Ok(turn) = turn {
        photo.apply_orientation(turn);
    }
    Some(photo)
}

const SIDE: u32 = 256;
const QUALITY: u8 = 85;

/// An image file as the photo of a résumé: a square of 256px on white, as a
/// JPEG data URL. Nothing for a file that is no image.
pub fn from_file(bytes: &[u8]) -> Option<String> {
    let photo = upright(bytes)?;
    let side = photo.width().min(photo.height());
    let x = (photo.width() - side) / 2;
    let y = (photo.height() - side) / 2;
    let photo = photo
        .crop_imm(x, y, side, side)
        .resize_exact(SIDE, SIDE, image::imageops::FilterType::Triangle)
        .to_rgba8();
    let flat = image::RgbImage::from_fn(SIDE, SIDE, |x, y| {
        let [red, green, blue, alpha] = photo.get_pixel(x, y).0;
        let on_white = |channel: u8| {
            let alpha = u16::from(alpha);
            ((u16::from(channel) * alpha + 255 * (255 - alpha)) / 255) as u8
        };
        image::Rgb([red, green, blue].map(on_white))
    });
    let mut file = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut file, QUALITY)
        .encode_image(&flat)
        .ok()?;
    Some(format!("data:image/jpeg;base64,{}", STANDARD.encode(file)))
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
