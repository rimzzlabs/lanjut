//! The first moment of the app. The mark, the name, and the tagline of Lanjut
//! come in while the files are read. As soon as they are, the three go to their
//! places in the sidebar from where they are then, and the first page builds
//! itself around them. When the app cannot start, this window says why.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use gpui::{
    AnyElement, App, AppContext as _, Bounds, Context, Div, Entity, Global, Image, ImageFormat,
    InteractiveElement as _, IntoElement, ParentElement as _, Pixels, Render, Styled as _,
    Subscription, Window, canvas, deferred, div, img, prelude::FluentBuilder as _, px,
};
use gpui_component::{ActiveTheme as _, h_flex, v_flex};
use lanjut_core::store::Store;
use lanjut_core::store::changes::Changes;

use crate::copy::window as text;
use crate::motion;
use crate::moving::{Clock, ask_frame};
use crate::old_lanjut::{self, Move};
use crate::theme::{self, Choice};
use crate::ui::{self, Look};
use crate::workspace::Workspace;
use crate::{placement, titlebar};

mod stage;

use self::stage::{Parts, Time};

static LOGO: &[u8] = include_bytes!("../../../../web/public/favicon.svg");
/// The mark over the reason why the app cannot start.
const LARGE: f32 = 96.0;
/// The splash is over the menus, and the tours, of the page behind it.
const OVER_ALL: usize = titlebar::ON_TOP + 1;

pub fn logo() -> Arc<Image> {
    Arc::new(Image::from_bytes(ImageFormat::Svg, LOGO.to_vec()))
}

/// The parts of the splash that have a place in the sidebar.
#[derive(Clone, Copy, Debug)]
pub enum Part {
    Mark,
    Name,
    Tagline,
}

/// Where the parts lie in the sidebar.
#[derive(Clone, Copy, Debug, Default)]
struct Homes {
    mark: Option<Bounds<Pixels>>,
    name: Option<Bounds<Pixels>>,
    tagline: Option<Bounds<Pixels>>,
}

#[derive(Default)]
struct Home {
    homes: Homes,
    /// The parts are still on their way, so their places stay empty.
    away: bool,
    /// How long the first page has been building itself.
    arriving: Option<Duration>,
}

impl Global for Home {}

/// A part in the sidebar. Its place stays empty until the splash is over.
pub fn home(part: Part, content: impl IntoElement, cx: &App) -> Div {
    let away = cx.try_global::<Home>().is_some_and(|home| home.away);
    let place = canvas(
        move |bounds, _, cx: &mut App| {
            let homes = &mut cx.default_global::<Home>().homes;
            let home = match part {
                Part::Mark => &mut homes.mark,
                Part::Name => &mut homes.name,
                Part::Tagline => &mut homes.tagline,
            };
            *home = Some(bounds);
        },
        |_, (), _, _| {},
    );
    div()
        .relative()
        .when(away, |this| {
            this.opacity(0.0)
                .child(place.absolute().top_0().left_0().size_full())
        })
        .child(content)
}

/// Whether the first page still builds itself.
pub fn is_arriving(cx: &App) -> bool {
    cx.try_global::<Home>()
        .is_some_and(|home| home.arriving.is_some())
}

/// How far a part of the first page rises as it comes in.
const RISE: f32 = 12.0;
/// Between two parts of the first page. Shorter than the beat of the mark,
/// because the person waits for the last part.
const STEP: Duration = Duration::from_millis(15);
/// The parts after this one come in together with it.
const LAST: u32 = 10;

/// How much of a part of the first page is in, when the page has been building
/// itself for `passed`.
fn risen(passed: Duration, order: u32) -> f32 {
    motion::at(motion::PAGE, passed.saturating_sub(STEP * order.min(LAST)))
}

