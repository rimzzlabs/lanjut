//! A menu of the web app (`dropdown-menu.tsx`), with its keys: the arrows,
//! Home, End, Enter, and Escape. A choice that changes something in place
//! leaves the menu open, as it does there.

mod keys;

use std::cell::Cell;
use std::rc::Rc;

use gpui::{
    Anchor, AnyElement, App, Bounds, ElementId, Entity, FontWeight, Hsla, InteractiveElement as _,
    IntoElement, KeyDownEvent, ParentElement as _, Pixels, Point, RenderOnce, ScrollHandle,
    SharedString, StatefulInteractiveElement as _, Styled as _, Window, anchored, deferred, div,
    prelude::FluentBuilder as _, px,
};
use gpui_component::{ActiveTheme as _, ElementExt as _, button::Button, h_flex, v_flex};

use crate::motion::{self, Side};
use crate::popup::Popup;
use crate::ui;
use keys::{Key, key, step};

type Run = Rc<dyn Fn(&mut Window, &mut App)>;
type Rows = Rc<dyn Fn(&App) -> Vec<Row>>;

/// The mark of a row that is one choice of several.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Check {
    None,
    /// Its place stays free, so the labels end in line.
    Off,
    On,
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
}

pub enum Row {
    Label(SharedString),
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
    /// Where the menu beside a row is.
    beside: Rc<Cell<Bounds<Pixels>>>,
    /// A choice is made before the menu closes. Its owner takes the focus.
    at_once: bool,
}

impl State {
    fn close(&mut self) {
        self.open = false;
        self.inner = None;
        self.inner_at = None;
    }
}

/// A menu with the button that opens it.
#[derive(IntoElement)]
pub struct Menu {
    id: ElementId,
    trigger: Button,
    rows: Rows,
    anchor: Anchor,
    gap: f32,
    least: f32,
    wide: bool,
    tells: Option<Rc<Cell<bool>>>,
}

