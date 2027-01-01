//! A page as a small sheet. The window draws it once into an image, away from
//! its own thread, because a page has some thousand glyphs and a library shows
//! many of them. The full-size pages stay real text (`page.rs`).

use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Weak};
use std::time::{Duration, Instant};

use gpui::{
    App, AsyncApp, Bounds, Corners, Div, EntityId, Global, ParentElement as _, Pixels, RenderImage,
    Styled as _, Window, canvas, div, fill, point, px, size,
};
use lanjut_core::layout::{PAGE_HEIGHT, PAGE_WIDTH};
use lanjut_core::raster;
use lanjut_core::scene::Scene;

use crate::{motion, theme};

/// How long a new width must hold before a sheet that shows is drawn again.
const REST: Duration = Duration::from_millis(80);
/// So many sheets are drawn at the same time.
const WORKERS: usize = 3;
/// The images that may stay when no sheet shows them.
const ROOM: usize = 96 * 1024 * 1024;
/// A sheet that was not drawn for so long is off the screen.
const AWAY: Duration = Duration::from_secs(5);

/// A sheet with fewer pixels across is drawn larger and then made smaller.
const SMALL: u32 = 120;
const FINER: u32 = 4;

/// A page and how many pixels wide its image is.
type Key = (usize, u32);

struct Sheet {
    /// Says whether the address in the key is still this page.
    scene: Weak<Scene>,
    image: Option<Arc<RenderImage>>,
    /// When it came in, for the fade over the empty paper.
    since: Option<Instant>,
    seen: Instant,
    asked: bool,
    view: EntityId,
}

#[derive(Default)]
struct Sheets {
    all: HashMap<Key, Sheet>,
    queue: VecDeque<Key>,
    busy: usize,
}

impl Global for Sheets {}

/// Whether every sheet that was asked for is drawn.
pub fn is_idle(cx: &App) -> bool {
    cx.try_global::<Sheets>().is_none_or(|sheets| {
        sheets
            .all
            .values()
            .all(|sheet| sheet.image.is_some() || sheet.scene.strong_count() == 0)
    })
}

/// A browser prints letters of about one pixel darker than the room that they
/// take, or a page in the list of the library would be a pale gray. This is by
/// how much, measured there at 44 pixels.
fn more_ink(width: u32) -> f32 {
    const AT: f32 = 44.0;
    const MOST: f32 = 1.8;
    let past = (width as f32 - AT) / (SMALL as f32 - AT);
    MOST - (MOST - 1.0) * past.clamp(0.0, 1.0)
}

fn image_of(scene: &Scene, width: u32) -> Option<Arc<RenderImage>> {
    let mut image = if width < SMALL {
        let large = raster::draw(scene, width * FINER)?;
        let mut small = image::imageops::thumbnail(&large, width, raster::height_of(width));
        let more = more_ink(width);
        for part in small.pixels_mut().flat_map(|pixel| &mut pixel.0[..3]) {
            *part = 255 - (f32::from(255 - *part) * more).round().min(255.0) as u8;
        }
        small
    } else {
        raster::draw(scene, width)?
    };
    // GPUI takes the channels as BGRA.
    for pixel in image.pixels_mut() {
        pixel.0.swap(0, 2);
    }
    Some(Arc::new(RenderImage::new(vec![image::Frame::new(image)])))
}

impl Sheets {
    /// The image to show now: the right one, or the page at another width.
    fn image(&self, key: Key) -> Option<(Arc<RenderImage>, bool)> {
        let ready = |sheet: &Sheet| sheet.image.clone();
        if let Some(image) = self.all.get(&key).and_then(ready) {
            return Some((image, true));
        }
        let others = self.all.iter().filter(|((page, _), _)| *page == key.0);
        others
            .filter_map(|((_, width), sheet)| Some((width.abs_diff(key.1), ready(sheet)?)))
            .min_by_key(|(off, _)| *off)
            .map(|(_, image)| (image, false))
    }

    /// Takes out the pages that are gone, and the oldest images over the room.
    fn trim(&mut self, now: Instant) -> Vec<Arc<RenderImage>> {
        let mut gone: Vec<Key> = self
            .all
            .iter()
            .filter(|(_, sheet)| sheet.scene.strong_count() == 0)
            .map(|(key, _)| *key)
            .collect();
        let bytes = |key: &Key| (key.1 * raster::height_of(key.1) * 4) as usize;
        let mut kept: Vec<_> = self
            .all
            .iter()
            .filter(|(_, sheet)| sheet.scene.strong_count() > 0 && sheet.image.is_some())
            .map(|(key, sheet)| (sheet.seen, *key))
            .collect();
        kept.sort_unstable();
        let mut total: usize = kept.iter().map(|(_, key)| bytes(key)).sum();
        for (seen, key) in kept {
            if total <= ROOM || now - seen < AWAY {
                break;
            }
            total -= bytes(&key);
            gone.push(key);
        }
        let out = gone.iter().filter_map(|key| self.all.remove(key));
        out.filter_map(|sheet| sheet.image).collect()
    }
}

