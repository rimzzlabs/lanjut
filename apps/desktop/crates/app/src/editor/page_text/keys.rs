//! Where the keys go on the page while no text is open, and from one text to
//! the next.

use gpui::{Context, KeyDownEvent, Window};
use lanjut_core::page_text::{Address, block_stop, is_printed_empty, read_line, read_rich};
use lanjut_core::spot::Place;

use super::{Arrival, Editor, view};
use crate::preview::Printed;

impl Editor {
    /// The texts of the pages in reading order, each one once.
    pub(super) fn reading_order(&self, cx: &gpui::App) -> Vec<Printed> {
        self.offered(&self.preview.read(cx).drawn().texts)
    }

    pub(super) fn offered(&self, drawn: &[Printed]) -> Vec<Printed> {
        let mut texts: Vec<Printed> = Vec::new();
        for text in drawn {
            if !texts.iter().any(|other| other.address == text.address) && self.is_offered(text) {
                texts.push(text.clone());
            }
        }
        texts
    }

    /// Goes on to the text after or before the one in use, through dates too.
    pub(super) fn next_text(&mut self, forward: bool, window: &mut Window, cx: &mut Context<Self>) {
        let texts = self.reading_order(cx);
        let now = self.page.open.as_ref().map(|open| &open.place);
        let now = now.or(self.page.at.as_ref());
        let at = texts.iter().position(|text| Some(&*text.spot.place) == now);
        let next = match (at, forward) {
            (Some(at), true) => texts.get(at + 1),
            (Some(at), false) => at.checked_sub(1).and_then(|at| texts.get(at)),
            (None, _) => None,
        };
        let Some(next) = next.cloned() else {
            self.end_text(true, window, cx);
            self.page.tabbed = false;
            return if forward {
                window.focus_next(cx);
            } else {
                window.focus_prev(cx);
            };
        };
        if next.spot.place.part.is_typed() {
            self.open_text(&next, Arrival::Start, false, window, cx);
        } else {
            self.end_text(false, window, cx);
            self.page.quiet = false;
            self.focus_place(&next.spot.place, window, cx);
            self.page.tabbed = true;
            self.page.reveal = true;
        }
    }

    /// The text of a block that has the focus: the first one when the focus
    /// comes from another block. Nothing when that text left the page. The
    /// résumé says so, because the page that shows can be older.
    pub(super) fn rest_in(&self, block: &Place, texts: &[Printed]) -> Option<usize> {
        let now = self.page.at.as_ref();
        let Some(now) = now.filter(|now| view::block_of(now) == *block) else {
            return Some(0);
        };
        let mut texts = texts.iter();
        texts.position(|text| *text.spot.place == *now && self.is_shown(text))
    }

    /// Whether the résumé has something at a text of the page.
    fn is_shown(&self, text: &Printed) -> bool {
        let (resume, part) = (self.resume(), text.spot.place.part);
        if read_line(resume, &text.address).is_none() && read_rich(resume, &text.address).is_none()
        {
            return false;
        }
        // The line of a location stays for its country.
        let country = text.address == Address::Header("city")
            && !is_printed_empty(resume, &Address::Header("country"));
        part.is_menu()
            || part.has_placeholder()
            || country
            || !is_printed_empty(resume, &text.address)
    }

    /// An arrow key makes another text of the block the current one.
    fn rest_at(&mut self, text: &Printed, cx: &mut Context<Self>) {
        self.page.at = Some((*text.spot.place).clone());
        self.page.quiet = false;
        self.page.tabbed = false;
        self.page.reveal = true;
        self.repaint(cx);
    }

    /// Tab in a block that has the focus. After Tab came here from an open
    /// text it goes on text by text, and else to the next block.
    pub(super) fn tab_in_block(
        &mut self,
        forward: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.settle_rest(window);
        if self.page.tabbed {
            self.next_text(forward, window, cx);
        } else {
            cx.propagate();
        }
    }

    /// The keys of a block while none of its texts is open.
    pub(super) fn on_block_key(
        &mut self,
        block: &Place,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let stroke = &event.keystroke;
        let held = stroke.modifiers;
        self.settle_rest(window);
        let texts = self.texts_of(block, &self.preview.read(cx).drawn().texts);
        let key = stroke.key.as_str();
        if held.control || held.alt || held.platform {
            return;
        }
        let Some(at) = self.rest_in(block, &texts) else {
            // The text is gone, so no key may reach another one. An arrow
            // finds the way back to the texts.
            if !held.shift
                && block_stop(key, texts.len(), 0).is_some()
                && let Some(first) = texts.first()
            {
                cx.stop_propagation();
                self.rest_at(first, cx);
            }
            return;
        };
        let Some(text) = texts.get(at).cloned() else {
            return;
        };
        let part = text.spot.place.part;
        let opens = match key {
            "enter" => true,
            "space" => !part.is_typed(),
            "down" => part.is_menu(),
            _ => false,
        };
        if opens {
            cx.stop_propagation();
            if part.is_typed() {
                self.open_text(&text, Arrival::Start, false, window, cx);
            } else {
                self.open_value(&text, false, window, cx);
            }
            return;
        }
        if !held.shift
            && let Some(next) = block_stop(key, texts.len(), at)
        {
            cx.stop_propagation();
            return self.rest_at(&texts[next], cx);
        }
        // The first letter opens the text and goes into it.
        let letter = stroke.key_char.as_deref().filter(|letter| {
            part.is_typed() && !letter.is_empty() && !letter.chars().any(char::is_control)
        });
        if let Some(letter) = letter {
            cx.stop_propagation();
            if self.open_text(&text, Arrival::End, false, window, cx)
                && let Some(open) = &self.page.open
            {
                let field = open.field.clone();
                field.update(cx, |field, cx| field.type_text(letter, window, cx));
            }
        }
    }
}
