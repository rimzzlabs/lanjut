//! A rich text field with what a résumé allows: paragraphs, lists, bold,
//! italic, and links. The text shows as it prints, as in the web app.

mod body;
mod clipboard;
mod edges;
mod element;
mod history;
mod input;
#[cfg(all(test, target_os = "macos"))]
mod keys_test;
pub mod lines;
#[cfg(target_os = "macos")]
mod menu_bar;
pub mod page;
mod toolbar;
// A window of a test needs the test support of gpui.
#[cfg(all(test, any(feature = "screenshots", target_os = "macos")))]
mod undo_test;

use std::ops::Range;
use std::rc::Rc;
use std::time::{Duration, Instant};

use gpui::{
    AppContext as _, Bounds, Context, Entity, EventEmitter, FocusHandle, Focusable, KeyDownEvent,
    MouseButton, MouseDownEvent, MouseMoveEvent, Pixels, Point, ScrollHandle, SharedString,
    Subscription, Task, Window, actions, point, px,
};
use gpui_component::input::InputState;
use lanjut_core::letter_words::placeholder_spans;
use lanjut_core::rich_edit::{Kind, Mark, RichText, Style};
use serde_json::Value;
use unicode_segmentation::UnicodeSegmentation as _;

use self::element::{LINE, Layout};
use self::history::{History, Step};
use self::page::{Lines, PageMode};
use crate::copy::editor::rich as text;
use crate::keys::press;
use crate::word::Word;

actions!(lanjut, [Nest, Unnest]);

pub const FIELD: &str = "LanjutRichText";
const BLINK: Duration = Duration::from_millis(530);

pub enum RichEvent {
    Changed,
    /// The person left the field.
    Left,
    /// Enter in a plain text of the page, or Escape.
    Done,
    /// Tab on the page goes on to the next text, or back.
    Next(bool),
    /// Ctrl+K, or Cmd+K on macOS, in a plain text asks for the address behind it.
    Link,
}

