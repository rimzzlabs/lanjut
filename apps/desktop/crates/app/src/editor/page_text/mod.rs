//! Edits a text where it stands on the page. Every edit goes through the
//! session of the editor, like one in the side panel: one document, one list
//! of undo steps, and one save. Only one text is open at a time. The page
//! draws the letters, and a field without a look of its own takes the keys.

mod controls;
mod keys;
mod line_link;
mod pointer;
mod rest;
mod values;
mod view;
pub mod words;

use std::cell::Cell;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Instant;

use gpui::{
    Bounds, Context, Entity, FocusHandle, Pixels, Point, Subscription, Window, point, px, size,
};
use lanjut_core::layout::PAGE_WIDTH;
use lanjut_core::letter_words::LetterField;
use lanjut_core::page_text::{
    Address, family_name_first, goes_back, is_entry_blank, opened, read_line, read_name, read_rich,
    write_line, write_name, write_rich,
};
use lanjut_core::person_name::{PersonName, split_retyped};
use lanjut_core::spot::Place;

use self::values::Value;
use super::Editor;
use super::inputs::Inputs;
use super::letter::text::opened_in;
use crate::preview::{Drawn, Printed, Request};
use crate::rich::lines::{PageLine, PageLines};
use crate::rich::page::{PageMode, field_on_page};
use crate::rich::{RichEvent, RichField};

/// The page is too small to edit on below this width, as in the web app.
const WIDE: Pixels = px(1280.0);
/// The longest title of a section.
const LONGEST_TITLE: usize = 50;
/// The caret stays clear of the edge and of the floating bar.
const ROOM_ABOVE: Pixels = px(24.0);
const ROOM_BELOW: Pixels = px(96.0);

/// Where the caret goes in a text that opens.
#[derive(Clone, Copy)]
pub enum Arrival {
    Start,
    End,
    Point(Point<Pixels>),
}

/// The text in use.
pub struct Open {
    pub place: Place,
    pub address: Address,
    pub field: Entity<RichField>,
    one_line: bool,
    /// The name and the undo steps that the visit started with.
    name: Option<(PersonName, usize)>,
    by_pointer: bool,
    _events: Subscription,
}

/// A press that is no drag yet.
struct Press {
    at: Point<Pixels>,
    /// The value that opens a list or a form, or nothing beside the texts.
    on: Option<Printed>,
}

#[derive(Default)]
pub struct PageText {
    /// Whether the page takes edits now.
    on: bool,
    open: Option<Open>,
    /// The entries that the person emptied keep their place on the screen.
    blanked: Vec<Address>,
    /// The text that has the focus of its block while none is open.
    at: Option<Place>,
    /// The one Tab stop of each block.
    stops: HashMap<Place, FocusHandle>,
    /// The block that had the focus when the page last looked.
    resting: Option<Place>,
    /// The current text of that block still has to come into view.
    reveal: bool,
    /// A mouse opened the text, so no ring shows when it closes.
    quiet: bool,
    /// Tab came to a value from an open text, so the next Tab goes on.
    tabbed: bool,
    hover: Option<Place>,
    /// The block at the height of the pointer. It offers what it lacks.
    hover_block: Option<Place>,
    /// The date, the level, or the contact that is open, and how many were.
    value: Option<Value>,
    visit: usize,
    /// The inputs of the form of a contact, and of the address of a line.
    pub(super) inputs: Inputs,
    link_open: bool,
    /// Whether the form of a link showed in the last frame. A press beside the
    /// texts then only closes it.
    form_shown: Cell<bool>,
    /// Whether a list is open over that form.
    inner: Rc<Cell<bool>>,
    press: Option<Press>,
}

impl Editor {
    pub fn kept_places(&self) -> usize {
        self.blank_entries().count()
    }

    pub fn undo_steps(&self) -> usize {
        self.session.mark()
    }

    pub const fn edits_page(&self) -> bool {
        self.page.on
    }

    /// Whether the page takes edits: only the form mode of an open résumé that
    /// this window may write, with room for the page beside the panel.
    fn takes_page_edits(&self, window: &Window, cx: &Context<Self>) -> bool {
        !self.of_profile
            && self.conflict.is_none()
            && !self.is_frozen()
            && !self.is_coding(cx)
            && window.viewport_size().width >= WIDE
    }

