//! A menu of the web app (`dropdown-menu.tsx`), with its keys: the arrows,
//! Home, End, Enter, and Escape. A choice that changes something in place
//! leaves the menu open, as it does there.

mod draw;
mod keys;

use std::cell::Cell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use gpui::{
    Anchor, AnyElement, App, Bounds, ElementId, Entity, FocusHandle, FontWeight, Hsla,
    InteractiveElement as _, IntoElement, KeyDownEvent, MouseButton, ParentElement as _, Pixels,
    Point, RenderOnce, ScrollHandle, SharedString, StatefulInteractiveElement as _, Styled as _,
    Window, anchored, deferred, div, prelude::FluentBuilder as _, px,
};
use gpui_component::{ActiveTheme as _, ElementExt as _, h_flex, v_flex};

use crate::control::Control;
use crate::motion::{self, Side};
use crate::popup::Popup;
use crate::ui;
use draw::surface;
use keys::{Key, find, key, step};

pub type Run = Rc<dyn Fn(&mut Window, &mut App)>;
/// The least and the most width of a list.
type Width = (f32, Option<f32>);
type Rows = Rc<dyn Fn(&App) -> Vec<Row>>;

/// A pause between two letters that makes the second one a new word.
const PAUSE: Duration = Duration::from_millis(500);

/// The mark of a row that is one choice of several.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Check {
    None,
    /// Its place stays free, so the labels end in line.
    Off,
    On,
}

/// A small button at the end of a row, which shows on the row that is on. Its
/// key does the same.
pub struct Tool {
    pub icon: &'static str,
    /// The short word of its tooltip, and its whole name.
    pub tip: SharedString,
    pub name: SharedString,
    pub keys: &'static [&'static str],
    pub danger: bool,
    /// Whether the button shows. Its key works all the same.
    pub shows: bool,
    pub run: Run,
}

pub struct Item {
    label: SharedString,
    icon: Option<Rc<dyn Fn(Hsla) -> AnyElement>>,
    end: Option<SharedString>,
    check: Check,
    danger: bool,
    off: bool,
    stays: bool,
    run: Run,
    tools: Vec<Tool>,
    tools_off: bool,
}

pub enum Row {
    Label(SharedString),
    /// A label in line with the words of the rows, not with their icons.
    Inset(SharedString),
    /// A quiet sentence, as long as it is.
    Note(SharedString),
    Line,
    Item(Item),
    Menu(Item, Vec<Row>),
}

/// A row that does something and closes the menu.
pub fn item(label: impl Into<SharedString>, run: impl Fn(&mut Window, &mut App) + 'static) -> Item {
    Item {
        label: label.into(),
        icon: None,
        end: None,
        check: Check::None,
        danger: false,
        off: false,
        stays: false,
        run: Rc::new(run),
        tools: Vec::new(),
        tools_off: false,
    }
}

/// A row that opens more rows beside it.
pub fn submenu(label: impl Into<SharedString>, icon: &'static str, rows: Vec<Row>) -> Row {
    Row::Menu(item(label, |_, _| {}).icon(icon), rows)
}

impl Item {
    pub fn icon(self, name: &'static str) -> Self {
        self.drawn(move |ink| crate::icons::icon(name).text_color(ink).into_any_element())
    }

    /// An icon that is not one of the interface.
    pub fn drawn(mut self, icon: impl Fn(Hsla) -> AnyElement + 'static) -> Self {
        self.icon = Some(Rc::new(icon));
        self
    }

    /// A quiet word at the right, such as a count.
    pub fn end(mut self, word: impl Into<SharedString>) -> Self {
        self.end = Some(word.into());
        self
    }

    pub const fn checked(mut self, on: bool) -> Self {
        self.check = if on { Check::On } else { Check::Off };
        self
    }

    /// The menu stays open after a click.
    pub const fn stays(mut self) -> Self {
        self.stays = true;
        self
    }

    pub const fn danger(mut self) -> Self {
        self.danger = true;
        self
    }

    /// Puts small buttons at the end of the row.
    pub fn tools(mut self, tools: Vec<Tool>, off: bool) -> Self {
        self.tools = tools;
        self.tools_off = off;
        self
    }

    pub const fn disabled(mut self, off: bool) -> Self {
        self.off = off;
        self
    }
}

