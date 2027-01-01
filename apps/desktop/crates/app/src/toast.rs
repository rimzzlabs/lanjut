//! The short messages in the corner, as the web app shows them with `sonner`:
//! they rise from below, lie behind each other, and spread out under the
//! pointer, where their time stands still.
//!
//! `toast::show(toast::success(text), window, cx)`

mod draw;
mod pile;

use std::any::TypeId;
use std::rc::Rc;
use std::time::{Duration, Instant};

use gpui::{
    AnyElement, App, AppContext as _, Bounds, Context, Entity, FocusHandle, Global,
    IntoElement as _, ParentElement as _, Pixels, Point, SharedString, Styled as _, Task,
    WeakFocusHandle, Window, canvas, deferred, div, point, px, size,
};

use crate::motion::PAPER;
use crate::moving::{self, Moving};
use crate::word::Word;
use pile::{Card, GAP, LASTS, Pile, WIDTH, pulled};

/// From the edges of the window.
const EDGE: f32 = 24.0;
/// The ring of an undo is drawn anew after this, which moves its end by less
/// than half a pixel.
const TICK: Duration = Duration::from_millis(50);

type Act = Rc<dyn Fn(&mut Window, &mut App)>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Plain,
    Success,
    Info,
    Warning,
    Error,
    Loading,
    /// It counts the seconds in which the person can still change their mind.
    Undo,
}

struct Action {
    label: Word,
    act: Act,
}

/// A message, before it shows.
pub struct Toast {
    kind: Kind,
    text: SharedString,
    title: Option<SharedString>,
    name: Option<TypeId>,
    lasts: Option<Duration>,
    action: Option<Action>,
}

fn new(kind: Kind, text: impl Into<SharedString>) -> Toast {
    Toast {
        kind,
        text: text.into(),
        title: None,
        name: None,
        lasts: (kind != Kind::Loading).then_some(LASTS),
        action: None,
    }
}

pub fn plain(text: impl Into<SharedString>) -> Toast {
    new(Kind::Plain, text)
}

pub fn success(text: impl Into<SharedString>) -> Toast {
    new(Kind::Success, text)
}

pub fn info(text: impl Into<SharedString>) -> Toast {
    new(Kind::Info, text)
}

pub fn warning(text: impl Into<SharedString>) -> Toast {
    new(Kind::Warning, text)
}

pub fn error(text: impl Into<SharedString>) -> Toast {
    new(Kind::Error, text)
}

/// Something that goes on. It stays until a toast with the same id comes.
pub fn loading(text: impl Into<SharedString>) -> Toast {
    new(Kind::Loading, text)
}

/// Something that was deleted, with a ring for the time of its undo.
pub fn undo(text: impl Into<SharedString>, lasts: Duration) -> Toast {
    new(Kind::Undo, text).timeout(Some(lasts))
}

impl Toast {
    /// A line over the text, which is then the longer explanation.
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Only one toast with this id shows. A new one takes its place.
    pub fn id<T: 'static>(mut self) -> Self {
        self.name = Some(TypeId::of::<T>());
        self
    }

    /// How long it shows. With nothing, it stays until the person closes it.
    pub const fn timeout(mut self, lasts: Option<Duration>) -> Self {
        self.lasts = lasts;
        self
    }

    /// The button at its end. A press also takes the toast away.
    pub fn action(mut self, label: Word, act: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.action = Some(Action {
            label,
            act: Rc::new(act),
        });
        self
    }

    /// What a screen reader says.
    fn spoken(&self) -> SharedString {
        match &self.title {
            Some(title) => format!("{title}. {}", self.text).into(),
            None => self.text.clone(),
        }
    }

    const fn can_close(&self) -> bool {
        self.lasts.is_none() && !matches!(self.kind, Kind::Loading)
    }
}

/// A toast that shows, with the focus of its button.
struct Note {
    toast: Toast,
    focus: FocusHandle,
    close: FocusHandle,
}

/// The pointer holds a toast.
struct Pull {
    key: u64,
    from: Point<Pixels>,
    since: Instant,
}

struct Toaster {
    pile: Pile<Note>,
    focus: FocusHandle,
    /// What had the focus before a toast took it.
    before: Option<WeakFocusHandle>,
    pull: Option<Pull>,
    /// The pointer is not in the window.
    is_away: bool,
    /// The system had the pointer in the window at its last move.
    was_in: bool,
    /// The time runs also while nobody can see the window.
    unseen: bool,
    spread: bool,
    /// How far the lowest toast is from the foot of the window.
    floor: Moving,
    timer: Option<Task<()>>,
}

struct Shown(Entity<Toaster>);

impl Global for Shown {}

