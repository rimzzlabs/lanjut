//! Draws a laid out page. It paints the same marks as the PDF, so the preview
//! and the file cannot differ.

use std::cell::RefCell;
use std::collections::HashMap;
use std::ops::Range;
use std::sync::{Arc, Weak};
use std::time::Instant;

use gpui::{
    App, Bounds, Corners, Div, GlyphId, Hsla, IntoElement, ParentElement as _, Pixels, Point,
    RenderImage, Rgba, Styled as _, TransformationMatrix, Window, canvas, div, fill, point, px,
    size,
};
use lanjut_core::export_text::to_text;
use lanjut_core::icons;
use lanjut_core::layout::{PAGE_HEIGHT, PAGE_WIDTH};
use lanjut_core::model::{Header, Resume};
use lanjut_core::scene::{Mark, Rgb, Scene};

use crate::{faces, motion, moving, theme};

thread_local! {
    static PHOTOS: RefCell<HashMap<String, Option<Arc<RenderImage>>>> = RefCell::default();
    static WIDTHS: RefCell<Vec<Width>> = RefCell::default();
}

/// How wide a page was at its last drawing, and when that changed.
struct Width {
    scene: Weak<Scene>,
    wide: Pixels,
    changed: Option<Instant>,
}

/// Whether the page has just become wider or narrower. A window that draws it
/// draws it again then, so that it does not stay rough.
fn is_sized(scene: &Arc<Scene>, wide: Pixels, window: &Window, cx: &App) -> bool {
    let now = cx.background_executor().now();
    let is_sized = WIDTHS.with_borrow_mut(|widths| {
        widths.retain(|width| width.scene.strong_count() > 0);
        let known = widths
            .iter_mut()
            .find(|width| width.scene.as_ptr() == Arc::as_ptr(scene));
        let Some(width) = known else {
            widths.push(Width {
                scene: Arc::downgrade(scene),
                wide,
                changed: None,
            });
            return false;
        };
        if (width.wide - wide).abs() > px(0.01) {
            width.wide = wide;
            width.changed = Some(now);
        }
        width
            .changed
            .is_some_and(|changed| now.duration_since(changed) < motion::POP)
    });
    if is_sized {
        moving::count_frame();
        moving::next_frame(window);
    }
    is_sized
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

fn ink(color: Rgb, opacity: f32, light: f32) -> Hsla {
    let [r, g, b] = color.map(|part| f32::from(part) / 255.0 * light);
    Rgba {
        r,
        g,
        b,
        a: opacity,
    }
    .into()
}

/// Whether a résumé has a section to show. Without one, every template looks
/// the same.
pub fn has_content(resume: &Resume) -> bool {
    let mut body = resume.clone();
    body.header = Header::default();
    !to_text(&body).trim().is_empty()
}

struct Paper {
    origin: Point<Pixels>,
    scale: f32,
    /// White paper glares on a dark page, so the dark theme dims it a little.
    light: f32,
    /// While the page changes its size, its letters do so in steps. Each new
    /// size of a letter must be drawn from its outline, which is slow.
    rough: bool,
}

impl Paper {
    fn letter(&self, size: f32, window: &Window) -> Pixels {
        let size = size * self.scale;
        if !self.rough {
            return px(size);
        }
        let steps = 2.0 * window.scale_factor();
        px((size * steps).round().max(1.0) / steps)
    }

    fn at(&self, x: f32, y: f32) -> Point<Pixels> {
        self.origin + point(px(x * self.scale), px(y * self.scale))
    }

    fn area(&self, x: f32, y: f32, width: f32, height: f32) -> Bounds<Pixels> {
        Bounds::new(
            self.at(x, y),
            size(px(width * self.scale), px(height * self.scale)),
        )
    }

    /// Gives a rule whole pixels of the screen, or the rules of one page would
    /// get one or two by the place that each has. One thinner than a pixel
    /// takes a whole one with as much less ink, which this gives as a share.
    fn thin(&self, area: &mut Bounds<Pixels>, window: &Window) -> f32 {
        let least = px(1.0 / window.scale_factor());
        let pixels = area.size.height / least;
        if pixels < 4.0 {
            area.origin.y = window.pixel_snap(area.origin.y);
            area.size.height = least * pixels.round().max(1.0);
        }
        pixels.min(1.0)
    }

    /// Text that is out of `view` costs as much as text in it, so it stays out.
    fn is_seen(&self, mark: &Mark, view: Bounds<Pixels>) -> bool {
        let Mark::Text { y, size, .. } = mark else {
            return true;
        };
        let line = self.at(0.0, *y).y;
        let room = px(size * self.scale * 2.0);
        line + room > view.top() && line - room < view.bottom()
    }

    /// One layer for all marks spares the window the search for the place of
    /// each letter among the others. A layer draws its rules under its text. A
    /// photo has a shade over it, so it stays out.
    fn paint_all(&self, scene: &Scene, window: &mut Window, cx: &mut App) {
        self.paint_some(&scene.marks, window, cx);
    }

    fn paint_some(&self, marks: &[Mark], window: &mut Window, cx: &mut App) {
        let view = window.content_mask().bounds;
        let photo = |mark: &&Mark| matches!(mark, Mark::Photo { .. });
        window.paint_layer(|window| {
            let marks = marks.iter().filter(|mark| !photo(mark));
            for mark in marks.filter(|mark| self.is_seen(mark, view)) {
                self.paint(mark, window, cx);
            }
        });
        for mark in marks.iter().filter(photo) {
            self.paint(mark, window, cx);
        }
    }

    fn paint_text(&self, mark: &Mark, opacity: f32, window: &mut Window, cx: &App) {
        let Mark::Text {
            face,
            size,
            x,
            y,
            color,
            glyphs,
            ..
        } = mark
        else {
            return;
        };
        let Some(font) = faces::id(*face, cx) else {
            return;
        };
        let letter = self.letter(*size, window);
        for glyph in glyphs {
            window
                .paint_glyph(
                    self.at(x + glyph.x, y + glyph.y),
                    font,
                    GlyphId(u32::from(glyph.id)),
                    letter,
                    ink(*color, opacity, self.light),
                )
                .ok();
        }
    }

    fn paint(&self, mark: &Mark, window: &mut Window, cx: &mut App) {
        match mark {
            Mark::Text { .. } => self.paint_text(mark, 1.0, window, cx),
            Mark::Rect {
                x,
                y,
                width,
                height,
                color,
                opacity,
            } => {
                let mut area = self.area(*x, *y, *width, *height);
                let share = self.thin(&mut area, window);
                window.paint_quad(fill(area, ink(*color, *opacity * share, self.light)));
            }
            Mark::Dashes {
                x,
                y,
                width,
                dash,
                color,
                opacity,
            } => {
                if dash * self.scale * window.scale_factor() < 0.7 {
                    // Too small to tell the dashes apart: a line of half ink.
                    let mut area = self.area(*x, *y, *width, 1.0);
                    let share = self.thin(&mut area, window) / 2.0;
                    window.paint_quad(fill(area, ink(*color, *opacity * share, self.light)));
                    return;
                }
                // Dashes and gaps of whole pixels, so that all are alike.
                let mut line = self.area(*x, *y, *width, 1.0);
                self.thin(&mut line, window);
                let pixel = 1.0 / window.scale_factor();
                let long = px((dash * self.scale / pixel).round().max(1.0) * pixel);
                let color = ink(*color, *opacity, self.light);
                let mut left = window.pixel_snap(line.left());
                while left < line.right() {
                    let end = (left + long).min(line.right());
                    let dash =
                        Bounds::from_corners(point(left, line.top()), point(end, line.bottom()));
                    window.paint_quad(fill(dash, color));
                    left += long * 2.0;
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
                        ink(*color, 1.0, self.light),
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
                window.paint_quad(
                    fill(bounds, gpui::black().opacity(1.0 - self.light))
                        .corner_radii(px(radius * self.scale)),
                );
            }
        }
    }
}

fn light(cx: &App) -> f32 {
    if theme::extra(cx).dark { 0.9 } else { 1.0 }
}

/// The color of the paper.
pub fn paper(cx: &App) -> Hsla {
    ink([255; 3], 1.0, light(cx))
}

/// The marks of a scene with no paper under them, for what shows over a page.
pub fn over(scene: Arc<Scene>, cx: &App) -> impl IntoElement + use<> {
    let light = light(cx);
    canvas(
        |_, _, _| (),
        move |bounds, (), window, cx| {
            if !window.content_mask().bounds.intersects(&bounds) {
                return;
            }
            let paper = Paper {
                origin: bounds.origin,
                scale: f32::from(bounds.size.width) / PAGE_WIDTH,
                light,
                rough: is_sized(&scene, bounds.size.width, window, cx),
            };
            paper.paint_all(&scene, window, cx);
        },
    )
    .size_full()
}

/// Some marks of a page, each group of them lower than its place by this much,
/// in the units of the page. They move by whole pixels, so letters and rules
/// stay as sharp as at rest.
pub fn moved(scene: Arc<Scene>, groups: Vec<(Range<usize>, f32)>, cx: &App) -> Div {
    let light = light(cx);
    let drawing = canvas(
        |_, _, _| (),
        move |bounds, (), window, cx| {
            let scale = f32::from(bounds.size.width) / PAGE_WIDTH;
            for (marks, down) in &groups {
                let down = window.pixel_snap(px(down * scale));
                let paper = Paper {
                    origin: bounds.origin + point(px(0.0), down),
                    scale,
                    light,
                    rough: false,
                };
                paper.paint_some(&scene.marks[marks.clone()], window, cx);
            }
        },
    );
    div().absolute().inset_0().child(drawing.size_full())
}

/// The paper of a page with something else on it than its scene.
pub fn blank(cx: &App) -> Div {
    div()
        .relative()
        .w_full()
        .aspect_ratio(PAGE_WIDTH / PAGE_HEIGHT)
        .bg(paper(cx))
        .overflow_hidden()
}

/// An A4 page as wide as its container.
pub fn page(scene: Arc<Scene>, cx: &App) -> Div {
    div()
        .w_full()
        .aspect_ratio(PAGE_WIDTH / PAGE_HEIGHT)
        .bg(paper(cx))
        .overflow_hidden()
        .child(over(scene, cx))
}

/// Draws the letters of a page with no ink, from one mark on, until the time is
/// over. Gives the mark that comes next, or nothing after the last one.
pub fn ready(
    scene: &Scene,
    bounds: Bounds<Pixels>,
    from: usize,
    until: Instant,
    window: &mut Window,
    cx: &App,
) -> Option<usize> {
    let paper = Paper {
        origin: bounds.origin,
        scale: f32::from(bounds.size.width) / PAGE_WIDTH,
        light: light(cx),
        rough: false,
    };
    let view = window.content_mask().bounds;
    for (index, mark) in scene.marks.iter().enumerate().skip(from) {
        if Instant::now() > until {
            return Some(index);
        }
        if paper.is_seen(mark, view) {
            paper.paint_text(mark, 0.0, window, cx);
        }
    }
    None
}