impl From<Item> for Row {
    fn from(item: Item) -> Self {
        Self::Item(item)
    }
}

impl Row {
    const fn takes_focus(&self) -> bool {
        matches!(self, Self::Item(item) | Self::Menu(item, _) if !item.off)
    }
}

/// The web takes a shorter press for a click.
const HELD: Duration = Duration::from_millis(200);

#[derive(Default)]
struct State {
    open: bool,
    /// Where a menu without a button opens.
    place: Option<Point<Pixels>>,
    at: Option<usize>,
    /// The row whose menu is open, and the row that is on in it.
    inner: Option<usize>,
    inner_at: Option<usize>,
    scroll: ScrollHandle,
    /// Where the thing is that a menu key opens this menu for.
    body: Rc<Cell<Bounds<Pixels>>>,
    /// Where the menu beside a row is.
    beside: Rc<Cell<Bounds<Pixels>>>,
    /// The letters that the person types, and when the last one came.
    typed: Option<(String, Instant)>,
    /// When the button of the mouse opened it. A person can go to a row with
    /// the button still down, and lets go there.
    held: Option<Instant>,
    /// A choice is made before the menu closes. Its owner takes the focus.
    at_once: bool,
}

impl State {
    /// Whether the button of the mouse comes up from the press that opened the
    /// menu. A short one is a click on the button of the menu.
    fn lets_go(&mut self) -> bool {
        let held = self.held.take();
        held.is_some_and(|since| since.elapsed() >= HELD)
    }

    fn close(&mut self) {
        self.open = false;
        self.typed = None;
        self.held = None;
        self.inner = None;
        self.inner_at = None;
    }
}

/// A menu with the button that opens it.
#[derive(IntoElement)]
pub struct Menu {
    id: ElementId,
    trigger: Control,
    rows: Rows,
    anchor: Anchor,
    gap: f32,
    least: f32,
    most: Option<f32>,
    wide: bool,
    tells: Option<Rc<Cell<bool>>>,
    button: Option<FocusHandle>,
}

impl Menu {
    pub fn new(
        id: impl Into<ElementId>,
        trigger: Control,
        rows: impl Fn(&App) -> Vec<Row> + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            trigger,
            rows: Rc::new(rows),
            anchor: Anchor::TopLeft,
            gap: 4.0,
            least: 128.0,
            most: None,
            wide: false,
            tells: None,
            button: None,
        }
    }

    /// The focus of its button, for what sends the person there.
    pub fn button(mut self, focus: &FocusHandle) -> Self {
        self.button = Some(focus.clone());
        self
    }

    pub const fn anchor(mut self, anchor: Anchor, gap: f32) -> Self {
        self.anchor = anchor;
        self.gap = gap;
        self
    }

    /// The least width of the list.
    pub const fn least(mut self, width: f32) -> Self {
        self.least = width;
        self
    }

    /// The one width of the list. A long label is cut.
    pub const fn width(mut self, width: f32) -> Self {
        self.least = width;
        self.most = Some(width);
        self
    }

    /// The button takes the whole width of its place.
    pub const fn wide(mut self) -> Self {
        self.wide = true;
        self
    }

    /// Says whether it is open, for the popover that it is in.
    pub fn tells(mut self, open: Option<Rc<Cell<bool>>>) -> Self {
        self.tells = open;
        self
    }
}

impl RenderOnce for Menu {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = window.use_keyed_state((self.id.clone(), "menu"), cx, |_, _| State::default());
        if let Some(tells) = self.tells {
            tells.set(state.read(cx).open);
        }
        let popup = list(&self.id, &state, self.rows, (self.least, self.most), cx)
            .trigger(self.trigger)
            .anchor(self.anchor)
            .gap(self.gap);
        let popup = match &self.button {
            Some(button) => popup.back_to(button),
            None => popup,
        };
        if self.wide { popup.wide() } else { popup }
    }
}

/// A menu that is open from its first frame, at a place of the window. Give it
/// an id of its own for each visit.
#[derive(IntoElement)]
pub struct OpenMenu {
    id: ElementId,
    at: Point<Pixels>,
    anchor: Anchor,
    rows: Rows,
    least: f32,
    done: Run,
}

