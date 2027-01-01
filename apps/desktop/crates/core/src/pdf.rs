//! The PDF export. It draws the scenes of the preview, in reading order, with
//! real text in embedded fonts.

use std::collections::HashMap;

use krilla::Document;
use krilla::action::LinkAction;
use krilla::annotation::{Annotation, LinkAnnotation, Target};
use krilla::color::rgb;
use krilla::geom::{Path, PathBuilder, Point, Rect, Size, Transform};
use krilla::image::Image;
use krilla::metadata::Metadata;
use krilla::num::NormalizedF32;
use krilla::page::PageSettings;
use krilla::paint::{Fill, FillRule, Stroke, StrokeDash};
use krilla::surface::Surface;
use krilla::text::{Font, GlyphId, KrillaGlyph};
use kurbo::{BezPath, PathEl};

use crate::fonts::FaceId;
use crate::icons::{VIEW_BOX, path_data};
use crate::layout::{PAGE_HEIGHT, PAGE_WIDTH, letter_pages, pages};
use crate::letter_words::ResolvedLetter;
use crate::model::Resume;
use crate::photo::{PhotoKind, decode};
use crate::scene::{Glyph, Link, Mark, Rgb, Scene};
use crate::templates::Template;

/// A4 in points. The scene is in CSS pixels.
const A4: (f32, f32) = (595.276, 841.89);

fn scale() -> (f32, f32) {
    (A4.0 / PAGE_WIDTH, A4.1 / PAGE_HEIGHT)
}

fn fill(color: Rgb, opacity: f32) -> Fill {
    Fill {
        paint: rgb::Color::new(color[0], color[1], color[2]).into(),
        opacity: NormalizedF32::new(opacity).unwrap_or(NormalizedF32::ONE),
        rule: FillRule::NonZero,
    }
}

/// The glyphs for krilla, which adds up the advances by itself and measures in
/// parts of the font size.
fn glyphs(glyphs: &[Glyph], size: f32) -> Vec<KrillaGlyph> {
    let mut pen = 0.0;
    glyphs
        .iter()
        .map(|glyph| {
            let out = KrillaGlyph::new(
                GlyphId::new(u32::from(glyph.id)),
                glyph.advance / size,
                (glyph.x - pen) / size,
                -glyph.y / size,
                0.0,
                glyph.text.clone(),
                None,
            );
            pen += glyph.advance;
            out
        })
        .collect()
}

fn rounded_square(x: f32, y: f32, size: f32, radius: f32) -> Option<Path> {
    let shape = kurbo::RoundedRect::new(
        f64::from(x),
        f64::from(y),
        f64::from(x + size),
        f64::from(y + size),
        f64::from(radius),
    );
    outline(&kurbo::Shape::to_path(&shape, 0.01))
}