pub struct RichField {
    pub(super) text: RichText,
    /// The page of the résumé draws the text, and not this field.
    page: Option<PageMode>,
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
    layout: Option<(Lines, Bounds<Pixels>)>,
    /// The caret is at the end of a line that wraps, not at the next start.
    ends_line: bool,
    dragging: bool,
    /// Whether the text can hold placeholders of a letter.
    pub(super) placeholders: bool,
    /// Whether a text can be underlined. Only the feedback form allows it.
    pub(super) underlines: bool,
    /// What the text says is refused, so its edge is red.
    wrong: bool,
    /// The last key was Escape, so the next Tab leaves the field.
    leaving: bool,
    /// The press of now had no Shift, so a click takes a whole placeholder.
    takes_whole: bool,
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
    /// The text before a typing rule changed it, until the next key.
    rule: Option<Step>,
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
        label: Word,
        placeholder: Word,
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
                this.leaving = false;
                cx.emit(RichEvent::Left);
                cx.notify();
            }),
            cx.subscribe_in(&link, window, Self::on_link_input),
        ];
        let text = RichText::from_doc(doc);
        Self {
            history: History::new(text.clone()),
            text,
            page: None,
            label: label.into(),
            placeholder: placeholder.into(),
            selection: 0..0,
            reversed: false,
            marked: None,
            next_style: None,
            focus,
            scroll: ScrollHandle::new(),
            layout: None,
            ends_line: false,
            dragging: false,
            placeholders: false,
            underlines: false,
            wrong: false,
            leaving: false,
            takes_whole: false,
            caret_shows: true,
            blink: None,
            column: None,
            follow: false,
            link,
            link_open: None,
            rule: None,
            _events: events,
        }
    }

    /// Marks each placeholder that is left. A click in one takes all of it.
    pub const fn marks_placeholders(mut self) -> Self {
        self.placeholders = true;
        self
    }

    pub const fn allows_underline(mut self) -> Self {
        self.underlines = true;
        self
    }

    /// Its name and its placeholder, in the language of now.
    pub fn set_words(&mut self, label: Word, placeholder: Word, cx: &mut Context<Self>) {
        self.label = label.into();
        self.placeholder = placeholder.into();
        cx.notify();
    }

    pub fn set_wrong(&mut self, wrong: bool, cx: &mut Context<Self>) {
        if self.wrong != wrong {
            self.wrong = wrong;
            cx.notify();
        }
    }

    /// The whole placeholder for a caret in it, so the person can type over it.
    pub fn take_placeholder(&mut self, window: &Window, cx: &mut Context<Self>) {
        if !self.placeholders || !self.selection.is_empty() {
            return;
        }
        let at = self.head();
        let mut spans = placeholder_spans(self.text.text()).into_iter();
        if let Some(span) = spans.find(|span| span.start < at && at < span.end) {
            self.selection = span;
            self.reversed = false;
            self.moved(window, cx);
        }
    }

    /// The end of a press on the text.
    pub fn clicked(&mut self, window: &Window, cx: &mut Context<Self>) {
        if std::mem::take(&mut self.dragging) && self.takes_whole {
            self.take_placeholder(window, cx);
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
        self.history.stand(&self.selection);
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
        self.layout = Some((Lines::Own(layout), bounds));
    }

    fn restart_blink(&mut self, cx: &mut Context<Self>) {
        self.caret_shows = true;
        if self.page.is_some() && cx.reduce_motion() {
            return cx.notify();
        }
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
        self.history.stand(&self.selection);
        self.next_style = None;
        self.ends_line = false;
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
        self.ends_line = false;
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
    /// does nothing, and after Escape, Tab goes on to the next field.
    fn nest(&mut self, deeper: bool, window: &mut Window, cx: &mut Context<Self>) {
        if std::mem::take(&mut self.leaving) {
            return cx.propagate();
        }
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
        let text = &self.fitting(&range, text);
        let end = if text.is_empty() {
            self.text.delete(range)
        } else {
            self.text.replace(range.clone(), text, &style);
            self.text.len() + range.end - before
        };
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
        let Some(at) = self.point_of(self.head()) else {
            return self.head();
        };
        let column = *self.column.get_or_insert(at.x);
        let layout = match &self.layout {
            Some((Lines::Own(layout), _)) => layout,
            Some((Lines::Page(lines), _)) => return self.page_step(lines, column, down),
            None => return self.head(),
        };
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
        let layout = match &self.layout {
            Some((Lines::Own(layout), _)) => layout,
            Some((Lines::Page(lines), _)) => return self.page_edge(lines, end),
            None => return self.head(),
        };
        let y = layout.position(self.head()).y + LINE / 2.0;
        layout.offset(point(if end { px(1e6) } else { px(0.0) }, y))
    }

    fn on_key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let keys = &event.keystroke;
        self.leaving = keys.key == "escape";
        let Some(press) = press(keys).filter(|_| self.marked.is_none()) else {
            return;
        };
        let (key, ctrl, shift) = (press.key, press.ctrl, press.shift);
        let head = self.head();
        if self.page.is_some() && self.page_key(key, ctrl, window, cx) {
            return cx.stop_propagation();
        }
        if key != "backspace" {
            self.rule = None;
        }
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
                self.ends_line = !ctrl;
            }
            "backspace" if press.whole_line => {
                self.rule = None;
                if self.erase_edge(true, window, cx) {
                    return cx.stop_propagation();
                }
                let start = self.line_end(false).min(head);
                let to = if start == head {
                    self.before(head, false)
                } else {
                    start
                };
                self.erase(to, window, cx);
            }
            "backspace" if self.undo_rule(window, cx) => {}
            "backspace" if self.erase_edge(true, window, cx) => {}
            "backspace" => self.erase(self.before(head, ctrl), window, cx),
            "delete" if self.erase_edge(false, window, cx) => {}
            "delete" => self.erase(self.after(head, ctrl), window, cx),
            "enter" if !ctrl => {
                let style = self.typing_style();
                let end = self.selection.start;
                let to = self.text.enter(self.selection.clone(), &style);
                self.text.link_word(end);
                self.selection = to..to;
                self.reversed = false;
                self.changed(window, cx);
            }
            "a" if ctrl => {
                self.select_all(window, cx);
            }
            "b" if ctrl => self.toggle(Mark::Bold, window, cx),
            "i" if ctrl => self.toggle(Mark::Italic, window, cx),
            // Elsewhere it does nothing, and types no letter.
            "u" if ctrl => {
                if self.underlines {
                    self.toggle(Mark::Underline, window, cx);
                }
            }
            // In the editor these are bound, and do not come here.
            "z" if ctrl && shift => self.redo(window, cx),
            "z" if ctrl => self.undo(window, cx),
            "y" if ctrl => self.redo(window, cx),
            "c" if ctrl => self.copy(cx),
            "x" if ctrl => {
                self.cut(window, cx);
            }
            "v" if ctrl => {
                self.paste(shift, window, cx);
            }
            _ => return,
        }
        cx.stop_propagation();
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
        self.offset_at(position).0
    }

    fn on_mouse_down(
        &mut self,
        event: &MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.focus.focus(window, cx);
        self.leaving = false;
        self.marked = None;
        self.rule = None;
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
                self.takes_whole = !event.modifiers.shift;
                self.go(at, event.modifiers.shift, window, cx);
                self.ends_line = self.offset_at(event.position).1;
            }
        }
    }

    fn on_drag(&mut self, event: &MouseMoveEvent, window: &mut Window, cx: &mut Context<Self>) {
        if self.dragging && event.pressed_button == Some(MouseButton::Left) {
            self.go(self.place_at(event.position), true, window, cx);
        }
    }
}