impl OpenMenu {
    pub fn new(
        id: impl Into<ElementId>,
        at: Point<Pixels>,
        anchor: Anchor,
        rows: impl Fn(&App) -> Vec<Row> + 'static,
        done: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            at,
            anchor,
            rows: Rc::new(rows),
            least: 128.0,
            done: Rc::new(done),
        }
    }

    /// The least width of the list.
    pub const fn least(mut self, width: f32) -> Self {
        self.least = width;
        self
    }
}

impl RenderOnce for OpenMenu {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let rows = self.rows.clone();
        let key = (self.id.clone(), "menu");
        let state = window.use_keyed_state(key, cx, |window, cx| {
            let rows = rows(cx);
            let first = window.last_input_was_keyboard();
            let first = first.then(|| step(&rows, None, true)).flatten();
            State {
                open: true,
                at_once: true,
                at: chosen(&rows).or(first),
                ..State::default()
            }
        });
        if !state.read(cx).open {
            let done = self.done;
            window.defer(cx, move |window, cx| done(window, cx));
        }
        list(&self.id, &state, self.rows, (self.least, None), cx)
            .at(self.at)
            .anchor(self.anchor)
    }
}

/// The menu that a click with the right button opens where the pointer is.
#[derive(IntoElement)]
pub struct ContextMenu {
    id: ElementId,
    body: AnyElement,
    rows: Rows,
}

impl ContextMenu {
    pub fn new(
        id: impl Into<ElementId>,
        body: impl IntoElement,
        rows: impl Fn(&App) -> Vec<Row> + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            body: body.into_any_element(),
            rows: Rc::new(rows),
        }
    }
}

impl RenderOnce for ContextMenu {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = window.use_keyed_state((self.id.clone(), "menu"), cx, |_, _| State::default());
        let place = state.read(cx).place.unwrap_or_default();
        let body = state.read(cx).body.clone();
        let (opens, by_key, drawn) = (state.clone(), state.clone(), body.clone());
        let open = |state: &Entity<State>, place, at, cx: &mut App| {
            cx.stop_propagation();
            state.update(cx, |state, cx| {
                state.open = true;
                state.at = at;
                state.inner = None;
                state.place = Some(place);
                cx.notify();
            });
        };
        let rows = self.rows.clone();
        let popup = list(&self.id, &state, self.rows, (128.0, None), cx).at(place);
        div()
            .on_prepaint(move |bounds, _, _| drawn.set(bounds))
            .on_mouse_down(gpui::MouseButton::Right, move |event, _, cx| {
                open(&opens, event.position, None, cx);
            })
            // The key beside the right Ctrl, or Shift+F10, as in a browser.
            .on_key_down(move |event, _, cx| {
                let stroke = &event.keystroke;
                let asks = stroke.key == "menu" || stroke.key == "f10" && stroke.modifiers.shift;
                if asks && !by_key.read(cx).open {
                    let first = step(&rows(cx), None, true);
                    open(&by_key, body.get().bottom_left(), first, cx);
                }
            })
            .child(self.body)
            .child(popup)
    }
}

/// The row of the choice that is on.
fn chosen(rows: &[Row]) -> Option<usize> {
    rows.iter()
        .position(|row| matches!(row, Row::Item(item) if item.check == Check::On && !item.stays))
}

fn list(id: &ElementId, state: &Entity<State>, rows: Rows, width: Width, cx: &App) -> Popup {
    let (changes, content) = (state.clone(), state.clone());
    let (on_change, keys) = (rows.clone(), (state.clone(), rows.clone()));
    Popup::new((id.clone(), "list"))
        .open(state.read(cx).open)
        .on_press()
        .on_open_change(move |open, window, cx| {
            let state = changes.read(cx);
            let inside = state.inner.is_some()
                && !window.last_input_was_keyboard()
                && state.beside.get().contains(&window.mouse_position());
            if !open && inside {
                return;
            }
            // A press beside a menu only closes it, as on the web: what lies
            // under it does not hear that press.
            if !open {
                cx.stop_propagation();
            }
            // A list of choices starts at the one that is on.
            let rows = on_change(cx);
            let on = chosen(&rows);
            let first = window
                .last_input_was_keyboard()
                .then(|| step(&rows, None, true));
            changes.update(cx, |state, cx| {
                state.close();
                if open {
                    state.open = true;
                    state.at = on.or(first.flatten());
                    state.held = first.is_none().then(Instant::now);
                    if let Some(at) = state.at {
                        state.scroll.scroll_to_item(at);
                    }
                }
                cx.notify();
            });
        })
        .on_key(move |event, window, cx| {
            let rows = Rc::new((keys.1)(cx));
            press(&keys.0, &rows, event, window, cx);
        })
        .content(move |window, cx| {
            let rows = Rc::new(rows(cx));
            surface(&content, &rows, width, window, cx)
        })
}

