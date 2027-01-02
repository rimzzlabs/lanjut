//! The size of the whole interface, like the zoom of a browser. The window
//! gets another number of pixels for each point, so every part grows alike and
//! all the letters are drawn at their real size. The layout keeps its points.

#[cfg_attr(target_os = "macos", path = "scale/native_mac.rs")]
#[cfg_attr(target_os = "linux", path = "scale/native_linux.rs")]
mod native;

use std::time::Duration;

use gpui::{
    AnyWindowHandle, App, Context, IntoElement, ParentElement as _, ScrollDelta, Styled as _,
    Window, px,
};
use gpui_component::h_flex;
use serde_json::{Map, Value};

use crate::copy::size as text;
use crate::menu::{self, Menu};
use crate::workspace::Workspace;
use crate::{toast, ui};
// The smoke test uses the rest.
#[cfg_attr(not(feature = "smoke"), allow(unused_imports))]
pub use native::{CAN_RESIZE, choice, choose, factor, is_settled, of_first_screen, percent};

#[cfg(target_os = "linux")]
pub use native::{look, opens_at, room, see_first_screen, see_screen, start};

/// How far a ring reaches out of its box, for one that looks like a line of
/// `points`. GPUI moves the edge of a shadow out to the next whole pixel, so a
/// ring of 1.25 pixels would get two. Half a pixel less gives a whole number of
/// them, rounded as GPUI rounds a border.
pub fn ring(points: f32) -> f32 {
    ring_at(points, native::pixels())
}

fn ring_at(points: f32, pixels: f32) -> f32 {
    ((points * pixels - 0.5).ceil().max(1.0) - 0.5) / pixels
}

pub const SETTING: &str = "uiSize";
/// The sizes that the menu and the keys give, in percent.
pub const STEPS: [u32; 8] = [80, 90, 100, 110, 125, 150, 175, 200];
const LEAST: u32 = STEPS[0];
const MOST: u32 = STEPS[STEPS.len() - 1];
/// A screen of this height, in points of Windows, shows everything at 100.
const PLAIN: f32 = 1080.0;
/// What the person chose for a screen of 2560 by 1440.
const TALL: (f32, f32) = (1440.0, 128.0);
/// Automatic never gives more.
const MOST_ALONE: f32 = 150.0;
/// A size that changes in steps of one waits until the steps are over, or the
/// button would leave the pointer.
const PAUSE: Duration = Duration::from_millis(350);

gpui::actions!(lanjut, [Larger, Smaller, UsualSize]);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Choice {
    #[default]
    Automatic,
    Percent(u32),
}

impl Choice {
    pub fn parse(value: Option<&Value>) -> Self {
        let number = value.and_then(Value::as_u64);
        let number = number.and_then(|number| u32::try_from(number).ok());
        number.map_or(Self::Automatic, Self::percent)
    }

    pub fn percent(percent: u32) -> Self {
        Self::Percent(percent.clamp(LEAST, MOST))
    }

    pub fn write(self) -> Value {
        match self {
            Self::Automatic => "auto".into(),
            Self::Percent(percent) => percent.into(),
        }
    }

    fn on(self, screen: Screen) -> u32 {
        match self {
            Self::Automatic => automatic(screen),
            Self::Percent(percent) => percent,
        }
    }
}

/// A screen: its pixels, and the scale that Windows has for it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Screen {
    pub width: f32,
    pub height: f32,
    pub scale: f32,
}

/// The size for a screen. A very wide one counts by its height, and one that
/// stands counts by its width. What the scale of Windows already gives is not
/// given twice: from 150 percent on, nothing is added.
fn automatic(screen: Screen) -> u32 {
    let height = (screen.width * 9.0 / 16.0).min(screen.height) / screen.scale;
    let more = (height - PLAIN) * (TALL.1 - 100.0) / (TALL.0 - PLAIN);
    let share = ((1.5 - screen.scale) / 0.5).clamp(0.0, 1.0);
    (100.0 + more.clamp(0.0, MOST_ALONE - 100.0) * share).round() as u32
}

/// The next size of the list in one direction.
fn next(percent: u32, larger: bool) -> u32 {
    let next = if larger {
        STEPS.into_iter().find(|step| *step > percent)
    } else {
        STEPS.into_iter().rev().find(|step| *step < percent)
    };
    next.unwrap_or(percent)
}

