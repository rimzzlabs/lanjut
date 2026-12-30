//! A sheet of paper that goes from its small place to its large one and back: a
//! card of the library that becomes the first page on the desk, or a tile that
//! becomes the open template. There is one sheet: while it is on its way, both
//! places are empty. What flies is an image, because the letters of a page
//! would be drawn again in each size. At the end the real page lies under the
//! image, in the same place, and the image fades from it.

use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;

use gpui::{
    AnyElement, App, Bounds, BoxShadow, Corners, Global, Hsla, IntoElement, ParentElement as _,
    Pixels, SpringConfig, Styled as _, Window, canvas, div, fill, point, px, size,
};
use lanjut_core::scene::Scene;

use crate::moving::Moving;
use crate::{motion, page, sheet, theme, ui};

/// Where a sheet of paper can lie.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Place {
    /// A résumé of the library.
    Card(String),
    /// A page of the open résumé.
    Desk(usize),
    /// The first page in the preview of a new résumé.
    Draft,
    /// A template of the gallery.
    Tile(String),
    /// A page of the open template.
    Sheet(usize),
}

/// The edge of a sheet of paper in one place.
#[derive(Clone, Debug)]
pub struct Skin {
    pub radius: f32,
    pub border: Option<Hsla>,
    pub shadows: Vec<BoxShadow>,
}

#[derive(Clone, Debug)]
struct Spot {
    bounds: Bounds<Pixels>,
    /// What cuts the sheet off there.
    view: Bounds<Pixels>,
    skin: Rc<Skin>,
    /// It belongs to a sheet that is gone, so the page leaves from here, and
    /// not from the place that has the name now.
    lent: bool,
}

struct Flight {
    home: Place,
    desk: Place,
    home_spot: Option<Spot>,
    desk_spot: Option<Spot>,
    home_scene: Arc<Scene>,
    desk_scene: Arc<Scene>,
    /// From 0 at home to 1 on the desk.
    way: Moving,
    /// How much of the image is left over the real page.
    landing: Option<Moving>,
    /// The frames that it waited for its end to show.
    waited: u8,
    /// There is a picture of the page, so the sheet can leave its place.
    is_ready: bool,
}

#[derive(Default)]
struct Flights {
    spots: HashMap<Place, Spot>,
    flying: Vec<Flight>,
    /// A sheet flies in this frame, or has just landed.
    busy: bool,
}

impl Global for Flights {}

const LANDING: SpringConfig = SpringConfig::new(2500.0, 100.0, 1.0);
/// Less than half a pixel of the longest way.
const NEAR: f32 = 0.0006;
/// An end that does not show after so many frames is not there.
const PATIENCE: u8 = 12;