/// Draws the next sheets of the queue.
fn work(cx: &mut App) {
    loop {
        let sheets = cx.default_global::<Sheets>();
        if sheets.busy >= WORKERS {
            return;
        }
        // The last one asked for is the one on screen after a fast scroll.
        let Some(key) = sheets.queue.pop_back() else {
            return;
        };
        let Some(scene) = sheets.all.get(&key).and_then(|sheet| sheet.scene.upgrade()) else {
            continue;
        };
        sheets.busy += 1;
        let drawn = cx
            .background_executor()
            .spawn(async move { image_of(&scene, key.1) });
        cx.spawn(async move |cx: &mut AsyncApp| {
            let image = drawn.await;
            cx.update(|cx| done(key, image, cx));
        })
        .detach();
    }
}

fn done(key: Key, image: Option<Arc<RenderImage>>, cx: &mut App) {
    let now = cx.background_executor().now();
    let sheets = cx.default_global::<Sheets>();
    sheets.busy -= 1;
    let had_other = sheets.image(key).is_some();
    let mut view = None;
    if let Some(sheet) = sheets.all.get_mut(&key) {
        sheet.image = image;
        sheet.since = (!had_other).then_some(now);
        view = Some(sheet.view);
    }
    let old = sheets.trim(now);
    for image in old {
        cx.drop_image(image, None);
    }
    if let Some(view) = view {
        cx.notify(view);
    }
    work(cx);
}

fn enqueue(key: Key, cx: &mut App) {
    cx.default_global::<Sheets>().queue.push_back(key);
    work(cx);
}

/// Asks for the image of a page that shows and has none in this width.
fn ask(key: Key, scene: &Arc<Scene>, window: &Window, cx: &mut App) {
    let now = cx.background_executor().now();
    let view = window.current_view();
    let sheets = cx.default_global::<Sheets>();
    let sheet = sheets.all.entry(key).or_insert_with(|| Sheet {
        scene: Weak::new(),
        image: None,
        since: None,
        seen: now,
        asked: false,
        view,
    });
    if !std::ptr::eq(sheet.scene.as_ptr(), Arc::as_ptr(scene)) || sheet.scene.strong_count() == 0 {
        // Another page had this place in memory before.
        sheet.scene = Arc::downgrade(scene);
        sheet.image = None;
        sheet.asked = false;
    }
    sheet.seen = now;
    sheet.view = view;
    if std::mem::replace(&mut sheet.asked, true) {
        return;
    }
    if sheets.image(key).is_none() {
        // In the next step, so that this frame does not wait for the start.
        cx.defer(move |cx| enqueue(key, cx));
        return;
    }
    cx.spawn(async move |cx: &mut AsyncApp| {
        cx.background_executor().timer(REST).await;
        cx.update(|cx| {
            let sheets = cx.default_global::<Sheets>();
            let last = sheets.all.iter().filter(|((page, _), _)| *page == key.0);
            let last = last.map(|(_, sheet)| sheet.seen).max();
            let Some(sheet) = sheets.all.get(&key) else {
                return;
            };
            // The width went on changing, so this one shows no longer.
            if last.is_some_and(|last| last - sheet.seen > REST / 4) {
                sheets.all.remove(&key);
                return;
            }
            enqueue(key, cx);
        });
    })
    .detach();
}

/// Draws a page in one more width, before something needs it.
pub fn prepare(scene: &Arc<Scene>, width: u32, view: EntityId, cx: &mut App) {
    let key = (Arc::as_ptr(scene) as usize, width);
    let now = cx.background_executor().now();
    let sheets = cx.default_global::<Sheets>();
    let known = sheets.all.get(&key);
    if known.is_some_and(|sheet| sheet.asked && sheet.scene.strong_count() > 0) {
        return;
    }
    let sheet = Sheet {
        scene: Arc::downgrade(scene),
        image: None,
        since: None,
        seen: now,
        asked: true,
        view,
    };
    sheets.all.insert(key, sheet);
    enqueue(key, cx);
}