/// The parts of the page that a toast must not cover.
#[derive(Default)]
struct Kept {
    drawn: Vec<Bounds<Pixels>>,
    before: Vec<Bounds<Pixels>>,
}

impl Global for Kept {}

/// Whether the system has the pointer in the window. On Windows, GPUI sends no
/// `MouseExitEvent` for a pointer that leaves, and only ends this hover. The
/// other systems send the event, and there this call can mean something else.
fn has_pointer(window: &Window) -> bool {
    !cfg!(target_os = "windows") || window.is_window_hovered()
}

fn toaster(cx: &mut App) -> Entity<Toaster> {
    if let Some(shown) = cx.try_global::<Shown>() {
        return shown.0.clone();
    }
    let toaster = cx.new(|cx| Toaster {
        pile: Pile::default(),
        focus: cx.focus_handle(),
        before: None,
        pull: None,
        is_away: true,
        was_in: false,
        unseen: false,
        spread: false,
        floor: Moving::new(EDGE, PAPER, 0.1),
        timer: None,
    });
    cx.set_global(Shown(toaster.clone()));
    toaster
}

pub fn init(cx: &mut App) {
    // As `sonner` has it, wherever the keyboard is.
    cx.observe_keystrokes(|event, window, cx| {
        let modifiers = event.keystroke.modifiers;
        if event.keystroke.key == "t" && modifiers == gpui::Modifiers::alt() {
            reach(window, cx);
        }
    })
    .detach();
}

pub fn show(toast: Toast, window: &mut Window, cx: &mut App) {
    toaster(cx).update(cx, |this, cx| {
        let now = cx.background_executor().now();
        let (name, lasts) = (toast.name, toast.lasts);
        let note = Note {
            toast,
            focus: cx.focus_handle().tab_stop(true),
            close: cx.focus_handle().tab_stop(true),
        };
        this.pile.add(note, name, lasts, now);
    });
    // With no toast on screen, nothing here is drawn that could be told.
    window.refresh();
}

