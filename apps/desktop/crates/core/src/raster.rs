//! Draws a page into pixels. The window shows small sheets as such images,
//! because a page has some thousand glyphs, too many to draw for each of the
//! sheets of a library in every frame.

use std::collections::HashMap;

use kurbo::{BezPath, PathEl};
use rustybuzz::ttf_parser::{GlyphId, OutlineBuilder};
use tiny_skia::{
    Color, FillRule, FilterQuality, Paint, Path, PathBuilder, Pattern, Pixmap, Rect, SpreadMode,
    Transform,
};

use crate::fonts::FaceId;
use crate::icons::{VIEW_BOX, path_data};
use crate::layout::{PAGE_HEIGHT, PAGE_WIDTH};
use crate::photo;
use crate::scene::{Mark, Rgb, Scene};

/// Below this many pixels, the dashes of a rule would run into each other.
const SMALLEST_DASH: f32 = 0.7;

#[derive(Default)]
struct Outline(PathBuilder);

impl OutlineBuilder for Outline {
    fn move_to(&mut self, x: f32, y: f32) {
        self.0.move_to(x, y);
    }
    fn line_to(&mut self, x: f32, y: f32) {
        self.0.line_to(x, y);
    }
    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        self.0.quad_to(x1, y1, x, y);
    }
    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        self.0.cubic_to(x1, y1, x2, y2, x, y);
    }
    fn close(&mut self) {
        self.0.close();
    }
}

fn from_kurbo(path: &BezPath) -> Option<Path> {
    let mut out = PathBuilder::new();
    let xy = |point: kurbo::Point| (point.x as f32, point.y as f32);
    for element in path.elements() {
        match *element {
            PathEl::MoveTo(p) => out.move_to(xy(p).0, xy(p).1),
            PathEl::LineTo(p) => out.line_to(xy(p).0, xy(p).1),
            PathEl::QuadTo(a, p) => out.quad_to(xy(a).0, xy(a).1, xy(p).0, xy(p).1),
            PathEl::CurveTo(a, b, p) => {
                out.cubic_to(xy(a).0, xy(a).1, xy(b).0, xy(b).1, xy(p).0, xy(p).1);
            }
            PathEl::ClosePath => out.close(),
        }
    }
    out.finish()
}

fn paint(color: Rgb, opacity: f32) -> Paint<'static> {
    let [r, g, b] = color;
    let mut paint = Paint::default();
    paint.set_color_rgba8(r, g, b, (opacity.clamp(0.0, 1.0) * 255.0).round() as u8);
    paint
}

struct Canvas {
    pixels: Pixmap,
    scale: f32,
    glyphs: HashMap<(FaceId, u16), Option<Path>>,
}

impl Canvas {
    fn rect(&mut self, x: f32, y: f32, width: f32, height: f32, paint: &Paint) {
        let s = self.scale;
        if let Some(rect) = Rect::from_xywh(x * s, y * s, width * s, height * s) {
            self.pixels
                .fill_rect(rect, paint, Transform::identity(), None);
        }
    }

    fn mark(&mut self, mark: &Mark) {
        let s = self.scale;
        match mark {
            Mark::Text {
                face,
                size,
                x,
                y,
                color,
                glyphs,
                ..
            } => {
                let font = face.face();
                let em = size * s / font.units_per_em() as f32;
                let ink = paint(*color, 1.0);
                for glyph in glyphs {
                    let path = self.glyphs.entry((*face, glyph.id)).or_insert_with(|| {
                        let mut outline = Outline::default();
                        font.outline_glyph(GlyphId(glyph.id), &mut outline)?;
                        outline.0.finish()
                    });
                    let Some(path) = path else {
                        continue;
                    };
                    let (x, y) = ((x + glyph.x) * s, (y + glyph.y) * s);
                    let place = Transform::from_row(em, 0.0, 0.0, -em, x, y);
                    self.pixels
                        .fill_path(path, &ink, FillRule::Winding, place, None);
                }
            }
            Mark::Rect {
                x,
                y,
                width,
                height,
                color,
                opacity,
            } => self.rect(*x, *y, *width, *height, &paint(*color, *opacity)),
            Mark::Dashes {
                x,
                y,
                width,
                dash,
                color,
                opacity,
            } => {
                let ink = paint(*color, *opacity);
                if dash * s < SMALLEST_DASH {
                    // The dots keep one pixel on and one off, as a browser
                    // draws them. Smaller ones would run into a gray line.
                    let (start, end) = ((x * s).round(), ((x + width) * s).round());
                    let mut at = start;
                    while at < end {
                        self.rect(at / s, *y, 1.0 / s, 1.0, &ink);
                        at += 2.0;
                    }
                    return;
                }
                let mut offset = 0.0;
                while offset < *width {
                    self.rect(x + offset, *y, dash.min(width - offset), 1.0, &ink);
                    offset += dash * 2.0;
                }
            }
            Mark::Icon {
                name,
                x,
                y,
                size,
                color,
            } => {
                let path = path_data(name)
                    .and_then(|data| BezPath::from_svg(data).ok())
                    .and_then(|path| from_kurbo(&path));
                if let Some(path) = path {
                    let scale = size * s / VIEW_BOX;
                    let place = Transform::from_row(scale, 0.0, 0.0, scale, x * s, y * s);
                    let ink = paint(*color, 1.0);
                    self.pixels
                        .fill_path(&path, &ink, FillRule::Winding, place, None);
                }
            }
            Mark::Photo {
                x,
                y,
                size,
                radius,
                data_url,
            } => {
                self.photo((*x, *y), *size, *radius, data_url);
            }
        }
    }