/// The image of a page that is best for a width: the smallest that is as wide,
/// or the largest there is.
pub fn nearest(scene: &Arc<Scene>, width: u32, cx: &mut App) -> Option<Arc<RenderImage>> {
    let page = Arc::as_ptr(scene) as usize;
    let now = cx.background_executor().now();
    let sheets = cx.default_global::<Sheets>();
    let ready = sheets.all.iter_mut().filter(|((of, _), _)| *of == page);
    let ready = ready.filter_map(|((_, wide), sheet)| {
        let image = sheet.image.clone()?;
        sheet.seen = now;
        Some((*wide, image))
    });
    // A little wider than the image still looks sharp in motion.
    let fits = |wide: u32| wide * 11 / 10 >= width;
    ready
        .min_by_key(|(wide, _)| (!fits(*wide), wide.abs_diff(width)))
        .map(|(_, image)| image)
}

fn paint(
    scene: &Arc<Scene>,
    bounds: Bounds<Pixels>,
    corners: Corners<Pixels>,
    dark: bool,
    window: &mut Window,
    cx: &mut App,
) {
    // A little before it comes into view, so that it is there in time.
    let near = window.content_mask().bounds.dilate(px(400.0));
    if bounds.size.width <= px(1.0) || !near.intersects(&bounds) {
        return;
    }
    let scale = window.scale_factor();
    let snap = |at: Pixels| px((f32::from(at) * scale).round() / scale);
    let width = (f32::from(bounds.size.width) * scale).round().max(1.0) as u32;
    let key = (Arc::as_ptr(scene) as usize, width);
    ask(key, scene, window, cx);
    let sheets = cx.default_global::<Sheets>();
    let since = sheets.all.get(&key).and_then(|sheet| sheet.since);
    let Some((image, exact)) = sheets.image(key) else {
        return;
    };
    // One pixel of the image is one of the screen, or the text blurs.
    let place = if exact {
        let height = raster::height_of(width) as f32 / scale;
        let origin = point(snap(bounds.origin.x), snap(bounds.origin.y));
        Bounds::new(origin, size(px(width as f32 / scale), px(height)))
    } else {
        bounds
    };
    window
        .paint_image(place, place, corners, image, 0, false)
        .ok();
    let passed = since.map(|since| cx.background_executor().now() - since);
    if let Some(passed) = passed.filter(|passed| *passed < motion::TOUCH) {
        let left = 1.0 - passed.as_secs_f32() / motion::TOUCH.as_secs_f32();
        window.paint_quad(fill(place, gpui::white().opacity(left)).corner_radii(corners));
        crate::moving::next_frame(window);
    }
    if dark {
        window.paint_quad(fill(place, gpui::black().opacity(0.1)).corner_radii(corners));
    }
}

/// An A4 page as wide as its container. It is empty paper until it is drawn.
pub fn sheet(scene: Option<Arc<Scene>>, corners: Corners<Pixels>, cx: &App) -> Div {
    let dark = theme::extra(cx).dark;
    let light = if dark { 0.9 } else { 1.0 };
    let paper = div()
        .w_full()
        .aspect_ratio(PAGE_WIDTH / PAGE_HEIGHT)
        .rounded_tl(corners.top_left)
        .rounded_tr(corners.top_right)
        .rounded_bl(corners.bottom_left)
        .rounded_br(corners.bottom_right)
        .bg(gpui::hsla(0.0, 0.0, light, 1.0));
    let Some(scene) = scene else {
        return paper;
    };
    let drawing = canvas(
        |_, _, _| (),
        move |bounds, (), window, cx| paint(&scene, bounds, corners, dark, window, cx),
    );
    paper.child(drawing.size_full())
}

#[cfg(test)]
mod tests {
    use lanjut_core::layout::thumbnail;
    use lanjut_core::model::sample;
    use lanjut_core::templates::Template;

    use super::{SMALL, image_of, more_ink};

    #[test]
    fn a_larger_sheet_gets_no_more_ink() {
        assert!(more_ink(44) > more_ink(88) && more_ink(88) > 1.0);
        assert!((more_ink(SMALL) - 1.0).abs() < f32::EPSILON);
    }

    #[test]
    fn a_small_sheet_has_the_size_that_was_asked_for() {
        let resume = sample("en", "A sheet");
        let page = thumbnail(&resume, Template::ALL[0]);
        for width in [1, 44, SMALL] {
            let image = image_of(&page, width).expect("an image");
            assert_eq!(image.size(0).width.0, width as i32);
        }
    }
}
