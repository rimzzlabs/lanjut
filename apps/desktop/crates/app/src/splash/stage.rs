//! What the splash draws. The parts of the mark come together one shortly
//! after the other, the name comes out from behind it letter by letter, and
//! then the tagline. In the end the three go to their places in the sidebar as
//! one group. Every part follows one clock, so that no part can fall behind.

use std::sync::Arc;
use std::time::Duration;

use gpui::{
    App, Bounds, Corners, Font, Hsla, Image, ImageFormat, IntoElement, ParentElement as _, Pixels,
    ShapedLine, SharedString, SpringConfig, Styled as _, TextAlign, TextRun, Window, canvas, div,
    img, point, px, size,
};
use gpui_component::ActiveTheme as _;

use super::{Homes, LOGO};
use crate::copy::{self, shell as words};
use crate::motion::{self, BEAT, at};
use crate::{shell, theme, ui};

/// The mark, the name, and the tagline in the middle of the window.
const MARK: f32 = 116.0;
const NAME: f32 = 58.0;
const TAGLINE: f32 = 20.0;
/// Between the mark and the name.
const GAP: f32 = 26.0;
/// The lines of the sidebar are this much higher than their letters.
const LINE: f32 = 1.25;

/// The beats at which the parts start.
const LOWER: u32 = 2;
const UPPER: u32 = 4;
const LETTERS: u32 = 8;
const WORDS: u32 = 14;

/// The mark in its parts. Each keeps its place in the whole.
#[derive(Clone)]
pub struct Parts {
    tile: Arc<Image>,
    lower: Arc<Image>,
    upper: Arc<Image>,
}

impl Parts {
    pub fn new() -> Self {
        let [tile, lower, upper] = split(&String::from_utf8_lossy(LOGO))
            .map(|part| Arc::new(Image::from_bytes(ImageFormat::Svg, part.into_bytes())));
        Self { tile, lower, upper }
    }
}

/// The tile and the two shapes of the file, each as a file of its own.
fn split(logo: &str) -> [String; 3] {
    let until = |text: &str| logo.find(text).unwrap_or(logo.len());
    let (tile, group) = (until("<rect"), until("<g "));
    let first = until("<path");
    let second = logo.rfind("<path").unwrap_or(first);
    let end = logo.rfind("</g>").unwrap_or(second);
    let head = &logo[..tile];
    let shape = |path: &str| format!("{head}{}{path}</g></svg>", &logo[group..first]);
    [
        format!("{head}{}</svg>", &logo[tile..group]),
        shape(&logo[first..second]),
        shape(&logo[second..end]),
    ]
}

/// The time since the splash came, and since it began to leave.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Time {
    pub here: Duration,
    pub leaving: Option<Duration>,
}

impl Time {
    /// How far the parts are in their coming, when the splash came `passed`
    /// ago. Those that are not there when it leaves come in twice as fast, so
    /// that the whole is at its place in the sidebar.
    pub fn arrived(self, passed: Duration) -> Duration {
        passed + self.leaving.unwrap_or_default()
    }

    /// All is there, and at its place.
    pub fn is_over(self) -> bool {
        let last = LETTERS + copy::APP.len() as u32;
        self.go() >= 1.0
            && self.part(UPPER, motion::ENTRANCE) >= 1.0
            && self.part(last, motion::PAGE) >= 1.0
            && self.part(WORDS, motion::PAGE) >= 1.0
    }

    pub fn go(self) -> f32 {
        self.leaving
            .map_or(0.0, |leaving| at(motion::PAPER, leaving))
    }

    fn part(self, beat: u32, spring: SpringConfig) -> f32 {
        at(spring, self.here.saturating_sub(BEAT * beat))
    }
}

fn mix(from: f32, to: f32, share: f32) -> f32 {
    (to - from).mul_add(share, from)
}

/// Where a part is: its corner and its size.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Place {
    left: f32,
    top: f32,
    size: f32,
}

impl Place {
    fn to(self, home: Self, share: f32) -> Self {
        Self {
            left: mix(self.left, home.left, share),
            top: mix(self.top, home.top, share),
            size: mix(self.size, home.size, share),
        }
    }
}

/// A line of text at a size, in the face that it has in the sidebar.
fn line(text: &str, size: f32, font: Font, color: Hsla, window: &Window) -> ShapedLine {
    let run = TextRun {
        len: text.len(),
        font,
        color,
        background_color: None,
        underline: None,
        strikethrough: None,
    };
    let text = SharedString::from(text.to_owned());
    window
        .text_system()
        .shape_line(text, px(size), &[run], None)
}

struct Fonts {
    name: Font,
    tagline: Font,
}

impl Fonts {
    fn new() -> Self {
        let mut name = gpui::font(theme::BRAND);
        name.weight = gpui::FontWeight::BOLD;
        Self {
            name,
            tagline: theme::window_font(),
        }
    }
}