/// A small button of a row. The menu closes first, as for a row.
fn run_tool(state: &Entity<State>, tool: &Tool, window: &mut Window, cx: &mut App) {
    state.update(cx, |state, cx| {
        state.close();
        cx.notify();
    });
    let run = tool.run.clone();
    crate::after::draw(window, cx, move |window, cx| run(window, cx));
}

fn run(state: &Entity<State>, item: &Item, window: &mut Window, cx: &mut App) {
    if !item.stays {
        state.update(cx, |state, cx| {
            state.close();
            cx.notify();
        });
    }
    let run = item.run.clone();
    // After the menu gave the focus back, so that a dialog that the row opens
    // keeps its own.
    if item.stays || state.read(cx).at_once {
        run(window, cx);
    } else {
        crate::after::draw(window, cx, move |window, cx| run(window, cx));
    }
}

/// What the person has typed with this key, when it is a letter. A space counts
/// only after a letter. A pause starts a new word.
fn letters(state: &Entity<State>, event: &KeyDownEvent, cx: &mut App) -> Option<String> {
    let stroke = &event.keystroke;
    let held = stroke.modifiers.control || stroke.modifiers.alt || stroke.modifiers.platform;
    let sign = stroke.key_char.as_deref().filter(|_| !held)?;
    if sign.chars().any(char::is_control) {
        return None;
    }
    let before = state.read(cx).typed.as_ref();
    let before = before.filter(|(_, at)| at.elapsed() < PAUSE);
    let before = before.map_or("", |(typed, _)| typed);
    if before.is_empty() && sign.trim().is_empty() {
        return None;
    }
    let typed = format!("{before}{sign}");
    let kept = Some((typed.clone(), Instant::now()));
    state.update(cx, |state, _| state.typed = kept);
    Some(typed)
}

fn press(
    state: &Entity<State>,
    rows: &Rc<Vec<Row>>,
    event: &KeyDownEvent,
    window: &mut Window,
    cx: &mut App,
) {
    let (at, inner, inner_at) = {
        let state = state.read(cx);
        (state.at, state.inner, state.inner_at)
    };
    let inside = inner.and_then(|index| match &rows[index] {
        Row::Menu(_, rows) => Some(rows),
        _ => None,
    });
    let (shown, on) = inside.map_or((&**rows, at), |rows| (rows, inner_at));
    if let Some(Row::Item(item)) = on.map(|index| &shown[index]) {
        let pressed = event.keystroke.key.as_str();
        let mut tools = item.tools.iter();
        if let Some(tool) = tools.find(|tool| tool.keys.contains(&pressed)) {
            cx.stop_propagation();
            if !item.tools_off {
                run_tool(state, tool, window, cx);
            }
            return;
        }
    }
    let found = letters(state, event, cx).map(|typed| Key::Go(find(shown, &typed, on).or(on)));
    let found = found.or_else(|| key(event.keystroke.key.as_str(), shown, on));
    let Some(key) = found else {
        return;
    };
    cx.stop_propagation();
    let row = on.map(|index| &shown[index]);
    match (key, row) {
        (Key::Go(to), _) => state.update(cx, |state, cx| {
            if inside.is_some() {
                state.inner_at = to;
            } else {
                state.at = to;
                if let Some(to) = to {
                    state.scroll.scroll_to_item(to);
                }
            }
            cx.notify();
        }),
        (Key::Run | Key::In, Some(Row::Menu(_, inner))) => state.update(cx, |state, cx| {
            state.inner = state.at;
            state.inner_at = step(inner, None, true);
            cx.notify();
        }),
        (Key::Run, Some(Row::Item(item))) => run(state, item, window, cx),
        (Key::Out, _) if inside.is_some() => state.update(cx, |state, cx| {
            state.inner = None;
            cx.notify();
        }),
        _ => {}
    }
}