/// A part of the first page, which comes in as the splash goes. `order` is its
/// place in the row of those that do. After that it is only itself.
pub fn rise<E: gpui::Styled>(part: E, order: usize, cx: &App) -> E {
    let arriving = cx.try_global::<Home>().and_then(|home| home.arriving);
    let Some(passed) = arriving else { return part };
    let share = risen(passed, u32::try_from(order).unwrap_or(LAST));
    let off = motion::distance(RISE, share, cx).round();
    part.relative().top(px(off)).opacity(share)
}

enum Phase {
    /// The files are being read. With a store they are, and the mark still
    /// comes in.
    Loading(Option<Box<(Store, Changes, Move)>>),
    Failed(String),
    /// The mark goes to its place over the first page.
    Leaving(Entity<Workspace>),
    Over(Entity<Workspace>),
}

/// When the splash may go, for a library that is ready at once.
#[derive(Clone, Copy, Debug)]
struct Pace {
    /// The frame that a person can see. The ones before it are only for the
    /// system, and the clock waits for this one.
    first: u32,
    /// The system still opens the window, and the mark waits for that.
    opens: Duration,
    /// How long the splash is there before it goes to the sidebar.
    stays: Duration,
}

impl Pace {
    /// The mark comes in with the first frame, and goes as soon as it can.
    const SHORT: Self = Self {
        first: 1,
        opens: Duration::ZERO,
        stays: Duration::ZERO,
    };
    /// The mark, the name, and the tagline come in completely and stay for a
    /// moment. With the way to the sidebar this is 1.2 seconds. GNOME zooms a
    /// new window in, and after 100 ms it is almost at its size.
    const CALM: Self = Self {
        first: 3,
        opens: Duration::from_millis(100),
        stays: Duration::from_millis(950),
    };
    /// The pace of this system. This is the only place that chooses it.
    const HERE: Self = if cfg!(target_os = "linux") {
        Self::CALM
    } else {
        Self::SHORT
    };
}

/// The time on the clock of the wall since a person can see the window. A slow
/// computer draws few frames, and it must not wait longer for that.
#[derive(Clone, Copy, Debug, Default)]
struct Shown {
    frames: u32,
    since: Option<Instant>,
}

impl Shown {
    fn tick(&mut self, now: Instant, pace: Pace) {
        self.frames = self.frames.saturating_add(1);
        if self.frames >= pace.first {
            self.since.get_or_insert(now);
        }
    }

    /// Whether the window is there for `least` already.
    fn is_past(self, least: Duration, now: Instant) -> bool {
        self.beyond(least, now).is_some()
    }

    /// How long it is there after `least`.
    fn beyond(self, least: Duration, now: Instant) -> Option<Duration> {
        (now - self.since?).checked_sub(least)
    }
}

/// A time after which every part is where it belongs.
const LONG: Duration = Duration::from_secs(60);

pub struct Splash {
    folder: Option<PathBuf>,
    logo: Arc<Image>,
    phase: Phase,
    parts: Parts,
    time: Time,
    shown: Shown,
    come: Clock,
    go: Clock,
    /// The person pressed a key or a button, and does not want to wait.
    hurry: bool,
    /// What came from the older app. The first page tells it.
    moved: Move,
    /// Nothing in the splash has the focus, so it hears the keys from here.
    _keys: Subscription,
}

/// What a start needs, or why it cannot go on.
pub fn open(folder: Option<&PathBuf>) -> Result<Store, String> {
    let folder = folder.ok_or("Windows gave no folder for the data")?;
    Store::open(folder).map_err(|error| format!("{}: {error}", folder.display()))
}