/// Takes the saved size, before the window opens.
pub fn load(settings: &Map<String, Value>) {
    native::choose(Choice::parse(settings.get(SETTING)));
}

/// Gives the window its size, now and on each screen that it goes to.
pub fn install(window: &Window) {
    #[cfg(target_os = "linux")]
    let _ = window; // `linux::open` did it.
    #[cfg(not(target_os = "linux"))]
    if let Some(number) = crate::placement::number(window) {
        native::install(number);
    }
}

fn apply(window: &Window) {
    #[cfg(target_os = "linux")]
    native::ask(window);
    #[cfg(not(target_os = "linux"))]
    if let Some(number) = crate::placement::number(window) {
        native::ask(number);
    }
}

/// Turns the size with the wheel. A step of a wheel is three lines.
pub fn turn(delta: ScrollDelta, left: &mut f32, window: &mut Window, cx: &mut App) {
    *left += match delta {
        ScrollDelta::Lines(lines) => (lines.y / 3.0).clamp(-1.0, 1.0),
        ScrollDelta::Pixels(pixels) => f32::from(pixels.y) / 100.0,
    };
    if left.abs() >= 0.99 {
        let larger = *left > 0.0;
        *left = 0.0;
        if larger {
            window.dispatch_action(Box::new(Larger), cx);
        } else {
            window.dispatch_action(Box::new(Smaller), cx);
        }
    }
}

/// The note that shows the new size. The next one takes its place.
struct Note;

impl Workspace {
    /// Hears the keys of the size wherever the focus is, also in a dialog.
    pub fn listen_for_size(window: &Window, cx: &mut Context<Self>) {
        if !CAN_RESIZE {
            return;
        }
        let (window, this) = (window.window_handle(), cx.entity().downgrade());
        let run = move |cx: &mut App, to: fn(u32) -> Choice| {
            let this = this.clone();
            let act = move |window: AnyWindowHandle, cx: &mut App| {
                window.update(cx, |_, window, cx| {
                    this.update(cx, |this, cx| {
                        this.pick_size(to(native::percent()), window, cx);
                        let note = toast::info(text::now(native::choice(), native::percent()));
                        toast::show(note.id::<Note>(), window, cx);
                    })
                })
            };
            // The window is busy with the key.
            cx.defer(move |cx| {
                act(window, cx).ok();
            });
        };
        let (larger, smaller) = (run.clone(), run.clone());
        // For the whole app, and not only for this view.
        let cx: &mut App = cx;
        cx.on_action(move |_: &Larger, cx| {
            larger(cx, |now| Choice::percent(next(now, true)));
        });
        cx.on_action(move |_: &Smaller, cx| {
            smaller(cx, |now| Choice::percent(next(now, false)));
        });
        cx.on_action(move |_: &UsualSize, cx| run(cx, |_| Choice::Automatic));
    }

    pub fn pick_size(&mut self, choice: Choice, window: &mut Window, cx: &mut Context<Self>) {
        self.size_timer = None;
        native::choose(choice);
        apply(window);
        self.remember(SETTING, choice.write(), window, cx);
        cx.notify();
    }

    pub fn step_size(&mut self, larger: bool, window: &mut Window, cx: &mut Context<Self>) {
        let now = native::percent();
        let to = if larger { now + 1 } else { now - 1 };
        native::choose(Choice::percent(to));
        self.remember(SETTING, native::choice().write(), window, cx);
        self.size_timer = Some(cx.spawn_in(window, async move |_, cx| {
            cx.background_executor().timer(PAUSE).await;
            cx.update(|window, _| apply(window)).ok();
        }));
        cx.notify();
    }

    /// The list of the sizes. `inner` is for a popover that it is in.
    pub fn size_select(
        &self,
        place: &'static str,
        inner: Option<std::rc::Rc<std::cell::Cell<bool>>>,
        height: f32,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let view = cx.entity();
        // In the menu of the settings a long word would push the list out of it.
        let shown = if inner.is_some() {
            text::short(native::choice())
        } else {
            text::value(native::choice(), native::percent())
        };
        let button = ui::select(place, text::LABEL, ui::small_text(shown), cx).h(px(height));
        Menu::new(format!("sizes-{place}"), button, move |_: &App| {
            let choices =
                std::iter::once(Choice::Automatic).chain(STEPS.into_iter().map(Choice::Percent));
            let rows = choices.map(|choice| {
                let view = view.clone();
                let label = text::value(choice, native::percent_of(choice));
                menu::item(label, move |window, cx| {
                    view.update(cx, |this, cx| this.pick_size(choice, window, cx));
                })
                .checked(choice == native::choice())
                .into()
            });
            rows.collect()
        })
        .anchor(gpui::Anchor::TopRight, 4.0)
        .tells(inner)
    }