impl Menu {
    pub fn new(
        id: impl Into<ElementId>,
        trigger: Button,
        rows: impl Fn(&App) -> Vec<Row> + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            trigger,
            rows: Rc::new(rows),
            anchor: Anchor::TopLeft,
            gap: 4.0,
            least: 128.0,
            wide: false,
            tells: None,
        }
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
        let popup = list(&self.id, &state, self.rows, self.least, cx)
            .trigger(self.trigger)
            .anchor(self.anchor)
            .gap(self.gap);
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
        list(&self.id, &state, self.rows, self.least, cx)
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
        let popup = list(&self.id, &state, self.rows, 128.0, cx).at(place);
        let opens = state.clone();
        div()
            .on_mouse_down(gpui::MouseButton::Right, move |event, _, cx| {
                cx.stop_propagation();
                opens.update(cx, |state, cx| {
                    state.open = true;
                    state.at = None;
                    state.inner = None;
                    state.place = Some(event.position);
                    cx.notify();
                });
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

fn list(id: &ElementId, state: &Entity<State>, rows: Rows, least: f32, cx: &App) -> Popup {
    let (changes, content) = (state.clone(), state.clone());
    let (on_change, keys) = (rows.clone(), (state.clone(), rows.clone()));
    Popup::new((id.clone(), "list"))
        .open(state.read(cx).open)
        .on_open_change(move |open, window, cx| {
            let state = changes.read(cx);
            let inside = state.inner.is_some()
                && !window.last_input_was_keyboard()
                && state.beside.get().contains(&window.mouse_position());
            if !open && inside {
                return;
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
            surface(&content, &rows, least, window, cx)
        })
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
    let Some(key) = key(event.keystroke.key.as_str(), shown, on) else {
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

fn line(item: &Item, on: bool, more: bool, cx: &App) -> gpui::Div {
    let theme = cx.theme();
    let ink = if item.danger {
        theme.danger
    } else {
        theme.foreground
    };
    let ground = if item.danger {
        theme.danger.opacity(0.1)
    } else {
        theme.accent
    };
    h_flex()
        .w_full()
        .min_h(px(32.0))
        .flex_none()
        .px(px(8.0))
        .gap(px(8.0))
        .rounded(px(9.6))
        .text_size(px(14.0))
        .line_height(px(20.0))
        .text_color(ink)
        .when(on, |this| this.bg(ground))
        .when(item.off, |this| this.opacity(0.5))
        .children(item.icon.as_ref().map(|icon| icon(ink)))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .when(item.check == Check::Off && item.end.is_none(), |this| {
                    this.pr(px(24.0))
                })
                .child(item.label.clone()),
        )
        .children(item.end.clone().map(|end| {
            ui::muted(end, 14.0, cx)
                .pl(px(16.0))
                .when(item.check == Check::Off, |this| this.pr(px(24.0)))
        }))
        .when(item.check == Check::On, |this| {
            this.child(ui::plain_icon("check", cx))
        })
        .when(more, |this| this.child(ui::plain_icon("caret-left", cx)))
}

fn surface(
    state: &Entity<State>,
    rows: &Rc<Vec<Row>>,
    least: f32,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let scroll = state.read(cx).scroll.clone();
    let drawn: Vec<_> = (0..rows.len())
        .map(|index| row(state, rows, index, window, cx))
        .collect();
    ui::popover(cx)
        .rounded(px(ui::RADIUS_MD))
        .id("surface")
        .role(gpui::Role::Menu)
        .child(
            v_flex()
                .id("rows")
                .min_w(px(least))
                .p(px(4.0))
                .max_h(px(320.0))
                .overflow_y_scroll()
                .track_scroll(&scroll)
                .children(drawn),
        )
}

fn row(
    state: &Entity<State>,
    rows: &Rc<Vec<Row>>,
    index: usize,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let (item, inner) = match &rows[index] {
        Row::Label(label) => {
            return ui::muted(label.clone(), 12.0, cx)
                .flex_none()
                .px(px(8.0))
                .py(px(6.0))
                .font_weight(FontWeight::MEDIUM)
                .into_any_element();
        }
        Row::Line => {
            return ui::separator(cx)
                .w_auto()
                .mx(px(-4.0))
                .my(px(4.0))
                .into_any_element();
        }
        Row::Item(item) => (item, None),
        Row::Menu(item, inner) => (item, Some(inner)),
    };
    let (at, open) = {
        let state = state.read(cx);
        (state.at, state.inner == Some(index))
    };
    let role = if item.check == Check::None {
        gpui::Role::MenuItem
    } else {
        gpui::Role::MenuItemRadio
    };
    let (points, clicks, all) = (state.clone(), state.clone(), rows.clone());
    let body = line(item, at == Some(index) || open, inner.is_some(), cx)
        .id(index)
        .role(role)
        .aria_label(item.label.clone())
        .aria_selected(item.check == Check::On)
        .when(!item.off, |this| {
            this.on_mouse_move(move |_, _, cx| {
                let state = points.read(cx);
                let inner = matches!(all[index], Row::Menu(..)).then_some(index);
                if state.at != Some(index) || state.inner != inner {
                    points.update(cx, |state, cx| {
                        state.at = Some(index);
                        state.inner = inner;
                        state.inner_at = None;
                        cx.notify();
                    });
                }
            })
            .on_click({
                let all = rows.clone();
                move |_, window, cx| {
                    if let Row::Item(item) = &all[index] {
                        run(&clicks, item, window, cx);
                    }
                }
            })
        });
    let Some(inner) = inner else {
        return body.into_any_element();
    };
    let shown = motion::fade(("inner", index), open, motion::POP, window, cx);
    div()
        .relative()
        .child(body)
        .when(open || shown > 0.0, |this| {
            let menu = beside(state, rows, (index, inner), cx);
            // Over the list, which cuts off what leaves its edge.
            let menu = anchored()
                .anchor(Anchor::TopRight)
                .snap_to_window_with_margin(px(8.0))
                .child(motion::pop(menu, shown, Side::Right, cx));
            this.child(
                div()
                    .absolute()
                    .left(px(-10.0))
                    .top(px(-4.0))
                    .child(deferred(menu).with_priority(gpui_base::POPUP_PRIORITY + 1)),
            )
        })
        .into_any_element()
}

/// The rows beside a row.
fn beside(
    state: &Entity<State>,
    rows: &Rc<Vec<Row>>,
    (outer, inner): (usize, &[Row]),
    cx: &App,
) -> impl IntoElement + use<> {
    let at = state.read(cx).inner_at;
    let place = state.read(cx).beside.clone();
    let drawn = inner.iter().enumerate().filter_map(|(index, row)| {
        let Row::Item(item) = row else {
            return None;
        };
        let (points, clicks, all) = (state.clone(), state.clone(), rows.clone());
        let body = line(item, at == Some(index), false, cx)
            .id(index)
            .role(gpui::Role::MenuItemRadio)
            .aria_label(item.label.clone())
            .aria_selected(item.check == Check::On)
            .on_mouse_move(move |_, _, cx| {
                cx.stop_propagation();
                if points.read(cx).inner_at != Some(index) {
                    points.update(cx, |state, cx| {
                        state.inner_at = Some(index);
                        cx.notify();
                    });
                }
            })
            .on_click(move |_, window, cx| {
                cx.stop_propagation();
                if let Row::Menu(_, inner) = &all[outer]
                    && let Row::Item(item) = &inner[index]
                {
                    run(&clicks, item, window, cx);
                }
            });
        Some(body)
    });
    ui::popover(cx)
        .rounded(px(ui::RADIUS_MD))
        // The rows of the list around it have the same numbers.
        .id("beside")
        .occlude()
        .on_prepaint(move |bounds, _, _| place.set(bounds))
        .min_w(px(96.0))
        .p(px(4.0))
        .children(drawn)
}
