//! How things move on screen: the durations and curves of the web
//! app (`globals.css`, and `motion/react` in its components), on the motion
//! clock of the interface kit. Every value starts from where it is, so a
//! change in the middle of a move turns it around. With reduced motion, a fade
//! stays and a movement goes to its end at once.

use std::cell::Cell;
use std::time::Duration;

use gpui::{
    App, Div, ElementId, ParentElement as _, SpringConfig, SpringState, Styled as _, Window, div,
    px,
};
use gpui_base::motion::{ReducedMotion, Transition, transition};

use crate::copy::preferences as text;
#[cfg(target_os = "linux")]
use crate::linux::windows_moves;
#[cfg(target_os = "macos")]
use crate::mac::windows_moves;
use crate::word::Word;

pub const SETTING: &str = "animation";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Choice {
    #[default]
    System,
    On,
    Off,
}

impl Choice {
    pub const ALL: [Self; 3] = [Self::System, Self::On, Self::Off];

    pub const fn id(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::On => "on",
            Self::Off => "off",
        }
    }

    pub fn parse(id: &str) -> Self {
        Self::ALL
            .into_iter()
            .find(|choice| choice.id() == id)
            .unwrap_or_default()
    }

    pub const fn label(self) -> Word {
        match self {
            Self::System => text::SYSTEM,
            Self::On => text::ON,
            Self::Off => text::OFF,
        }
    }
}

/// Whether Windows shows animations ("Show animations in Windows").
#[cfg(windows)]
#[allow(unsafe_code)] // A call to Windows that fills one flag.
fn windows_moves() -> bool {
    use windows::Win32::UI::WindowsAndMessaging::{
        SPI_GETCLIENTAREAANIMATION, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, SystemParametersInfoW,
    };
    let mut moves = windows::core::BOOL(1);
    let slot = Some((&raw mut moves).cast());
    let none = SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0);
    let read = unsafe { SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, slot, none) };
    read.is_err() || moves.as_bool()
}

pub fn apply(choice: Choice, cx: &mut App) {
    let still = match choice {
        Choice::System => !windows_moves(),
        Choice::On => false,
        Choice::Off => true,
    };
    cx.set_reduce_motion(still);
}

/// The springs of the app. Each kind of motion has one, so that everything of
/// that kind moves alike. The first two have the numbers of the web app.
///
/// The mark of the page in the sidebar, of a tab, and of a stage.
pub const MARK: SpringConfig = SpringConfig::new(520.0, 42.0, 1.0);
/// The pill of a segmented control, and the knob of a switch.
pub const PILL: SpringConfig = SpringConfig::new(500.0, 40.0, 1.0);
/// A page that comes in as the one before it goes.
pub const PAGE: SpringConfig = SpringConfig::new(676.0, 52.0, 1.0);
/// A sheet of paper that goes from its card to the desk, and back.
pub const PAPER: SpringConfig = SpringConfig::new(484.0, 44.0, 1.0);

/// The mark of Lanjut as the app starts. It goes a little too far, and back.
pub const ENTRANCE: SpringConfig = SpringConfig::new(420.0, 28.0, 1.0);

/// Between two things that come one shortly after the other: the parts of the
/// mark, the letters of the name, and the cards of the first page.
pub const BEAT: Duration = Duration::from_millis(35);
/// One breath of the light behind the mark, while a start takes long.
pub const BREATH: Duration = Duration::from_millis(1600);

/// How far a spring from 0 to 1 is after a time. For what follows a clock and
/// never turns around.
pub fn at(spring: SpringConfig, passed: Duration) -> f32 {
    let still = SpringState {
        position: 0.0,
        velocity: 0.0,
    };
    let now = spring.step(still, 1.0, passed.as_secs_f32());
    if spring.is_settled(now, 1.0, 0.001) {
        1.0
    } else {
        now.position
    }
}

/// Hover, press, and a page that comes in.
pub const TOUCH: Duration = Duration::from_millis(120);
/// Menus and popovers. The web takes 100 ms, of which a person sees hardly any.
pub const POP: Duration = Duration::from_millis(150);
/// A dialog that comes in, and one that goes. The library counts these by the
/// clock, and most of the way is over long before the end.
pub const ASK_IN: Duration = Duration::from_millis(280);
pub const ASK_OUT: Duration = Duration::from_millis(170);
/// How far a dialog rises as it comes in.
pub const ASK_WAY: f32 = 16.0;

const SOFT: [f32; 4] = [0.3, 0.3, 0.2, 1.0];

/// It starts softly, so that a slow first frame takes nothing away that the eye
/// would see, and it settles softly.
pub fn ask_ease() -> gpui_base::motion::Easing {
    let [x1, y1, x2, y2] = SOFT;
    gpui_base::motion::Easing::cubic_bezier(x1, y1, x2, y2).unwrap_or_default()
}

/// How far a menu slides as it comes in.
const SLIDE: f32 = 8.0;
/// `--ease-snappy` of the web app.
fn snappy(at: f32) -> f32 {
    gpui_base::animation::cubic_bezier(0.22, 1.0, 0.36, 1.0)(at)
}

/// A color answers at once. What comes and goes starts softly, or it would be
/// there after two frames.
fn fade_policy(duration: Duration) -> Transition {
    let [x1, y1, x2, y2] = SOFT;
    let soft = gpui_base::animation::cubic_bezier(x1, y1, x2, y2);
    Transition::new(duration)
        .ease(move |at| {
            if duration > TOUCH {
                soft(at)
            } else {
                snappy(at)
            }
        })
        .reduced_motion(ReducedMotion::Continue)
}

/// How visible something is, from 0 to 1, while it comes and goes.
pub fn fade(
    id: impl Into<ElementId>,
    shown: bool,
    duration: Duration,
    window: &mut Window,
    cx: &mut App,
) -> f32 {
    let target = if shown { 1.0 } else { 0.0 };
    let share: f32 = transition(id.into(), target, fade_policy(duration), window, cx);
    #[cfg(feature = "screenshots")]
    if (share - target).abs() > f32::EPSILON {
        crate::moving::waits(window);
    }
    share
}

/// How far something still has to go, or nothing when nothing may move.
pub fn distance(full: f32, shown: f32, cx: &App) -> f32 {
    if cx.reduce_motion() {
        0.0
    } else {
        full * (1.0 - shown)
    }
}

/// The side of a menu that its button is at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Above,
    Below,
    Left,
    Right,
}

thread_local! {
    static HERE: Cell<f32> = const { Cell::new(1.0) };
}

/// Builds what comes and goes. Its shadow lies under all of it, so it follows
/// the fade, or a card that is half there would look grey.
pub fn with_shown<T>(shown: f32, build: impl FnOnce() -> T) -> T {
    let before = HERE.replace(shown);
    let built = build();
    HERE.set(before);
    built
}

/// How much of the menu around it shows.
pub fn here() -> f32 {
    HERE.get()
}

/// A menu that is `shown` from 0 to 1, a little nearer to its button until it
/// is there.
pub fn pop(content: impl gpui::IntoElement, shown: f32, button: Side, cx: &App) -> Div {
    let off = px(distance(SLIDE, shown, cx));
    let frame = div().relative().opacity(shown).child(content);
    match button {
        Side::Above => frame.top(-off),
        Side::Below => frame.top(off),
        Side::Left => frame.left(-off),
        Side::Right => frame.left(off),
    }
}