/// The three places in the middle of the window.
fn middle(name: f32, tagline: f32, side: f32, window: &Window) -> [Place; 3] {
    let center = crate::visible::area(window).center();
    let (x, y) = (f32::from(center.x), f32::from(center.y));
    let whole = MARK + GAP + name.max(tagline);
    let left = mix(x - MARK / 2.0, x - whole / 2.0, side);
    let text = left + MARK + GAP;
    let top = y - (NAME + TAGLINE) * LINE / 2.0;
    [
        Place {
            left,
            top: y - MARK / 2.0,
            size: MARK,
        },
        Place {
            left: text,
            top,
            size: NAME,
        },
        Place {
            // Letters of a large size start a little further in.
            left: text + 2.0,
            top: NAME.mul_add(LINE, top),
            size: TAGLINE,
        },
    ]
}

/// The splash of one moment.
pub fn draw(
    parts: &Parts,
    time: Time,
    homes: Homes,
    window: &Window,
    cx: &App,
) -> impl IntoElement {
    let still = cx.reduce_motion();
    let go = time.go();
    let fonts = Fonts::new();
    let (name, tagline) = (copy::APP, words::TAGLINE.to_string());
    let shape = |text: &str, size: f32, font: &Font| {
        line(text, size, font.clone(), gpui::black(), window)
            .width()
            .into()
    };
    let side = time.part(LETTERS, motion::PAPER);
    let places = middle(
        shape(name, NAME, &fonts.name),
        shape(&tagline, TAGLINE, &fonts.tagline),
        side,
        window,
    );
    // Without a place to go to, as in a narrow window, a part fades.
    let mut shown = [1.0; 3];
    let mut now = places;
    let sizes = [
        homes.mark.map(|home| f32::from(home.size.width)),
        homes.name.map(|_| shell::NAME),
        homes.tagline.map(|_| shell::TAGLINE),
    ];
    let bounds = [homes.mark, homes.name, homes.tagline];
    for (index, place) in now.iter_mut().enumerate() {
        match bounds[index].zip(sizes[index]).filter(|_| !still) {
            Some((home, size)) => {
                let home = Place {
                    left: home.left().into(),
                    top: home.top().into(),
                    size,
                };
                *place = place.to(home, go);
            }
            None => shown[index] = (1.0 - go * 1.6).clamp(0.0, 1.0),
        }
    }
    let [mark, name_at, tagline_at] = now;
    let texts = Texts {
        name: (name_at, shown[1]),
        tagline: (tagline_at, shown[2]),
        fonts,
        time,
    };
    // The letters and the light are painted on the window, and the pictures of
    // the mark lie in the page.
    let page = crate::visible::area(window).origin;
    let in_page = Place {
        left: mark.left - f32::from(page.x),
        top: mark.top - f32::from(page.y),
        ..mark
    };
    let whole = || div().absolute().top_0().left_0().size_full();
    whole()
        .child(glow(mark, time, cx).absolute().size_full())
        .child(texts.draw(tagline, cx).absolute().size_full())
        .child(
            whole()
                .opacity(shown[0])
                .child(pieces(parts, in_page, time)),
        )
}

/// The tile, and the two shapes that come into it from their corners.
fn pieces(parts: &Parts, place: Place, time: Time) -> impl IntoElement {
    let piece = |image: &Arc<Image>, beat: u32, least: f32, from: (f32, f32)| {
        let come = time.part(beat, motion::ENTRANCE);
        let size = place.size * mix(least, 1.0, come);
        let edge = (place.size - size) / 2.0;
        let off = place.size * (1.0 - come);
        img(image.clone())
            .absolute()
            .left(px(off.mul_add(from.0, place.left + edge)))
            .top(px(off.mul_add(from.1, place.top + edge)))
            .size(px(size))
            .opacity((come * 1.6).clamp(0.0, 1.0))
    };
    div()
        .absolute()
        .size_full()
        .child(piece(&parts.tile, 0, 0.6, (0.0, 0.0)))
        .child(piece(&parts.lower, LOWER, 0.7, (-0.1, 0.22)))
        .child(piece(&parts.upper, UPPER, 0.7, (0.14, -0.2)))
}

/// A soft light in the blue of the brand. It breathes once in a short start,
/// and goes on in a long one.
fn glow(place: Place, time: Time, cx: &App) -> gpui::Canvas<()> {
    let come = time.part(0, motion::PAGE);
    let turn = time.here.as_secs_f32() / motion::BREATH.as_secs_f32();
    let breath = if cx.reduce_motion() {
        0.5
    } else {
        (turn * std::f32::consts::TAU).cos().mul_add(-0.5, 0.5)
    };
    let left = (1.0 - time.go() * 1.6).clamp(0.0, 1.0);
    let most = if theme::extra(cx).dark { 1.0 } else { 0.5 };
    let color = cx
        .theme()
        .primary
        .opacity(most * come * left * mix(0.6, 1.0, breath));
    let half = place.size * mix(0.6, 0.9, breath);
    let middle = point(
        px(place.left + place.size / 2.0),
        px(place.top + place.size / 2.0),
    );
    canvas(
        |_, _, _| {},
        move |_, (), window, _| {
            let corner = middle - point(px(half), px(half));
            let bounds = Bounds::new(corner, size(px(half * 2.0), px(half * 2.0)));
            let mut light = ui::shadow(0.0, MARK * 2.4, 0.0, 0.0);
            light.color = color;
            window.paint_drop_shadows(bounds, Corners::all(px(half)), &[light]);
        },
    )
}

