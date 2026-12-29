//! Draws a laid out page. It paints the same marks as the PDF, so the preview
//! and the file cannot differ.

use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::Arc;

use gpui::{
    App, Bounds, Corners, GlyphId, Hsla, IntoElement, ParentElement as _, Pixels, Point,
    RenderImage, Rgba, Styled as _, TransformationMatrix, Window, canvas, div, fill, point, px,
    size,
};
use lanjut_core::icons;
use lanjut_core::layout::{PAGE_HEIGHT, PAGE_WIDTH};
use lanjut_core::scene::{Mark, Rgb, Scene};

use crate::faces;

thread_local! {
    static PHOTOS: RefCell<HashMap<String, Option<Arc<RenderImage>>>> = RefCell::default();
}

/// The decoded photo. Only the last few stay in memory.
fn photo(data_url: &str) -> Option<Arc<RenderImage>> {
    PHOTOS.with_borrow_mut(|photos| {
        if let Some(photo) = photos.get(data_url) {
            return photo.clone();
        }
        if photos.len() > 32 {
            photos.clear();
        }
        let photo = lanjut_core::photo::square(data_url).map(|mut image| {
            // GPUI takes the channels as BGRA.
            for pixel in image.pixels_mut() {
                pixel.0.swap(0, 2);
            }
            Arc::new(RenderImage::new(vec![image::Frame::new(image)]))
        });
        photos.insert(data_url.into(), photo.clone());
        photo
    })
}

fn ink(color: Rgb, opacity: f32) -> Hsla {
    let [r, g, b] = color.map(|part| f32::from(part) / 255.0);
    Rgba {
        r,
        g,
        b,
        a: opacity,
    }
    .into()
}

struct Paper {
    origin: Point<Pixels>,
    scale: f32,
}

impl Paper {
    fn at(&self, x: f32, y: f32) -> Point<Pixels> {
        self.origin + point(px(x * self.scale), px(y * self.scale))
    }

    fn area(&self, x: f32, y: f32, width: f32, height: f32) -> Bounds<Pixels> {
        Bounds::new(
            self.at(x, y),
            size(px(width * self.scale), px(height * self.scale)),
        )
    }

    fn paint(&self, mark: &Mark, window: &mut Window, cx: &mut App) {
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
                let Some(font) = faces::id(*face, cx) else {
                    return;
                };
                for glyph in glyphs {
                    window
                        .paint_glyph(
                            self.at(x + glyph.x, y + glyph.y),
                            font,
                            GlyphId(u32::from(glyph.id)),
                            px(size * self.scale),
                            ink(*color, 1.0),
                        )
                        .ok();
                }
            }
            Mark::Rect {
                x,
                y,
                width,
                height,
                color,
                opacity,
            } => {
                // A rule thinner than a screen pixel would round away.
                let mut area = self.area(*x, *y, *width, *height);
                area.size.height = area.size.height.max(px(1.0 / window.scale_factor()));
                window.paint_quad(fill(area, ink(*color, *opacity)));
            }
            Mark::Dots {
                x,
                y,
                width,
                color,
                opacity,
            } => {
                let mut offset = 0.0;
                while offset < *width {
                    window.paint_quad(fill(
                        self.area(x + offset, *y, 1.0, 1.0),
                        ink(*color, *opacity),
                    ));
                    offset += 2.0;
                }
            }
            Mark::Icon {
                name,
                x,
                y,
                size,
                color,
            } => {
                window
                    .paint_svg(
                        self.area(*x, *y, *size, *size),
                        format!("resume-icon/{name}").into(),
                        icons::svg(name).map(str::as_bytes),
                        TransformationMatrix::unit(),
                        ink(*color, 1.0),
                        cx,
                    )
                    .ok();
            }
            Mark::Photo {
                x,
                y,
                size,
                radius,
                data_url,
            } => {
                let Some(image) = photo(data_url) else {
                    return;
                };
                let bounds = self.area(*x, *y, *size, *size);
                window
                    .paint_image(
                        bounds,
                        bounds,
                        Corners::all(px(radius * self.scale)),
                        image,
                        0,
                        false,
                    )
                    .ok();
            }
        }
    }
}

/// A white A4 page as wide as its container.
pub fn page(scene: Arc<Scene>) -> impl IntoElement {
    let drawing = canvas(
        |_, _, _| (),
        move |bounds, (), window, cx| {
            if !window.content_mask().bounds.intersects(&bounds) {
                return;
            }
            let paper = Paper {
                origin: bounds.origin,
                scale: f32::from(bounds.size.width) / PAGE_WIDTH,
            };
            for mark in &scene.marks {
                paper.paint(mark, window, cx);
            }
        },
    );
    div()
        .w_full()
        .aspect_ratio(PAGE_WIDTH / PAGE_HEIGHT)
        .bg(gpui::white())
        .overflow_hidden()
        .child(drawing.size_full())
}