    fn photo(&mut self, at: (f32, f32), size: f32, radius: f32, data_url: &str) -> Option<()> {
        let s = self.scale;
        let photo = photo::square(data_url)?;
        let side = photo.width();
        let mut source = Pixmap::new(side, side)?;
        for (pixel, from) in source.pixels_mut().iter_mut().zip(photo.pixels()) {
            let [r, g, b, a] = from.0;
            *pixel = tiny_skia::ColorU8::from_rgba(r, g, b, a).premultiply();
        }
        let square = kurbo::RoundedRect::new(
            0.0,
            0.0,
            f64::from(size),
            f64::from(size),
            f64::from(radius),
        );
        let clip = from_kurbo(&kurbo::Shape::to_path(&square, 0.05))?;
        let fit = size / side as f32;
        let ink = Paint {
            shader: Pattern::new(
                source.as_ref(),
                SpreadMode::Pad,
                FilterQuality::Bicubic,
                1.0,
                Transform::from_scale(fit, fit),
            ),
            ..Paint::default()
        };
        let place = Transform::from_row(s, 0.0, 0.0, s, at.0 * s, at.1 * s);
        self.pixels
            .fill_path(&clip, &ink, FillRule::Winding, place, None);
        Some(())
    }
}

/// How many pixels high a page is when it is `width` pixels wide.
pub fn height_of(width: u32) -> u32 {
    (width as f32 * PAGE_HEIGHT / PAGE_WIDTH).round() as u32
}

/// The page on white paper, `width` pixels wide. Nothing for a page without
/// any size.
pub fn draw(scene: &Scene, width: u32) -> Option<image::RgbaImage> {
    let mut pixels = Pixmap::new(width, height_of(width))?;
    pixels.fill(Color::WHITE);
    let mut canvas = Canvas {
        pixels,
        scale: width as f32 / PAGE_WIDTH,
        glyphs: HashMap::new(),
    };
    for mark in &scene.marks {
        canvas.mark(mark);
    }
    // The paper has no clear part, so its colors need no change.
    image::RgbaImage::from_raw(width, height_of(width), canvas.pixels.take())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::thumbnail;
    use crate::model::sample;
    use crate::templates::Template;

    #[test]
    fn a_small_sheet_has_the_ink_of_its_page_on_solid_paper() {
        let resume = sample("en", "Sample");
        for template in Template::ALL {
            let scene = thumbnail(&resume, template);
            let image = draw(&scene, 260).expect("the page has a size");
            assert_eq!(image.dimensions(), (260, height_of(260)));
            assert!(image.pixels().all(|pixel| pixel.0[3] == 255));
            let dark = image.pixels().filter(|pixel| pixel.0[0] < 230).count();
            assert!(dark > 3000, "{} is almost empty", template.name());
        }
    }

    #[test]
    fn a_dotted_rule_keeps_its_dots_on_a_small_sheet() {
        let mark = Mark::Dashes {
            x: 100.0,
            y: 100.0,
            width: 500.0,
            dash: 1.0,
            color: [0, 0, 0],
            opacity: 1.0,
        };
        let scene = Scene {
            marks: vec![mark],
            ..Scene::default()
        };
        let image = draw(&scene, 270).expect("the page has a size");
        let row = (100.0 * 270.0 / PAGE_WIDTH) as u32;
        let inks: Vec<u8> = (40..60).map(|x| image.get_pixel(x, row).0[0]).collect();
        assert!(inks.windows(2).all(|two| (two[0] < 250) != (two[1] < 250)));
    }

    #[test]
    fn a_page_without_a_width_gives_no_image() {
        assert!(draw(&Scene::default(), 0).is_none());
    }
}