    /// The list, with a button on each side that goes on by one percent.
    pub fn size_field(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let now = native::percent();
        let step = |id: &'static str, icon: &'static str, label, on: bool| {
            ui::enabled(ui::icon_button(id, icon, label, 36.0, cx), on)
        };
        let less = step("size-less", "minus", text::SMALLER, now > LEAST);
        let more = step("size-more", "plus", text::LARGER, now < MOST);
        h_flex()
            .gap(px(4.0))
            .child(less.on_click(cx.listener(|this, _, window, cx| {
                this.step_size(false, window, cx);
            })))
            .child(self.size_select("preferences-size", None, 36.0, cx))
            .child(more.on_click(cx.listener(|this, _, window, cx| {
                this.step_size(true, window, cx);
            })))
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn on(width: f32, height: f32, scale: f32) -> u32 {
        automatic(Screen {
            width,
            height,
            scale,
        })
    }

    #[test]
    fn automatic_follows_the_screen_and_not_the_window() {
        assert_eq!(on(1366.0, 768.0, 1.0), 100);
        assert_eq!(on(1920.0, 1080.0, 1.0), 100);
        assert_eq!(on(1920.0, 1200.0, 1.0), 100);
        assert_eq!(on(2560.0, 1440.0, 1.0), 128);
        assert_eq!(on(2560.0, 1600.0, 1.0), 128);
        assert_eq!(on(3440.0, 1440.0, 1.0), 128);
        assert_eq!(on(1440.0, 2560.0, 1.0), 100);
        assert_eq!(on(3840.0, 2160.0, 1.0), 150);
    }

    #[test]
    fn automatic_adds_less_to_a_scale_of_windows() {
        // 1.25 times 103 is again about 128.
        assert_eq!(on(2560.0, 1440.0, 1.25), 103);
        assert_eq!(on(3840.0, 2160.0, 1.25), 125);
        assert_eq!(on(3840.0, 2160.0, 1.5), 100);
        assert_eq!(on(3840.0, 2160.0, 2.0), 100);
    }

    #[test]
    fn a_ring_takes_whole_pixels_at_each_scale() {
        for (points, pixels, wanted) in [
            (1.0, 1.0, 1.0),
            (1.0, 0.8, 1.0),
            (1.0, 1.25, 1.0),
            (1.0, 1.28, 1.0),
            (1.0, 1.5, 1.0),
            (1.0, 1.75, 2.0),
            (1.0, 2.0, 2.0),
            (3.0, 1.0, 3.0),
            (3.0, 1.25, 4.0),
            (3.0, 1.5, 4.0),
        ] {
            // The box is on whole pixels, and GPUI rounds its shadow out.
            for side in [0.0_f32, 37.0, 1919.0] {
                let out = (side / pixels + ring_at(points, pixels)) * pixels;
                assert_eq!(out.ceil() - side, wanted, "{points} at {pixels}");
            }
        }
    }

    #[test]
    fn a_saved_size_reads_back_and_a_wrong_one_is_automatic_or_in_the_limits() {
        for choice in [Choice::Automatic, Choice::Percent(128), Choice::Percent(80)] {
            assert_eq!(Choice::parse(Some(&choice.write())), choice);
        }
        assert_eq!(Choice::parse(None), Choice::Automatic);
        for wrong in [json!("big"), json!(-3), json!(1.5), json!(null), json!([])] {
            assert_eq!(Choice::parse(Some(&wrong)), Choice::Automatic);
        }
        assert_eq!(Choice::parse(Some(&json!(0))), Choice::Percent(80));
        assert_eq!(Choice::parse(Some(&json!(9000))), Choice::Percent(200));
    }

    #[test]
    fn the_keys_go_from_any_size_to_the_next_one_of_the_list() {
        assert_eq!(next(128, true), 150);
        assert_eq!(next(128, false), 125);
        assert_eq!(next(100, true), 110);
        assert_eq!(next(200, true), 200);
        assert_eq!(next(80, false), 80);
    }
}