impl Splash {
    pub fn new(
        folder: Option<PathBuf>,
        opened: Result<Store, String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let settings = opened.as_ref().map(Store::settings).unwrap_or_default();
        let saved = |key: &str| settings.get(key).and_then(|value| value.as_str());
        let choice = saved(theme::SETTING).map_or_else(Choice::default, Choice::parse);
        let moves =
            saved(motion::SETTING).map_or_else(motion::Choice::default, motion::Choice::parse);
        theme::apply(choice, window, cx);
        motion::apply(moves, cx);
        let home = Home {
            away: !cx.reduce_motion(),
            ..Home::default()
        };
        cx.set_global(home);
        let mut splash = Self {
            folder,
            logo: logo(),
            phase: Phase::Loading(None),
            parts: Parts::new(),
            time: Time::default(),
            shown: Shown::default(),
            come: Clock::default(),
            go: Clock::default(),
            hurry: false,
            moved: Move::None,
            // GPUI presses and releases Alt itself on Windows, to bring the new
            // window to the front. No lone modifier is a wish to go on.
            _keys: cx.observe_keystrokes(|this, event, _, cx| {
                if !event.keystroke.is_modifier_key() {
                    this.hurry(cx);
                }
            }),
        };
        splash.read(opened, window, cx);
        splash
    }

    /// Reads the files away from the window, so that the mark never stops.
    fn read(&mut self, opened: Result<Store, String>, window: &Window, cx: &mut Context<Self>) {
        let store = match opened {
            Ok(store) => store,
            Err(error) => {
                self.phase = Phase::Failed(error);
                return cx.notify();
            }
        };
        self.phase = Phase::Loading(None);
        let read = cx.background_executor().spawn(async move {
            // The documents of the older app are there before the first look.
            let moved = old_lanjut::bring(&store);
            // The splash stays until both are done, so they go side by side.
            // The library loads again after them, and then says what it could
            // not read. So no change of another window falls between the two.
            let changes = std::thread::scope(|scope| {
                scope.spawn(|| store.load().ok());
                Changes::new(&store)
            });
            (store, changes, moved)
        });
        cx.spawn_in(window, async move |this, cx| {
            let read = read.await;
            this.update(cx, |this, cx| {
                this.phase = Phase::Loading(Some(Box::new(read)));
                cx.notify();
            })
            .ok();
        })
        .detach();
        cx.notify();
    }

    fn try_again(&mut self, window: &Window, cx: &mut Context<Self>) {
        let opened = open(self.folder.as_ref());
        self.read(opened, window, cx);
    }

    /// Builds the first page. This frame takes longer. The clock leaves that
    /// time out, so the mark waits for a moment and does not jump.
    fn start(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Phase::Loading(read) = &mut self.phase else {
            return;
        };
        let Some((store, changes, moved)) = read.take().map(|read| *read) else {
            return;
        };
        self.moved = moved;
        let workspace = cx.new(|cx| Workspace::with_changes(store, changes, window, cx));
        workspace.update(cx, |workspace, cx| {
            Workspace::watch_windows(window, cx);
            workspace.remember_place(window, cx);
            Workspace::listen_for_size(window, cx);
            #[cfg(target_os = "macos")]
            Workspace::follow_menu_bar(window, cx);
            #[cfg(not(target_os = "macos"))]
            Workspace::remember_window(window, cx);
        });
        self.phase = Phase::Leaving(workspace);
        cx.notify();
    }

    fn hurry(&mut self, cx: &mut Context<Self>) {
        if !matches!(self.phase, Phase::Over(_)) {
            self.hurry = true;
            cx.notify();
        }
    }

    pub const fn is_over(&self) -> bool {
        matches!(self.phase, Phase::Over(_))
    }