    /// Turns the edits on the page on and off. Call it before a frame.
    pub(super) fn settle_page(&mut self, window: &Window, cx: &mut Context<Self>) {
        self.settle_rest(window);
        let on = self.takes_page_edits(window, cx);
        if on != self.page.on {
            self.page.on = on;
            if !on {
                self.drop_text();
                self.leave_page();
            }
            self.show_page(false, cx);
        }
    }

    /// The entries that the person emptied here, and that are still empty.
    fn blank_entries(&self) -> impl Iterator<Item = &Address> {
        let blanked = self.page.blanked.iter();
        blanked.filter(|address| is_entry_blank(self.session.resume(), address))
    }

    /// Lays the pages out again, with the place of each text when the person
    /// can edit there.
    pub(super) fn show_page(&mut self, to_top: bool, cx: &mut Context<Self>) {
        let open = self.page.open.as_ref();
        // A contact that the person empties keeps its line until the form goes.
        let contact = self.page.value.as_ref().and_then(Value::contact);
        let held = self.blank_entries().chain(contact);
        let request = Request {
            resume: Arc::new(self.session.resume().clone()),
            letter: self.letter_to_draw(),
            to_top,
            places: self.page.on,
            held: held.cloned().collect(),
            open: open.map(|open| (open.address.clone(), open.field.read(cx).text().clone())),
        };
        self.preview
            .update(cx, |preview, cx| preview.request(request, cx));
    }

    /// Another résumé shows, so nothing of the page is in use.
    pub(super) fn leave_page(&mut self) {
        self.hide_page_date();
        let on = self.page.on;
        self.page = PageText {
            on,
            ..PageText::default()
        };
    }

    /// Turns the edits off at once: no key gets in before the next frame.
    pub(super) fn close_page(&mut self, cx: &mut Context<Self>) {
        self.leave_page();
        self.page.on = false;
        self.show_page(false, cx);
    }

    fn repaint(&self, cx: &mut Context<Self>) {
        self.preview.update(cx, |_, cx| cx.notify());
        cx.notify();
    }

    /// The lines of the open text on the pages that show now.
    fn lines_of(&self, address: &Address, drawn: &Drawn, boxes: &[Bounds<Pixels>]) -> PageLines {
        let lines = drawn
            .texts
            .iter()
            .filter(|text| text.address == *address && !text.spot.stops.is_empty())
            .filter_map(|text| {
                let page = boxes.get(text.page)?;
                let scale = page.size.width / px(PAGE_WIDTH);
                let to = |value: f32| px(value * scale);
                let spot = &text.spot;
                Some(PageLine {
                    page: text.page,
                    row: spot.row,
                    area: Bounds::new(
                        page.origin + point(to(spot.x), to(spot.y)),
                        size(to(spot.width), to(spot.height)),
                    ),
                    stops: spot.stops.iter().map(|stop| (stop.0, to(stop.1))).collect(),
                    letters: to(spot.style.size),
                    space: to(spot.space),
                })
            });
        let lines = lines.collect();
        let printed = drawn.open.as_ref();
        let printed = printed.filter(|(open, _)| open == address);
        let printed = match printed {
            Some((_, text)) => text.clone(),
            None => opened_in(&drawn.resume, drawn.letter.as_deref(), address).unwrap_or_default(),
        };
        PageLines::new(&printed, !self.is_rich_text(address), lines)
    }

    /// The placeholders that a letter still has on a page.
    fn placeholders_on(&self, index: usize, cx: &gpui::App) -> Vec<Bounds<Pixels>> {
        if !self.shows_letter() {
            return Vec::new();
        }
        let preview = self.preview.read(cx);
        let body = Address::Letter(LetterField::Body);
        let lines = self.lines_of(&body, preview.drawn(), &preview.boxes().borrow());
        let boxes = lines.placeholders().into_iter();
        let here = boxes.filter(|(page, _)| *page == index);
        here.map(|(_, area)| area).collect()
    }