struct Texts {
    name: (Place, f32),
    tagline: (Place, f32),
    fonts: Fonts,
    time: Time,
}

impl Texts {
    fn draw(self, tagline: String, cx: &App) -> gpui::Canvas<()> {
        let ink = cx.theme().foreground;
        let quiet = cx.theme().muted_foreground;
        canvas(
            |_, _, _| {},
            move |_, (), window, cx| {
                self.letters(ink, window, cx);
                let (place, shown) = self.tagline;
                let come = self.time.part(WORDS, motion::PAGE);
                let place = Place {
                    top: (1.0 - come).mul_add(6.0, place.top),
                    ..place
                };
                let color = quiet.opacity(come * shown);
                paint(&tagline, place, 0.0, &self.fonts.tagline, color, window, cx);
            },
        )
    }

    /// Each letter at its place in the whole word.
    fn letters(&self, ink: Hsla, window: &mut Window, cx: &mut App) {
        let (place, shown) = self.name;
        let name = copy::APP;
        let last = LETTERS + name.len() as u32;
        if self.time.part(last, motion::PAGE) >= 1.0 {
            let color = ink.opacity(shown);
            return paint(name, place, 0.0, &self.fonts.name, color, window, cx);
        }
        let word = line(name, place.size, self.fonts.name.clone(), ink, window);
        for (index, letter) in name.char_indices() {
            let come = self.time.part(LETTERS + index as u32, motion::PAGE);
            let off: Pixels = word.x_for_index(index);
            let from = Place {
                left: (1.0 - come).mul_add(-place.size * 0.35, place.left),
                ..place
            };
            let color = ink.opacity(come * come * shown);
            let letter = letter.to_string();
            paint(
                &letter,
                from,
                off.into(),
                &self.fonts.name,
                color,
                window,
                cx,
            );
        }
    }
}

fn paint(
    text: &str,
    place: Place,
    off: f32,
    font: &Font,
    color: Hsla,
    window: &mut Window,
    cx: &mut App,
) {
    if color.a <= 0.0 {
        return;
    }
    let shaped = line(text, place.size, font.clone(), color, window);
    let origin = point(px(place.left + off), px(place.top));
    let height = px(place.size * LINE);
    // A letter that the font cannot give is only missing from the splash.
    shaped
        .paint(origin, height, TextAlign::Left, None, window, cx)
        .ok();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_parts_of_the_mark_are_the_whole_mark() {
        let logo = String::from_utf8_lossy(LOGO);
        let [tile, lower, upper] = split(&logo);
        assert!(tile.contains("<rect") && !tile.contains("<path"));
        for (shape, part) in [(&lower, 0), (&upper, 1)] {
            let path = logo.split("<path").nth(part + 1).unwrap();
            let path = path.split("/>").next().unwrap();
            assert!(shape.contains(path), "a shape is not that of the mark");
            assert_eq!(shape.matches("<path").count(), 1);
            assert!(!shape.contains("<rect") && shape.contains("fill=\"#fff\""));
            assert!(shape.starts_with("<svg") && shape.ends_with("</svg>"));
        }
    }

    #[test]
    fn the_splash_is_over_only_when_every_part_is_at_its_place() {
        let long = Duration::from_secs(2);
        let time = |here: Duration, leaving| Time { here, leaving };
        assert!(!time(long, None).is_over());
        assert!(!time(long, Some(BEAT)).is_over());
        assert!(!time(BEAT * WORDS, Some(long)).is_over());
        assert!(time(long, Some(long)).is_over());
    }

    #[test]
    fn the_parts_come_in_twice_as_fast_once_the_splash_leaves() {
        let time = Time {
            here: BEAT,
            leaving: Some(BEAT * 3),
        };
        assert_eq!(time.arrived(BEAT * 4), BEAT * 7);
        assert_eq!(Time::default().arrived(BEAT * 4), BEAT * 4);
    }

    #[test]
    fn every_part_is_there_after_a_while() {
        let time = Time {
            here: BEAT * 23,
            leaving: None,
        };
        for (beat, spring) in [
            (0, motion::ENTRANCE),
            (UPPER, motion::ENTRANCE),
            (LETTERS + 5, motion::PAGE),
            (WORDS, motion::PAGE),
        ] {
            assert!((time.part(beat, spring) - 1.0).abs() < 0.02, "{beat}");
        }
    }
}