fn outline(path: &BezPath) -> Option<Path> {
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

fn draw_icon(surface: &mut Surface, name: &str, at: (f32, f32), size: f32) {
    let path = path_data(name)
        .and_then(|data| BezPath::from_svg(data).ok())
        .and_then(|path| outline(&path));
    let Some(path) = path else {
        return;
    };
    let scale = size / VIEW_BOX;
    surface.push_transform(&Transform::from_row(scale, 0.0, 0.0, scale, at.0, at.1));
    surface.draw_path(&path);
    surface.pop();
}

/// Draws the photo so that it covers its square, as `object-fit: cover` does.
fn draw_photo(surface: &mut Surface, data_url: &str, at: (f32, f32), size: f32, radius: f32) {
    let image = decode(data_url).and_then(|(kind, bytes)| {
        let image = match kind {
            PhotoKind::Jpeg => Image::from_jpeg(bytes.into(), true),
            PhotoKind::Png => Image::from_png(bytes.into(), true),
        };
        image.ok()
    });
    let (Some(image), Some(clip)) = (image, rounded_square(at.0, at.1, size, radius)) else {
        return;
    };
    let (width, height) = (image.size().0 as f32, image.size().1 as f32);
    let scale = size / width.min(height).max(1.0);
    let Some(shown) = Size::from_wh(width * scale, height * scale) else {
        return;
    };
    let x = at.0 - (shown.width() - size) / 2.0;
    let y = at.1 - (shown.height() - size) / 2.0;
    surface.push_clip_path(&clip, &FillRule::NonZero);
    surface.push_transform(&Transform::from_translate(x, y));
    surface.draw_image(image, shown);
    surface.pop();
    surface.pop();
}

fn draw_mark(surface: &mut Surface, mark: &Mark, fonts: &mut HashMap<FaceId, Font>) {
    match mark {
        Mark::Text {
            face,
            size,
            x,
            y,
            color,
            text,
            glyphs: run,
        } => {
            let font = fonts.entry(*face).or_insert_with(|| {
                // The fonts are part of the build, and a test embeds each one.
                Font::new(face.file().data.into(), 0).expect("a bundled font is valid")
            });
            surface.set_fill(Some(fill(*color, 1.0)));
            let start = Point::from_xy(*x, *y);
            surface.draw_glyphs(start, &glyphs(run, *size), font.clone(), text, *size, false);
        }
        Mark::Rect {
            x,
            y,
            width,
            height,
            color,
            opacity,
        } => {
            let mut path = PathBuilder::new();
            if let Some(rect) = Rect::from_xywh(*x, *y, *width, *height) {
                path.push_rect(rect);
            }
            if let Some(path) = path.finish() {
                surface.set_fill(Some(fill(*color, *opacity)));
                surface.draw_path(&path);
            }
        }
        Mark::Dashes {
            x,
            y,
            width,
            dash,
            color,
            opacity,
        } => {
            let mut path = PathBuilder::new();
            path.move_to(*x, y + 0.5);
            path.line_to(x + width, y + 0.5);
            let fill = fill(*color, *opacity);
            surface.set_fill(None);
            surface.set_stroke(Some(Stroke {
                paint: fill.paint,
                opacity: fill.opacity,
                dash: Some(StrokeDash {
                    array: vec![*dash, *dash],
                    offset: 0.0,
                }),
                ..Stroke::default()
            }));
            if let Some(path) = path.finish() {
                surface.draw_path(&path);
            }
            surface.set_stroke(None);
        }
        Mark::Icon {
            name,
            x,
            y,
            size,
            color,
        } => {
            surface.set_fill(Some(fill(*color, 1.0)));
            draw_icon(surface, name, (*x, *y), *size);
        }
        Mark::Photo {
            x,
            y,
            size,
            radius,
            data_url,
        } => draw_photo(surface, data_url, (*x, *y), *size, *radius),
    }
}

fn annotation(link: &Link) -> Option<Annotation> {
    let (sx, sy) = scale();
    let rect = Rect::from_xywh(link.x * sx, link.y * sy, link.width * sx, link.height * sy)?;
    let target = Target::Action(LinkAction::new(link.href.clone()).into());
    Some(LinkAnnotation::new(rect, target).into())
}

fn draw_page(document: &mut Document, scene: &Scene, fonts: &mut HashMap<FaceId, Font>) {
    let settings = PageSettings::from_wh(A4.0, A4.1).unwrap_or_default();
    let mut page = document.start_page_with(settings);
    let mut surface = page.surface();
    let (sx, sy) = scale();
    surface.push_transform(&Transform::from_scale(sx, sy));
    for mark in &scene.marks {
        draw_mark(&mut surface, mark, fonts);
    }
    surface.pop();
    surface.finish();
    for link in &scene.links {
        if let Some(annotation) = annotation(link) {
            page.add_annotation(annotation);
        }
    }
    page.finish();
}

/// The résumé as a PDF file.
pub fn to_pdf(resume: &Resume) -> Result<Vec<u8>, String> {
    write(resume, pages)
}

/// A cover letter as a PDF file, on the look of its résumé.
pub fn letter_to_pdf(letter: &ResolvedLetter, resume: &Resume) -> Result<Vec<u8>, String> {
    write(resume, |resume, template| {
        letter_pages(letter, resume, template)
    })
}

fn write(
    resume: &Resume,
    pages: impl FnOnce(&Resume, Template) -> Vec<Scene>,
) -> Result<Vec<u8>, String> {
    let template = Template::of(resume);
    let mut document = Document::new();
    let mut fonts = HashMap::new();
    for scene in pages(resume, template) {
        draw_page(&mut document, &scene, &mut fonts);
    }
    // The template's name lets the web app's PDF import know the layout. The
    // file says nothing about the person beyond its pages.
    document.set_metadata(
        Metadata::new()
            .creator(format!("Lanjut ({})", template.id()))
            .language(resume.language.clone()),
    );
    document.finish().map_err(|error| format!("{error:?}"))
}