    /// Tells the open text where its letters are, once the pages have their
    /// place in the window.
    fn place_text(&self, cx: &mut gpui::App) {
        let Some(open) = &self.page.open else {
            return;
        };
        let preview = self.preview.read(cx);
        let lines = self.lines_of(&open.address, preview.drawn(), &preview.boxes().borrow());
        let is_new = preview
            .drawn()
            .open
            .as_ref()
            .is_some_and(|(address, text)| {
                *address == open.address && text == open.field.read(cx).text()
            });
        let scroll = preview.scroll().clone();
        open.field.update(cx, |field, _| {
            field.follow_page(lines);
            // An older page has no place for a letter that was just typed.
            if !is_new || !field.wants_view() {
                return;
            }
            let Some(caret) = field.page_caret() else {
                return;
            };
            field.is_in_view();
            let view = scroll.bounds();
            let over = view.top() + ROOM_ABOVE - caret.at.y;
            let under = caret.at.y + caret.height - (view.bottom() - ROOM_BELOW);
            let mut offset = scroll.offset();
            if over > px(0.0) {
                offset.y = (offset.y + over).min(px(0.0));
            } else if under > px(0.0) {
                offset.y -= under;
            }
            scroll.set_offset(offset);
        });
    }

    /// Opens a text of the page. Gives false when it has no place any more.
    pub fn open_text(
        &mut self,
        printed: &Printed,
        arrival: Arrival,
        by_pointer: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        self.end_text(false, window, cx);
        let resume = self.session.resume();
        let (place, address) = (&printed.spot.place, &printed.address);
        let Some(text) = self.opened_text(address).filter(|_| self.page.on) else {
            return false;
        };
        let one_line = !self.is_rich_text(address);
        let mode = PageMode {
            one_line,
            most: matches!(address, Address::SectionTitle(_)).then_some(LONGEST_TITLE),
            placeholders: *address == Address::Letter(LetterField::Body),
        };
        let label = words::label(resume, place.part, address);
        let name = (*address == Address::Name).then(|| read_name(resume));
        self.end_step();
        let name = name.map(|name| (name, self.session.mark()));
        let field = field_on_page(text, mode, label, window, cx);
        let events = cx.subscribe_in(&field, window, Self::on_page_event);
        self.page.at = Some((**place).clone());
        self.page.tabbed = false;
        self.page.quiet = by_pointer;
        self.page.open = Some(Open {
            place: (**place).clone(),
            address: address.clone(),
            field: field.clone(),
            one_line,
            name,
            by_pointer,
            _events: events,
        });
        self.place_text(cx);
        field.update(cx, |field, cx| {
            field.focus().focus(window, cx);
            match arrival {
                Arrival::Start => field.go_to_start(window, cx),
                Arrival::End => field.go_to_end(window, cx),
                Arrival::Point(at) => field.go_to_point(at, window, cx),
            }
        });
        self.show_page(false, cx);
        self.repaint(cx);
        true
    }

    /// Forgets the open text. What it wrote is in the résumé already.
    fn drop_text(&mut self) -> Option<Open> {
        let open = self.page.open.take()?;
        if std::mem::take(&mut self.page.link_open) {
            self.page.inputs.clear();
        }
        self.end_step();
        if is_entry_blank(self.session.resume(), &open.address) {
            self.page.blanked.push(open.address.clone());
        }
        Some(open)
    }

    /// Closes the open text. With `rests`, its block takes the focus back.
    pub fn end_text(&mut self, rests: bool, window: &mut Window, cx: &mut Context<Self>) {
        let Some(open) = self.drop_text() else {
            return;
        };
        if rests {
            self.page.quiet = open.by_pointer;
            self.focus_place(&open.place, window, cx);
        }
        self.show_page(false, cx);
        self.repaint(cx);
    }

    /// Gives a block the focus, at one of its texts. The pages stay where they
    /// are, because the person looks at that text already.
    fn focus_place(&mut self, place: &Place, window: &mut Window, cx: &mut Context<Self>) {
        self.page.at = Some(place.clone());
        let block = view::block_of(place);
        let stop = self.page.stops.get(&block);
        let focus = stop.unwrap_or(&self.focus).clone();
        self.page.resting = stop.is_some().then_some(block);
        self.page.reveal = false;
        focus.focus(window, cx);
        self.repaint(cx);
    }