/// Marks where a sheet lies. It fills its parent, which must be `relative`,
/// and its parent must show although the sheet itself is away.
pub fn spot(place: Place, skin: Skin) -> impl IntoElement {
    let skin = Rc::new(skin);
    canvas(
        move |bounds, window, cx| {
            let view = window.content_mask().bounds;
            let lent = false;
            let spot = Spot {
                bounds,
                view,
                skin,
                lent,
            };
            cx.default_global::<Flights>().spots.insert(place, spot);
        },
        |_, (), _, _| {},
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

/// Has a picture of a page at hand that is drawn as text, so that the sheet can
/// leave in the first frame.
pub fn picture(scene: Arc<Scene>) -> impl IntoElement {
    canvas(
        move |bounds, window, cx| {
            let wide = (f32::from(bounds.size.width) * window.scale_factor()).round() as u32;
            sheet::prepare(&scene, wide, window.current_view(), cx);
            sheet::nearest(&scene, wide, cx);
        },
        |_, (), _, _| {},
    )
    .absolute()
    .top_0()
    .left_0()
    .w_full()
}

/// Forgets the places of a page that marks them again in this frame.
pub fn forget(gone: impl Fn(&Place) -> bool, cx: &mut App) {
    if let Some(flights) = cx.try_global::<Flights>()
        && flights.spots.keys().any(&gone)
    {
        cx.default_global::<Flights>()
            .spots
            .retain(|place, _| !gone(place));
    }
}

/// Whether the sheet of this place is on its way, so that the place is empty.
pub fn is_away(place: &Place, cx: &App) -> bool {
    cx.try_global::<Flights>().is_some_and(|flights| {
        flights.flying.iter().any(|flight| {
            let landed = flight.landing.is_some().then(|| flight.goal());
            let waits = (!flight.is_ready).then(|| flight.start());
            (flight.home == *place || flight.desk == *place)
                && landed != Some(place)
                && waits != Some(place)
        })
    })
}

/// A sheet that lies in one place takes its way from there as another one: the
/// preview of a new résumé becomes its card.
pub fn hand_over(from: &Place, to: Place, cx: &mut App) {
    let spots = &mut cx.default_global::<Flights>().spots;
    if let Some(spot) = spots.remove(from) {
        spots.insert(to, Spot { lent: true, ..spot });
    }
}

/// How far a place that shows no longer is out of what showed it: below zero
/// above its top, over zero under its end.
pub fn out_of_view(place: &Place, cx: &App) -> Option<Pixels> {
    let spot = cx.try_global::<Flights>()?.spots.get(place)?;
    let (above, below) = (
        spot.bounds.top() - spot.view.top(),
        spot.bounds.bottom() - spot.view.bottom(),
    );
    Some(if above < px(0.0) {
        above
    } else {
        below.min(above).max(px(0.0))
    })
}

/// Whether the pages must be drawn anew in this frame, because a sheet leaves
/// its place or comes to it.
pub fn is_busy(cx: &App) -> bool {
    cx.try_global::<Flights>()
        .is_some_and(|flights| flights.busy)
}

/// Turns the sheet of a home around, if it is on its way.
pub fn turn(home: &Place, to_desk: bool, cx: &mut App) -> bool {
    let mut flying = cx.default_global::<Flights>().flying.iter_mut();
    let Some(flight) = flying.find(|flight| flight.home == *home) else {
        return false;
    };
    if !to_desk && flight.is_lent() {
        return false;
    }
    flight.way.to(if to_desk { 1.0 } else { 0.0 });
    flight.landing = None;
    flight.waited = 0;
    true
}

/// The page of the desk that shows the most.
pub fn most_seen(is_page: impl Fn(&Place) -> Option<usize>, cx: &App) -> Option<usize> {
    let flights = cx.try_global::<Flights>()?;
    let area = |spot: &Spot| {
        let seen = spot.bounds.intersect(&spot.view).size;
        f32::from(seen.width).max(0.0) * f32::from(seen.height).max(0.0)
    };
    let seen = flights
        .spots
        .iter()
        .filter_map(|(place, spot)| Some((is_page(place)?, area(spot))));
    let seen = seen.filter(|(_, area)| *area > 0.0);
    // The first of two pages that show the same.
    seen.max_by(|a, b| a.1.total_cmp(&b.1).then(b.0.cmp(&a.0)))
        .map(|(page, _)| page)
}

/// One sheet, and the picture it has in each of its two places.
pub struct Way {
    pub home: (Place, Arc<Scene>),
    pub desk: (Place, Arc<Scene>),
}

/// Sends a sheet on its way. False means that it cannot
/// fly, and the pages change without it.
pub fn fly(way: Way, to_desk: bool, window: &Window, cx: &mut App) -> bool {
    if cx.reduce_motion() {
        return false;
    }
    let (home, desk) = (way.home, way.desk);
    let goal = if to_desk { 1.0 } else { 0.0 };
    let view = window.current_view();
    let flights = cx.default_global::<Flights>();
    let (start, end) = if to_desk {
        (&home.0, &desk.0)
    } else {
        (&desk.0, &home.0)
    };
    let Some(from) = flights.spots.get(start).cloned() else {
        return false;
    };
    if from.bounds.intersect(&from.view).size.width <= px(1.0) {
        return false;
    }
    flights.spots.remove(end);
    let mut moving = Moving::new(1.0 - goal, motion::PAPER, NEAR);
    moving.to(goal);
    let (home_spot, desk_spot) = if to_desk {
        (Some(from), None)
    } else {
        (None, Some(from))
    };
    let wide = desk_spot.as_ref().map(|spot| spot.bounds.size.width);
    // One sheet of a place at a time.
    flights
        .flying
        .retain(|flight| flight.home != home.0 && flight.desk != desk.0);
    flights.flying.push(Flight {
        home: home.0,
        desk: desk.0,
        home_spot,
        desk_spot,
        home_scene: home.1.clone(),
        desk_scene: desk.1.clone(),
        way: moving,
        landing: None,
        waited: 0,
        is_ready: false,
    });
    look(cx);
    // The large image is there early, so that the sheet does not blur as it
    // grows.
    let wide = wide.unwrap_or(px(lanjut_core::layout::PAGE_WIDTH));
    let wide = (f32::from(wide) * window.scale_factor()).round() as u32;
    for scene in [desk.1, home.1] {
        sheet::prepare(&scene, wide, view, cx);
        sheet::prepare(&scene, wide * 3 / 5, view, cx);
    }
    true
}

fn between(from: Bounds<Pixels>, to: Bounds<Pixels>, share: f32) -> Bounds<Pixels> {
    let mix = |from: Pixels, to: Pixels| from + (to - from) * share;
    let corner = point(mix(from.left(), to.left()), mix(from.top(), to.top()));
    let end = point(
        mix(from.right(), to.right()),
        mix(from.bottom(), to.bottom()),
    );
    Bounds::from_corners(corner, end)
}

/// What a sheet looks like in this frame.
struct Pose {
    bounds: Bounds<Pixels>,
    view: Bounds<Pixels>,
    share: f32,
    home: Rc<Skin>,
    desk: Rc<Skin>,
}

impl Flight {
    fn is_lent(&self) -> bool {
        self.home_spot.as_ref().is_some_and(|spot| spot.lent)
    }

    fn goal(&self) -> &Place {
        if self.way.target() > 0.5 {
            &self.desk
        } else {
            &self.home
        }
    }

    fn start(&self) -> &Place {
        if self.way.target() > 0.5 {
            &self.home
        } else {
            &self.desk
        }
    }

    fn pose(&self) -> Option<Pose> {
        let known = self.home_spot.as_ref().or(self.desk_spot.as_ref())?;
        let home = self.home_spot.as_ref().unwrap_or(known);
        let desk = self.desk_spot.as_ref().unwrap_or(known);
        let share = self.way.value();
        Some(Pose {
            bounds: between(home.bounds, desk.bounds, share),
            view: between(home.view, desk.view, share),
            share,
            home: home.skin.clone(),
            desk: desk.skin.clone(),
        })
    }

    const fn is_whole(&self) -> bool {
        self.home_spot.is_some() && self.desk_spot.is_some()
    }
}

/// Lets a sheet leave its place as soon as there is a picture of its page.
fn look(cx: &mut App) {
    let flights = cx.default_global::<Flights>();
    let waiting = flights.flying.iter().enumerate();
    let waiting: Vec<_> = waiting
        .filter(|(_, flight)| !flight.is_ready)
        .map(|(index, flight)| {
            let from_home = flight.way.target() > 0.5;
            let scene = if from_home {
                &flight.home_scene
            } else {
                &flight.desk_scene
            };
            (index, scene.clone(), flight.waited > PATIENCE / 2)
        })
        .collect();
    for (index, scene, is_late) in waiting {
        let has_picture = sheet::nearest(&scene, 1, cx).is_some();
        if let Some(flight) = cx.global_mut::<Flights>().flying.get_mut(index) {
            flight.is_ready = has_picture || is_late;
        }
    }
}

/// Moves each sheet on by one frame, before the pages of the frame are drawn.
pub fn step(window: &Window, cx: &mut App) {
    if !cx.has_global::<Flights>() {
        return;
    }
    look(cx);
    let now = cx.background_executor().now();
    let flights = cx.global_mut::<Flights>();
    flights.busy = !flights.flying.is_empty();
    if !flights.busy {
        return;
    }
    flights.flying.retain_mut(|flight| {
        if !flight.is_whole() || !flight.is_ready {
            flight.waited += 1;
            return flight.waited <= PATIENCE;
        }
        if let Some(landing) = &mut flight.landing {
            landing.step(now);
            return !landing.rests();
        }
        flight.way.step(now);
        if flight.way.rests() {
            let mut landing = Moving::new(1.0, LANDING, 0.01);
            landing.to(0.0);
            landing.step(now);
            flight.landing = Some(landing);
        }
        true
    });
    crate::moving::ask_frame(window);
}

/// The paper itself: its shadows, its white, and its edge.
fn paint_paper(pose: &Pose, window: &mut Window, cx: &App) {
    let share = pose.share.clamp(0.0, 1.0);
    let mix = |from: f32, to: f32| (to - from).mul_add(share, from);
    let corners = Corners::all(px(mix(pose.home.radius, pose.desk.radius)));
    let faded = |skin: &Skin, by: f32| -> Vec<BoxShadow> {
        let shadows = skin.shadows.iter().map(|shadow| BoxShadow {
            color: shadow.color.opacity(by),
            ..shadow.clone()
        });
        shadows.collect()
    };
    let mut shadows = faded(&pose.home, 1.0 - share);
    shadows.extend(faded(&pose.desk, share));
    // It is above everything while it is away from both places.
    let lift = 4.0 * share * (1.0 - share);
    shadows.push(ui::shadow(24.0, 48.0, -12.0, 0.28 * lift));
    window.paint_drop_shadows(pose.bounds, corners, &shadows);
    window.paint_quad(fill(pose.bounds, page::paper(cx)).corner_radii(corners));
    if let Some(border) = pose.desk.border.or(pose.home.border) {
        let quad = gpui::outline(pose.bounds, border.opacity(share), gpui::BorderStyle::Solid);
        window.paint_quad(quad.corner_radii(corners));
    }
}

/// The page on the paper, inside its edge.
fn paint_print(pose: &Pose, scene: &Arc<Scene>, window: &mut Window, cx: &mut App) {
    let share = pose.share.clamp(0.0, 1.0);
    let edge = |skin: &Skin| if skin.border.is_some() { 1.0f32 } else { 0.0 };
    let edge = edge(&pose.home).mul_add(1.0 - share, edge(&pose.desk) * share);
    let inner = Bounds::new(
        pose.bounds.origin + point(px(edge), px(edge)),
        size(
            pose.bounds.size.width - px(2.0 * edge),
            pose.bounds.size.height - px(2.0 * edge),
        ),
    );
    let radius = (pose.desk.radius - pose.home.radius).mul_add(share, pose.home.radius) - edge;
    let corners = Corners::all(px(radius.max(0.0)));
    let wide = f32::from(inner.size.width) * window.scale_factor();
    let Some(image) = sheet::nearest(scene, wide.round() as u32, cx) else {
        return;
    };
    window
        .paint_image(inner, inner, corners, image, 0, false)
        .ok();
    if theme::extra(cx).dark {
        window.paint_quad(fill(inner, gpui::black().opacity(0.1)).corner_radii(corners));
    }
}

/// The sheets on their way, over the pages. It must come after them, because
/// they say in the same frame where a sheet begins and ends, and which one
/// leaves.
pub fn layer() -> impl IntoElement {
    canvas(
        |bounds, window, cx| {
            let sheets = div().relative().size_full().children(sheets(cx));
            let mut sheets = sheets.into_any_element();
            sheets.prepaint_as_root(bounds.origin, bounds.size.into(), window, cx);
            sheets
        },
        |_, mut sheets, window, cx| sheets.paint(window, cx),
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

fn sheets(cx: &App) -> Vec<AnyElement> {
    let Some(flights) = cx.try_global::<Flights>() else {
        return Vec::new();
    };
    let flying = flights.flying.iter().enumerate();
    let flying = flying.filter(|(_, flight)| flight.is_ready);
    let sheets = flying.map(|(index, flight)| {
        let share = flight.way.value();
        let part = |prints: Option<Arc<Scene>>| {
            canvas(
                move |_, _, cx| see(index, cx),
                move |_, pose: Option<Rc<Pose>>, window, cx| {
                    let Some(pose) = pose else { return };
                    let mask = gpui::ContentMask { bounds: pose.view };
                    window.with_content_mask(Some(mask), |window| match &prints {
                        Some(scene) => paint_print(&pose, scene, window, cx),
                        None => paint_paper(&pose, window, cx),
                    });
                },
            )
            .absolute()
            .size_full()
        };
        let landed = flight.landing.is_some();
        // The picture of home shows through that of the desk near home.
        let same = Arc::ptr_eq(&flight.home_scene, &flight.desk_scene);
        let desk = if same {
            0.0
        } else {
            (share * 2.0 - 0.2).clamp(0.0, 1.0)
        };
        let left = flight.landing.map_or(1.0, |landing| landing.value());
        let mut sheet = div().absolute().top_0().left_0().size_full().opacity(left);
        if !landed {
            sheet = sheet.child(part(None));
        }
        if desk < 1.0 {
            sheet = sheet.child(part(Some(flight.home_scene.clone())));
        }
        if desk > 0.0 {
            let print = part(Some(flight.desk_scene.clone()));
            sheet = sheet.child(div().absolute().size_full().opacity(desk).child(print));
        }
        sheet.into_any_element()
    });
    sheets.collect()
}

/// The pose of a sheet, with its places as this frame has them.
fn see(index: usize, cx: &mut App) -> Option<Rc<Pose>> {
    let Flights { spots, flying, .. } = cx.default_global::<Flights>();
    let flight = flying.get_mut(index)?;
    let home = spots.get(&flight.home).cloned();
    let desk = spots.get(&flight.desk).cloned();
    if !flight.is_lent() {
        flight.home_spot = home.or_else(|| flight.home_spot.take());
    }
    flight.desk_spot = desk.or_else(|| flight.desk_spot.take());
    flight.pose().map(Rc::new)
}