    /// Moves the splash on by one frame.
    fn step(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let now = cx.background_executor().now();
        let waits = !self.hurry && !cx.reduce_motion();
        self.shown.tick(now, Pace::HERE);
        if !waits {
            self.time.here = LONG;
        } else if let Some(passed) = self.shown.beyond(Pace::HERE.opens, now) {
            self.come.tick(now);
            // With a fixed time to stay, all parts have to be there in time.
            if matches!(self.phase, Phase::Loading(_)) && !Pace::HERE.stays.is_zero() {
                self.come.reach(passed);
            }
            self.time.here = self.time.arrived(self.come.passed());
        }
        match &self.phase {
            Phase::Loading(read) => {
                let may_go = !waits || self.shown.is_past(Pace::HERE.stays, now);
                if read.is_some() && may_go {
                    cx.defer_in(window, Self::start);
                }
            }
            Phase::Leaving(workspace) => {
                // The first frame of the page is behind the splash. Then the
                // places of the parts are known.
                let first = self.time.leaving.is_none();
                let leaving = if self.hurry && !first {
                    LONG
                } else {
                    self.go.tick(now)
                };
                self.time.leaving = Some(leaving);
                let still = cx.reduce_motion();
                let is_over = self.time.is_over() && (still || risen(leaving, LAST) >= 1.0);
                let home = cx.default_global::<Home>();
                home.arriving = (!is_over && !still).then_some(leaving);
                if is_over {
                    self.phase = Phase::Over(workspace.clone());
                    cx.default_global::<Home>().away = false;
                    let moved = std::mem::take(&mut self.moved);
                    window.defer(cx, move |window, cx| old_lanjut::tell(&moved, window, cx));
                }
            }
            Phase::Failed(_) | Phase::Over(_) => return,
        }
        // The light goes on for as long as the start takes. The places in the
        // sidebar are drawn once more when it is over.
        ask_frame(window);
    }

    fn failure(&self, reason: &str, cx: &mut Context<Self>) -> AnyElement {
        v_flex()
            .size_full()
            .items_center()
            .justify_center()
            .p(px(24.0))
            .gap(px(16.0))
            .child(img(self.logo.clone()).size(px(LARGE)))
            .child(
                v_flex()
                    .max_w(px(480.0))
                    .items_center()
                    .text_center()
                    .gap(px(8.0))
                    .child(ui::title(text::FAILED, 20.0))
                    .child(ui::muted(text::FAILED_HINT, 14.0, cx))
                    .child(ui::muted(reason.to_owned(), 12.0, cx)),
            )
            .child(
                h_flex()
                    .gap(px(8.0))
                    .child(
                        ui::button("splash-close", Look::Outline, cx)
                            .child(ui::content().child(text::CLOSE_APP))
                            .on_click(|_, window, _| window.remove_window()),
                    )
                    .child(
                        ui::button("splash-again", Look::Primary, cx)
                            .child(ui::content().child(text::TRY_AGAIN))
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.try_again(window, cx);
                            })),
                    ),
            )
            .into_any_element()
    }
}

impl Render for Splash {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.step(window, cx);
        if matches!(self.phase, Phase::Loading(_)) {
            theme::step(window, cx);
        }
        let whole = div().relative().size_full();
        if let Phase::Over(workspace) = &self.phase {
            return whole.child(workspace.clone());
        }
        let whole = whole
            .bg(cx.theme().background)
            .text_color(cx.theme().foreground);
        if let Phase::Failed(reason) = &self.phase {
            return whole
                .child(self.failure(reason, cx))
                .child(titlebar::layer(None, window, cx));
        }
        let homes = cx.default_global::<Home>().homes;
        let stage = stage::draw(&self.parts, self.time, homes, window, cx);
        let whole = whole.capture_any_mouse_down(cx.listener(|this, _, _, cx| this.hurry(cx)));
        let Phase::Leaving(workspace) = &self.phase else {
            return whole.child(stage).child(titlebar::layer(None, window, cx));
        };
        // The page is there before the mark, and answers at once.
        let veil = (1.0 - self.time.go() * 1.6).clamp(0.0, 1.0);
        let splash = div()
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .child(
                div()
                    .absolute()
                    .size_full()
                    .bg(cx.theme().background)
                    .opacity(veil),
            )
            .child(stage);
        whole
            .child(workspace.clone())
            .child(deferred(splash).with_priority(OVER_ALL))
    }
}