    fn on_page_event(
        &mut self,
        field: &Entity<RichField>,
        event: &RichEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self
            .page
            .open
            .as_ref()
            .is_none_or(|open| open.field != *field)
        {
            return;
        }
        match event {
            RichEvent::Changed => self.write_page_text(window, cx),
            RichEvent::Left => {
                if !self.page.link_open && !field.read(cx).is_in_use(window) {
                    self.end_text(false, window, cx);
                }
            }
            RichEvent::Done => self.end_text(true, window, cx),
            RichEvent::Next(forward) => self.next_text(*forward, window, cx),
            RichEvent::Link => self.show_line_link(window, cx),
        }
    }

    fn write_page_text(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(open) = &self.page.open else {
            return;
        };
        let text = open.field.read(cx).text().clone();
        let address = open.address.clone();
        if let Address::Letter(field) = address {
            let changed = if open.one_line {
                self.write_letter_line(field, text.text(), window, cx)
            } else {
                self.write_letter_body(&text, window, cx)
            };
            if !changed {
                self.show_page(false, cx);
            }
            return;
        }
        let changed = match &open.name {
            // A résumé needs a name, so an emptied one never reaches it.
            Some((before, mark)) if goes_back(&address, text.text()) => {
                let (before, mark) = (before.clone(), *mark);
                self.session
                    .take_back(mark, |resume| write_name(resume, &before))
            }
            Some((before, _)) => {
                let family_first = family_name_first(self.session.resume());
                let name = split_retyped(text.text(), before, family_first);
                self.session
                    .edit(Instant::now(), |resume| write_name(resume, &name))
            }
            None if open.one_line => self.session.edit(Instant::now(), |resume| {
                write_line(resume, &address, text.text());
            }),
            None => self.session.edit(Instant::now(), |resume| {
                write_rich(resume, &address, &text);
            }),
        };
        if changed {
            self.changed(cx);
            self.refresh_inputs(window, cx);
        } else {
            // The page shows a letter that the document has no use for yet.
            self.show_page(false, cx);
        }
    }

    /// Whether the résumé holds what the open text says.
    fn holds_page_text(&self, open: &Open, cx: &gpui::App) -> bool {
        let resume = self.session.resume();
        let text = open.field.read(cx).text();
        if let Address::Letter(field) = open.address {
            return self.holds_letter_text(field, text);
        }
        if let Some((before, _)) = &open.name {
            let family_first = family_name_first(resume);
            let name = split_retyped(text.text(), before, family_first);
            return goes_back(&open.address, text.text()) || name == read_name(resume);
        }
        if open.one_line {
            return read_line(resume, &open.address).as_deref() == Some(text.text());
        }
        let stored = read_rich(resume, &open.address);
        stored.is_some_and(|stored| text.to_doc(Some(stored)) == *stored)
    }

    /// Shows what an undo, a redo, or a control changed in the open text.
    pub(super) fn follow_document(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let value = self.page.value.as_ref();
        if value.is_some_and(|value| self.read_text(value.address()).is_none()) {
            self.page.value = None;
            self.hide_page_date();
            self.page.inputs.clear();
            self.focus.focus(window, cx);
        }
        let Some(open) = &self.page.open else {
            return;
        };
        if self.holds_page_text(open, cx) {
            return;
        }
        let Some(text) = self.opened_text(&open.address) else {
            return self.end_text(false, window, cx);
        };
        let field = open.field.clone();
        field.update(cx, |field, cx| field.show_text(text, window, cx));
        self.show_page(false, cx);
        self.repaint(cx);
    }

    /// An undo in an emptied name first brings the stored name back.
    pub(super) fn undo_emptied_name(&mut self, window: &Window, cx: &mut Context<Self>) -> bool {
        let Some(open) = self.page.open.as_ref().filter(|open| open.name.is_some()) else {
            return false;
        };
        let stored = opened(self.session.resume(), &Address::Name).unwrap_or_default();
        if !goes_back(&Address::Name, open.field.read(cx).text().text())
            || goes_back(&Address::Name, stored.text())
        {
            return false;
        }
        let field = open.field.clone();
        field.update(cx, |field, cx| field.show_text(stored, window, cx));
        self.show_page(false, cx);
        self.repaint(cx);
        true
    }
}
