//! The first moment of the app. The mark of Lanjut comes in while the files
//! are read, and then goes to its place in the sidebar as the first page shows
//! behind it. When the app cannot start, this window says why.

use std::path::PathBuf;
use std::sync::Arc;

use gpui::{
    AnyElement, App, AppContext as _, Bounds, Context, Entity, Global, Image, ImageFormat,
    InteractiveElement as _, IntoElement, ParentElement as _, Pixels, Render, Size, Styled as _,
    Window, canvas, deferred, div, img, prelude::FluentBuilder as _, px,
};
use gpui_component::{ActiveTheme as _, h_flex, v_flex};
use lanjut_core::store::Store;

use crate::copy::window as text;
use crate::motion;
use crate::moving::{Moving, ask_frame};
use crate::theme::{self, Choice};
use crate::ui::{self, Look};
use crate::workspace::Workspace;
use crate::{placement, titlebar};

static LOGO: &[u8] = include_bytes!("../../../../web/public/favicon.svg");
/// How large the mark is before it comes in, and when it is there.
const SMALL: f32 = 72.0;
const LARGE: f32 = 96.0;
/// The splash is over the menus, and the tours, of the page behind it.
const OVER_ALL: usize = titlebar::ON_TOP + 1;

pub fn logo() -> Arc<Image> {
    Arc::new(Image::from_bytes(ImageFormat::Svg, LOGO.to_vec()))
}

/// Where the mark lies in the sidebar, and whether it is still on its way.
#[derive(Default)]
struct Home {
    bounds: Option<Bounds<Pixels>>,
    away: bool,
}

impl Global for Home {}

/// The mark in the sidebar. Its place stays empty until the splash is over.
pub fn home(mark: impl IntoElement, cx: &App) -> impl IntoElement {
    let away = cx.try_global::<Home>().is_some_and(|home| home.away);
    let place = canvas(
        |bounds, _, cx: &mut App| cx.default_global::<Home>().bounds = Some(bounds),
        |_, (), _, _| {},
    );
    div()
        .relative()
        .flex_none()
        .when(away, |this| {
            this.opacity(0.0).child(place.absolute().size_full())
        })
        .child(mark)
}

enum Phase {
    /// The files are being read. With a store they are, and the mark still
    /// comes in.
    Loading(Option<Store>),
    Failed(String),
    /// The mark goes to its place over the first page.
    Leaving(Entity<Workspace>),
    Over(Entity<Workspace>),
}

pub struct Splash {
    folder: Option<PathBuf>,
    logo: Arc<Image>,
    phase: Phase,
    come: Moving,
    go: Moving,
    /// The person pressed a key or a button, and does not want to wait.
    hurry: bool,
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
        cx.default_global::<Home>().away = !cx.reduce_motion();
        let mut splash = Self {
            folder,
            logo: logo(),
            phase: Phase::Loading(None),
            come: Moving::new(0.0, motion::ENTRANCE, 0.02),
            go: Moving::new(0.0, motion::PAPER, 0.001),
            hurry: false,
        };
        splash.come.to(1.0);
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
            // The library asks for them again in a moment, and then says what
            // it could not read.
            store.load().ok();
            store
        });
        cx.spawn_in(window, async move |this, cx| {
            let store = read.await;
            this.update(cx, |this, cx| {
                this.phase = Phase::Loading(Some(store));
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

    /// Builds the first page. The mark rests now, so nobody sees that this
    /// frame takes longer.
    fn start(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Phase::Loading(store) = &mut self.phase else {
            return;
        };
        let Some(store) = store.take() else { return };
        let workspace = cx.new(|cx| Workspace::new(store, window, cx));
        workspace.update(cx, |workspace, cx| {
            Workspace::watch_windows(window, cx);
            workspace.remember_place(window, cx);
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

    /// Moves the mark on by one frame.
    fn step(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let now = cx.background_executor().now();
        if self.hurry || cx.reduce_motion() {
            self.come.finish();
        }
        self.come.step(now);
        let rests = self.come.rests();
        match &self.phase {
            Phase::Loading(store) => {
                if rests && store.is_some() {
                    cx.defer_in(window, Self::start);
                }
            }
            Phase::Leaving(workspace) => {
                // The first frame of the page is behind the splash. Then the
                // place of the mark is known.
                if self.go.target() > 0.0 {
                    self.go.step(now);
                }
                self.go.to(1.0);
                if self.hurry {
                    self.go.finish();
                }
                if self.go.rests() {
                    self.phase = Phase::Over(workspace.clone());
                    cx.default_global::<Home>().away = false;
                }
                // The place of the mark in the sidebar is drawn once more.
                return ask_frame(window);
            }
            Phase::Failed(_) | Phase::Over(_) => {}
        }
        if !rests {
            ask_frame(window);
        }
    }

    /// The mark, in the middle of the window or on its way to the sidebar.
    fn mark(&self, room: Size<Pixels>, cx: &App) -> impl IntoElement {
        let (come, go) = (self.come.value(), self.go.value());
        let mix = |from: f32, to: f32, share: f32| (to - from).mul_add(share, from);
        let large = mix(SMALL, LARGE, come);
        let middle = |room: Pixels| (f32::from(room) - large) / 2.0;
        let (mut left, mut top, mut size) = (middle(room.width), middle(room.height), large);
        let mut shown = (come * 1.6).clamp(0.0, 1.0);
        let home = cx.try_global::<Home>().and_then(|home| home.bounds);
        match home.filter(|_| go > 0.0 && !cx.reduce_motion()) {
            Some(home) => {
                left = mix(left, home.left().into(), go);
                top = mix(top, home.top().into(), go);
                size = mix(size, home.size.width.into(), go);
            }
            // A narrow window has no sidebar for it to go to.
            None => shown *= (1.0 - go).clamp(0.0, 1.0),
        }
        img(self.logo.clone())
            .absolute()
            .left(px(left))
            .top(px(top))
            .size(px(size))
            .opacity(shown)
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
                    .child(ui::brand(text::FAILED, 20.0))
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
                .child(titlebar::layer(true, window, cx));
        }
        let mark = self.mark(window.viewport_size(), cx);
        let whole = whole
            .capture_any_mouse_down(cx.listener(|this, _, _, cx| this.hurry(cx)))
            .capture_key_down(cx.listener(|this, _, _, cx| this.hurry(cx)));
        let Phase::Leaving(workspace) = &self.phase else {
            return whole.child(mark).child(titlebar::layer(true, window, cx));
        };
        // The page is there before the mark, and answers at once.
        let veil = (1.0 - self.go.value() * 1.5).clamp(0.0, 1.0);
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
            .child(mark);
        whole
            .child(workspace.clone())
            .child(deferred(splash).with_priority(OVER_ALL))
    }
}

/// Shows the window as soon as the splash is drawn.
pub fn reveal(place: Option<placement::Place>, window: &mut Window, cx: &App) {
    placement::reveal(place.is_some_and(|place| place.maximized), window, cx);
}
