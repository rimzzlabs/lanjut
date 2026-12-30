//! A rich text field with what a résumé allows: paragraphs, lists, bold,
//! italic, and links. The text shows as it prints, as in the web app.

mod element;
mod history;
mod input;
mod toolbar;

use std::ops::Range;
use std::rc::Rc;
use std::time::{Duration, Instant};

use gpui::{
    AppContext as _, Bounds, ClipboardItem, Context, Entity, EventEmitter, FocusHandle, Focusable,
    InteractiveElement as _, IntoElement, KeyDownEvent, MouseButton, MouseDownEvent,
    MouseMoveEvent, ParentElement as _, Pixels, Point, Render, ScrollHandle, SharedString,
    StatefulInteractiveElement as _, Styled as _, Subscription, Task, Window, actions, div, point,
    prelude::FluentBuilder as _, px,
};
use gpui_component::{ActiveTheme as _, input::InputState, v_flex};
use lanjut_core::rich_edit::{Kind, Mark, RichText, Style};
use serde_json::Value;
use unicode_segmentation::UnicodeSegmentation as _;

use self::element::{LINE, Layout, RichElement};
use self::history::{History, Step};
use crate::copy::editor::rich as text;
use crate::editor::{Redo, Undo};
use crate::{theme, ui};

actions!(lanjut, [Nest, Unnest]);

pub const FIELD: &str = "LanjutRichText";
const BLINK: Duration = Duration::from_millis(530);

pub enum RichEvent {
    Changed,
    /// The person left the field.
    Left,
}

pub struct RichField {
    pub(super) text: RichText,
    label: SharedString,
    placeholder: SharedString,
    pub(super) selection: Range<usize>,
    /// The selection grows at its start.
    reversed: bool,
    pub(super) marked: Option<Range<usize>>,
    /// The style of the next letter, after a mark changed with no selection.
    next_style: Option<Style>,
    pub(super) focus: FocusHandle,
    scroll: ScrollHandle,
    layout: Option<(Rc<Layout>, Bounds<Pixels>)>,
    dragging: bool,
    pub(super) caret_shows: bool,
    blink: Option<Task<()>>,
    /// The column that the arrow keys keep over short lines.
    column: Option<Pixels>,
    /// The caret must come into view at the next frame.
    follow: bool,
    link: Entity<InputState>,
    /// Which link popover is open: the toolbar's or the one at the selection.
    link_open: Option<bool>,
    pub(super) history: History,
    _events: [Subscription; 3],
}

impl EventEmitter<RichEvent> for RichField {}

impl Focusable for RichField {
    fn focus_handle(&self, _: &gpui::App) -> FocusHandle {
        self.focus.clone()
    }
}

impl RichField {
    pub fn new(
        doc: Option<&Value>,
        label: &'static str,
        placeholder: &'static str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let focus = cx.focus_handle().tab_stop(true);
        let link = cx.new(|cx| InputState::new(window, cx).placeholder(text::LINK_PLACEHOLDER));
        let events = [
            cx.on_focus(&focus, window, |this, _, cx| this.restart_blink(cx)),
            cx.on_blur(&focus, window, |this, _, cx| {
                this.blink = None;
                this.marked = None;
                cx.emit(RichEvent::Left);
                cx.notify();
            }),
            cx.subscribe_in(&link, window, Self::on_link_input),
        ];
        let text = RichText::from_doc(doc);
        Self {
            history: History::new(text.clone()),
            text,
            label: label.into(),
            placeholder: placeholder.into(),
            selection: 0..0,
            reversed: false,
            marked: None,
            next_style: None,
            focus,
            scroll: ScrollHandle::new(),
            layout: None,
            dragging: false,
            caret_shows: true,
            blink: None,
            column: None,
            follow: false,
            link,
            link_open: None,
            _events: events,
        }
    }

    pub fn doc(&self, current: Option<&Value>) -> Value {
        self.text.to_doc(current)
    }

    /// Shows a document that changed outside this field, such as by an undo.
    pub fn show(&mut self, doc: Option<&Value>, cx: &mut Context<Self>) {
        let next = RichText::from_doc(doc);
        if next == self.text {
            return;
        }
        self.text = next;
        self.history = History::new(self.text.clone());
        self.marked = None;
        self.next_style = None;
        let end = self.floor(self.head().min(self.text.len()));
        self.selection = end..end;
        cx.notify();
    }