/// Goes into an element that is `relative`, which the toasts then stand over
/// and do not cover.
pub fn keep_clear() -> impl gpui::IntoElement {
    canvas(
        |bounds, window, cx| {
            let kept = cx.default_global::<Kept>();
            kept.drawn.push(bounds);
            // The toasts of this frame stand over the place of the last one.
            if !kept.before.contains(&bounds) && check::count(cx) > 0 {
                window.defer(cx, |window, _| window.refresh());
            }
        },
        |_, (), _, _| {},
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

/// The toasts over the whole window. `covered`: something modal lies over the
/// page, so nothing of the page has to stay clear.
pub fn layer(covered: bool, window: &Window, cx: &mut App) -> AnyElement {
    let kept = cx.default_global::<Kept>();
    kept.before = std::mem::take(&mut kept.drawn);
    let kept = kept.before.clone();
    let toaster = toaster(cx);
    let is_empty = toaster.update(cx, |this, _| {
        let page = crate::visible::area(window);
        let left = page.right() - px(EDGE + WIDTH);
        let over = kept.iter().filter(|part| !covered && part.right() > left);
        let over = over.map(|part| f32::from(page.bottom() - part.top()) + GAP);
        this.floor.to(over.fold(EDGE, f32::max).round());
        if this.pile.cards.is_empty() {
            this.floor.finish();
        }
        this.pile.cards.is_empty()
    });
    if is_empty {
        return div().into_any_element();
    }
    deferred(div().absolute().top_0().left_0().size_full().child(toaster))
        .with_priority(gpui_base::TOP_PRIORITY)
        .into_any_element()
}

/// Puts the keyboard on the newest toast.
fn reach(window: &mut Window, cx: &mut App) {
    toaster(cx).update(cx, |this, cx| {
        let Some(card) = this.pile.staying().next() else {
            return;
        };
        let focus = if card.note.toast.action.is_some() {
            card.note.focus.clone()
        } else if card.note.toast.can_close() {
            card.note.close.clone()
        } else {
            this.focus.clone()
        };
        this.note_focus(window, cx);
        focus.focus(window, cx);
        cx.notify();
    });
}

impl Toaster {
    fn note_focus(&mut self, window: &Window, cx: &App) {
        if !self.focus.contains_focused(window, cx) {
            self.before = window.focused(cx).map(|focus| focus.downgrade());
        }
    }

    /// The keyboard goes back to where it was.
    fn give_back(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        match self.before.take().and_then(|before| before.upgrade()) {
            Some(before) => before.focus(window, cx),
            None => window.blur(cx),
        }
        cx.notify();
    }

    fn close(&mut self, key: u64, window: &mut Window, cx: &mut Context<Self>) {
        let had_focus = self.focus.contains_focused(window, cx);
        self.pile.leave(key, self.spread, cx.reduce_motion());
        if had_focus {
            self.give_back(window, cx);
        }
        cx.notify();
    }

    /// The part of the window where the pointer holds the time.
    fn region(&self, window: &Window) -> Bounds<Pixels> {
        let page = crate::visible::area(window);
        let high = px(self.pile.room());
        let foot = page.bottom() - px(self.floor.target());
        let left = page.right() - px(EDGE + WIDTH);
        Bounds::new(point(left, foot - high), size(px(WIDTH), high))
    }

    fn is_over(&self, window: &Window) -> bool {
        let has_left = self.is_away || (self.was_in && !has_pointer(window));
        !has_left && self.region(window).contains(&window.mouse_position())
    }

    fn press(&mut self, key: u64, at: Point<Pixels>, cx: &Context<Self>) {
        let still_goes_on = |card: &mut Card<Note>| card.note.toast.kind == Kind::Loading;
        if self.pile.card(key).is_none_or(still_goes_on) {
            return;
        }
        self.pull = Some(Pull {
            key,
            from: at,
            since: cx.background_executor().now(),
        });
    }

    fn moved(&mut self, at: Point<Pixels>, window: &Window, cx: &mut Context<Self>) {
        self.is_away = false;
        self.was_in = has_pointer(window);
        if let Some(pull) = &self.pull {
            let way = at - pull.from;
            let (x, y) = pulled(way.x.into(), way.y.into());
            if let Some(card) = self.pile.card(pull.key).filter(|card| !card.leaves) {
                card.way.pull(x, y);
            }
            cx.notify();
        } else if self.is_over(window) != self.spread {
            cx.notify();
        }
    }

    fn let_go(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(pull) = self.pull.take() else {
            return;
        };
        let time = cx.background_executor().now() - pull.since;
        let had_focus = self.focus.contains_focused(window, cx);
        let left = self.pile.let_go(pull.key, time, cx.reduce_motion());
        if left && had_focus {
            self.give_back(window, cx);
        }
        cx.notify();
    }

    /// One frame further: who shows, where, and when to look again.
    fn step(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let now = cx.background_executor().now();
        let still = cx.reduce_motion();
        self.note_focus(window, cx);
        let has_focus = self.focus.contains_focused(window, cx);
        self.spread = self.pull.is_some() || has_focus || self.is_over(window);
        let is_seen = self.unseen || window.is_visible();
        self.pile.run(!self.spread && is_seen, now);
        self.pile.expire(now, self.spread, still);
        self.pile.aim(self.spread, still);
        if still {
            self.floor.finish();
        }
        self.floor.step(now);
        if self.pile.step(now) || !self.floor.rests() {
            moving::ask_frame(window);
        }
        let counts = |card: &Card<Note>| card.is_open() && draw::seconds_left(card, now) > 0.0;
        let tick = self.pile.staying().any(counts).then(|| now + TICK);
        let next = self.pile.next_end().into_iter().chain(tick).min();
        self.timer = next.filter(|_| is_seen).map(|next| {
            let wait = next.saturating_duration_since(now);
            cx.spawn(async move |this, cx| {
                cx.background_executor().timer(wait).await;
                this.update(cx, |this, cx| {
                    let now = cx.background_executor().now();
                    this.pile.expire(now, this.spread, cx.reduce_motion());
                    cx.notify();
                })
                .ok();
            })
        });
    }
}

/// What the smoke test sees and does.
pub mod check {
    use super::*;

    #[derive(Clone, Debug)]
    pub struct Seen {
        pub bounds: Bounds<Pixels>,
        pub opacity: f32,
        pub is_open: bool,
    }

    pub fn seen(window: &Window, cx: &App) -> Vec<Seen> {
        let Some(shown) = cx.try_global::<Shown>() else {
            return Vec::new();
        };
        let this = shown.0.read(cx);
        let cards = this.pile.staying().map(|card| Seen {
            bounds: this.place(card, window),
            opacity: card.way.shown.value(),
            is_open: card.is_open(),
        });
        cards.collect()
    }

    /// The window of the smoke test is hidden, where the time stands still.
    pub fn run_unseen(cx: &mut App) {
        toaster(cx).update(cx, |this, _| this.unseen = true);
    }

    pub fn count(cx: &App) -> usize {
        let shown = cx.try_global::<Shown>();
        shown.map_or(0, |shown| shown.0.read(cx).pile.staying().count())
    }

    /// Takes all of them away at once.
    pub fn clear(window: &mut Window, cx: &mut App) {
        toaster(cx).update(cx, |this, _| this.pile.cards.clear());
        window.refresh();
    }
}