/// Shows the window as soon as the splash is drawn.
pub fn reveal(place: Option<placement::Place>, window: &mut Window, cx: &App) {
    placement::reveal(place.is_some_and(|place| place.maximized), window, cx);
}

#[cfg(test)]
mod tests {
    use super::*;

    const FRAME: Duration = Duration::from_micros(16_667);

    /// How long the splash leaves, when the files were read after `read`.
    fn leaves_in(read: Duration) -> Duration {
        let mut time = Time::default();
        for frame in 0..200 {
            let leaving = FRAME * frame;
            time.here = time.arrived(read + leaving);
            time.leaving = Some(leaving);
            if time.is_over() && risen(leaving, LAST) >= 1.0 {
                return leaving;
            }
        }
        panic!("the splash never ends");
    }

    #[test]
    fn a_library_that_is_ready_at_once_waits_half_a_second_at_most() {
        for read in [0, 20, 100, 300, 800, 5000] {
            let leaves = leaves_in(Duration::from_millis(read));
            assert!(leaves < Duration::from_millis(540), "{read}: {leaves:?}");
        }
    }

    /// Frame by frame: when the mark moves for the first time, and when the
    /// splash goes, both since the first frame.
    fn start(pace: Pace, frame: Duration, read: Duration) -> (Duration, Duration) {
        let (began, mut shown) = (Instant::now(), Shown::default());
        let mut moves = None;
        for number in 0..2000 {
            let passed = frame * number;
            let now = began + passed;
            shown.tick(now, pace);
            if shown.is_past(pace.opens, now) {
                moves.get_or_insert(passed);
            }
            if passed >= read && shown.is_past(pace.stays, now) {
                return (moves.unwrap(), passed);
            }
        }
        panic!("the splash never goes");
    }

    #[test]
    fn windows_and_macos_do_not_wait_for_the_splash() {
        for read in [0, 20, 100, 800] {
            let read = FRAME * read;
            assert_eq!(start(Pace::SHORT, FRAME, read), (Duration::ZERO, read));
        }
    }

    #[test]
    fn a_calm_splash_is_there_for_a_moment_and_a_slow_start_does_not_wait_longer() {
        let pace = Pace::CALM;
        let seen = FRAME * (pace.first - 1);
        let (moves, goes) = start(pace, FRAME, Duration::ZERO);
        assert!(moves >= seen + pace.opens && moves <= seen + pace.opens + FRAME);
        assert!(goes >= seen + pace.stays && goes <= seen + pace.stays + FRAME);
        // All parts are in their places before they go.
        let (rest, last) = (goes - moves, motion::BEAT * 14);
        assert!(motion::at(motion::PAGE, rest - last) > 0.99);
        // The mark is at its place in the sidebar, and the whole was 1.2 seconds.
        let way = (0..).map(|n| FRAME * n);
        let way = way
            .clone()
            .find(|way| motion::at(motion::PAPER, *way) > 0.98);
        let whole = goes - seen + way.unwrap();
        assert!(whole.as_millis().abs_diff(1200) < 60, "{whole:?}");

        let read = Duration::from_secs(3);
        assert!(start(pace, FRAME, read).1 < read + FRAME);
        // Seven frames in a second.
        let slow = Duration::from_millis(133);
        assert!(start(pace, slow, Duration::ZERO).1 < slow * pace.first + pace.stays);
    }

    #[test]
    fn the_parts_of_the_page_come_in_their_order() {
        let passed = Duration::from_millis(200);
        let shares: Vec<_> = (0..=LAST).map(|order| risen(passed, order)).collect();
        assert!(
            shares.windows(2).all(|pair| pair[0] > pair[1]),
            "{shares:?}"
        );
        // The cards far below do not wait for all that come before them.
        assert!((risen(passed, LAST) - risen(passed, LAST + 50)).abs() < f32::EPSILON);
    }
}