    fn floor(&self, mut offset: usize) -> usize {
        while !self.text.text().is_char_boundary(offset) {
            offset -= 1;
        }
        offset
    }

    pub(super) const fn head(&self) -> usize {
        if self.reversed {
            self.selection.start
        } else {
            self.selection.end
        }
    }

    /// Takes the layout of a frame, and brings the caret into view once.
    pub(super) fn drawn(&mut self, layout: Rc<Layout>, bounds: Bounds<Pixels>) {
        if std::mem::take(&mut self.follow) {
            let caret = layout.position(self.head()).y;
            let view = self.scroll.bounds().size.height - px(16.0);
            let mut offset = self.scroll.offset();
            if caret + offset.y < px(0.0) {
                offset.y = -caret;
            } else if caret + LINE + offset.y > view {
                offset.y = view - caret - LINE;
            }
            self.scroll.set_offset(offset);
        }
        self.layout = Some((layout, bounds));
    }

    fn restart_blink(&mut self, cx: &mut Context<Self>) {
        self.caret_shows = true;
        self.blink = Some(cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(BLINK).await;
                let alive = this.update(cx, |this, cx| {
                    this.caret_shows = !this.caret_shows;
                    cx.notify();
                });
                if alive.is_err() {
                    return;
                }
            }
        }));
        cx.notify();
    }

    fn moved(&mut self, window: &Window, cx: &mut Context<Self>) {
        self.next_style = None;
        self.follow = true;
        window.notify_text_selection_changed(&self.focus);
        self.restart_blink(cx);
    }

    fn go(&mut self, to: usize, extend: bool, window: &Window, cx: &mut Context<Self>) {
        if extend {
            let anchor = if self.reversed {
                self.selection.end
            } else {
                self.selection.start
            };
            self.reversed = to < anchor;
            self.selection = to.min(anchor)..to.max(anchor);
        } else {
            self.selection = to..to;
            self.reversed = false;
        }
        self.moved(window, cx);
    }

    pub(super) fn changed(&mut self, window: &Window, cx: &mut Context<Self>) {
        let now = (self.text.clone(), self.selection.clone());
        self.history.record(now, Instant::now());
        self.redraw(window, cx);
    }

    fn redraw(&mut self, window: &Window, cx: &mut Context<Self>) {
        self.column = None;
        self.follow = true;
        window.notify_text_input_changed(&self.focus);
        self.restart_blink(cx);
        cx.emit(RichEvent::Changed);
    }

    /// Goes to another step of this field. At its last step nothing happens,
    /// as in the web app: the résumé's own steps are behind other buttons.
    fn take(&mut self, step: Option<Step>, window: &Window, cx: &mut Context<Self>) {
        if let Some((text, selection)) = step {
            (self.text, self.selection) = (text, selection);
            self.reversed = false;
            self.marked = None;
            self.next_style = None;
            self.redraw(window, cx);
        }
    }

    pub fn undo(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let step = self.history.undo();
        self.take(step, window, cx);
    }

    pub fn redo(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let step = self.history.redo();
        self.take(step, window, cx);
    }

    /// Puts the items of the selection one list deeper, or one out. Where that
    /// does nothing, Tab goes on to the next field.
    fn nest(&mut self, deeper: bool, window: &mut Window, cx: &mut Context<Self>) {
        let done = if deeper {
            self.text.sink(&self.selection)
        } else {
            self.text.lift(&self.selection)
        };
        if done {
            self.changed(window, cx);
        } else {
            cx.propagate();
        }
    }

    fn typing_style(&self) -> Style {
        self.next_style
            .clone()
            .unwrap_or_else(|| self.text.typing_style(self.selection.start))
    }

    pub fn insert(&mut self, text: &str, window: &Window, cx: &mut Context<Self>) {
        let range = self.marked.take().unwrap_or_else(|| self.selection.clone());
        self.put(range, text, window, cx);
    }

    pub(super) fn put(
        &mut self,
        range: Range<usize>,
        text: &str,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        let style = self.typing_style();
        let before = self.text.len();
        self.text.replace(range.clone(), text, &style);
        let end = self.text.len() + range.end - before;
        self.selection = end..end;
        self.reversed = false;
        self.changed(window, cx);
    }

    fn erase(&mut self, to: usize, window: &Window, cx: &mut Context<Self>) {
        let range = if self.selection.is_empty() {
            to.min(self.head())..to.max(self.head())
        } else {
            self.selection.clone()
        };
        if !range.is_empty() {
            self.put(range, "", window, cx);
        }
    }

    fn before(&self, offset: usize, word: bool) -> usize {
        let text = &self.text.text()[..offset];
        if word {
            let cut = text.trim_end_matches([' ', '\t']);
            let start = cut.unicode_word_indices().next_back().map(|(at, _)| at);
            let line = self.text.line_range(offset).start;
            if line == offset {
                return offset.saturating_sub(1);
            }
            return start.unwrap_or(0).max(line);
        }
        text.grapheme_indices(true)
            .next_back()
            .map_or(0, |(at, _)| at)
    }

    fn after(&self, offset: usize, word: bool) -> usize {
        let text = &self.text.text()[offset..];
        if word {
            let end = self.text.line_range(offset).end;
            if end == offset {
                return (offset + 1).min(self.text.len());
            }
            let next = text
                .unicode_word_indices()
                .map(|(at, word)| offset + at + word.len())
                .next();
            return next.unwrap_or(end).min(end);
        }
        let first = text.graphemes(true).next().map_or(0, str::len);
        offset + first
    }

    /// The place one line up or down, under the same column.
    fn line_step(&mut self, down: bool) -> usize {
        let Some((layout, _)) = &self.layout else {
            return self.head();
        };
        let at = layout.position(self.head());
        let column = *self.column.get_or_insert(at.x);
        let y = if down {
            at.y + LINE * 1.5
        } else {
            at.y - LINE / 2.0
        };
        if y < px(0.0) {
            return 0;
        }
        if y > layout.height {
            return self.text.len();
        }
        layout.offset(point(column, y))
    }

    /// The start or the end of the line on the screen.
    fn line_end(&self, end: bool) -> usize {
        let Some((layout, _)) = &self.layout else {
            return self.head();
        };
        let y = layout.position(self.head()).y + LINE / 2.0;
        layout.offset(point(if end { px(1e6) } else { px(0.0) }, y))
    }

    fn on_key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let keys = &event.keystroke;
        let (ctrl, shift) = (keys.modifiers.control, keys.modifiers.shift);
        if keys.modifiers.alt || self.marked.is_some() {
            return;
        }
        let head = self.head();
        let key = keys.key.as_str();
        if !matches!(key, "up" | "down") {
            self.column = None;
        }
        // Without Shift, an arrow goes to the edge of the selection.
        let edge = (!shift && !ctrl && !self.selection.is_empty()).then(|| self.selection.clone());
        match key {
            "left" => {
                let to = edge.map_or_else(|| self.before(head, ctrl), |edge| edge.start);
                self.go(to, shift, window, cx);
            }
            "right" => {
                let to = edge.map_or_else(|| self.after(head, ctrl), |edge| edge.end);
                self.go(to, shift, window, cx);
            }
            "up" | "down" => {
                let to = self.line_step(key == "down");
                self.go(to, shift, window, cx);
            }
            "home" => {
                let to = if ctrl { 0 } else { self.line_end(false) };
                self.go(to, shift, window, cx);
            }
            "end" => {
                let to = if ctrl {
                    self.text.len()
                } else {
                    self.line_end(true)
                };
                self.go(to, shift, window, cx);
            }
            "backspace" => {
                if self.selection.is_empty() && self.text.back(head) {
                    self.changed(window, cx);
                } else {
                    self.erase(self.before(head, ctrl), window, cx);
                }
            }
            "delete" => self.erase(self.after(head, ctrl), window, cx),
            "enter" if !ctrl => {
                let style = self.typing_style();
                let to = self.text.enter(self.selection.clone(), &style);
                self.selection = to..to;
                self.reversed = false;
                self.changed(window, cx);
            }
            "a" if ctrl => {
                self.selection = 0..self.text.len();
                self.reversed = false;
                self.moved(window, cx);
            }
            "b" if ctrl => self.toggle(Mark::Bold, window, cx),
            "i" if ctrl => self.toggle(Mark::Italic, window, cx),
            "c" if ctrl => self.copy(cx),
            "x" if ctrl => {
                self.copy(cx);
                if !self.selection.is_empty() {
                    self.erase(head, window, cx);
                }
            }
            "v" if ctrl => {
                if let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) {
                    self.insert(text.trim_end_matches(['\r', '\n']), window, cx);
                }
            }
            _ => return,
        }
        cx.stop_propagation();
    }

    fn copy(&self, cx: &mut Context<Self>) {
        if !self.selection.is_empty() {
            let text = self.text.text()[self.selection.clone()].to_owned();
            cx.write_to_clipboard(ClipboardItem::new_string(text));
        }
    }

    pub fn is_on(&self, mark: Mark) -> bool {
        if self.selection.is_empty() {
            self.typing_style().has(mark)
        } else {
            self.text.has(self.selection.clone(), mark)
        }
    }

    pub fn toggle(&mut self, mark: Mark, window: &mut Window, cx: &mut Context<Self>) {
        self.focus.focus(window, cx);
        if self.selection.is_empty() {
            let mut style = self.typing_style();
            style.set(mark, !style.has(mark));
            self.next_style = Some(style);
            cx.notify();
            return;
        }
        self.text.toggle(self.selection.clone(), mark);
        self.changed(window, cx);
    }

    pub fn toggle_list(&mut self, kind: Kind, window: &mut Window, cx: &mut Context<Self>) {
        self.focus.focus(window, cx);
        self.text.toggle_kind(&self.selection, kind);
        self.changed(window, cx);
    }

    fn place_at(&self, position: Point<Pixels>) -> usize {
        self.layout.as_ref().map_or(0, |(layout, bounds)| {
            layout.offset(position - bounds.origin)
        })
    }

    fn on_mouse_down(
        &mut self,
        event: &MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.focus.focus(window, cx);
        self.marked = None;
        self.column = None;
        let at = self.place_at(event.position);
        match event.click_count {
            2 => {
                let line = self.text.line_range(at);
                let words = self.text.text()[line.clone()].split_word_bound_indices();
                let word = words
                    .map(|(start, word)| line.start + start..line.start + start + word.len())
                    .find(|word| word.contains(&at) || word.end == at);
                self.selection = word.unwrap_or(at..at);
                self.reversed = false;
                self.moved(window, cx);
            }
            count if count > 2 => {
                self.selection = self.text.line_range(at);
                self.reversed = false;
                self.moved(window, cx);
            }
            _ => {
                self.dragging = true;
                self.go(at, event.modifiers.shift, window, cx);
            }
        }
    }

    fn on_drag(&mut self, event: &MouseMoveEvent, window: &mut Window, cx: &mut Context<Self>) {
        if self.dragging && event.pressed_button == Some(MouseButton::Left) {
            self.go(self.place_at(event.position), true, window, cx);
        }
    }

    fn body(&self, window: &Window, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let focused = self.focus.is_focused(window);
        let ring = cx.theme().ring;
        div()
            .id("rich-text")
            .aria_label(self.label.clone())
            .key_context(FIELD)
            .track_focus(&self.focus)
            .on_action(cx.listener(|this, _: &Undo, window, cx| this.undo(window, cx)))
            .on_action(cx.listener(|this, _: &Redo, window, cx| this.redo(window, cx)))
            .on_action(cx.listener(|this, _: &Nest, window, cx| this.nest(true, window, cx)))
            .on_action(cx.listener(|this, _: &Unnest, window, cx| this.nest(false, window, cx)))
            .cursor_text()
            .w_full()
            .min_h(px(96.0))
            .max_h(px(224.0))
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .px(px(12.0))
            .py(px(8.0))
            .rounded(px(ui::RADIUS_MD))
            .border_1()
            .border_color(if focused { ring } else { cx.theme().input })
            // The ring is drawn under the whole field, so its fill is opaque.
            .bg(cx.theme().background.blend(theme::extra(cx).field))
            .when(focused, |this| this.shadow(ui::focus_ring(cx)))
            .on_key_down(cx.listener(Self::on_key))
            .on_mouse_down(MouseButton::Left, cx.listener(Self::on_mouse_down))
            .on_mouse_move(cx.listener(Self::on_drag))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, _, _| this.dragging = false),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|this, _, _, _| this.dragging = false),
            )
            .when(self.text.is_blank(), |this| {
                this.child(
                    div()
                        .h(px(0.0))
                        .child(ui::muted(self.placeholder.clone(), 14.0, cx)),
                )
            })
            .child(RichElement { field: cx.entity() })
    }
}

impl Render for RichField {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        v_flex()
            .w_full()
            .gap(px(6.0))
            .child(self.toolbar(window, cx))
            .child(self.body(window, cx))
            .children(self.bubble(window, cx))
    }
}
