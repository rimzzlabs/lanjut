//! The printed values that are no text to type. A date and a level open a
//! list, and a contact opens its fields. All of them write through the same
//! session as the side panel.

use gpui::{
    Anchor, AnyElement, App, Context, Div, Focusable as _, InteractiveElement as _, IntoElement,
    KeyDownEvent, ParentElement as _, Pixels, Point, SharedString, Stateful,
    StatefulInteractiveElement as _, Styled as _, Window, div, point, prelude::FluentBuilder as _,
    px,
};
use gpui_component::{ActiveTheme as _, h_flex, input::Enter, v_flex};
use lanjut_core::layout::PAGE_WIDTH;
use lanjut_core::letter_words::LetterField;
use lanjut_core::links::is_unusable;
use lanjut_core::page_text::{Address, kind_of, read_line};
use lanjut_core::registry::SectionKind;
use lanjut_core::spot::Part;
use lanjut_core::{labels, styling};

use super::view::sides;
use super::{Editor, words};
use crate::copy::editor as copy;
use crate::editor::Input;
use crate::editor::dates::last as dates_last;
use crate::field::{Field, link_of};
use crate::menu::{self, OpenMenu, Row};
use crate::popup::Popup;
use crate::preview::Printed;
use crate::ui;
use crate::word::Word;

/// A list or a form needs this much room under its value.
const ROOM: Pixels = px(330.0);

/// The value whose list or form is open.
pub(super) struct Value {
    text: Printed,
    /// Each visit has a number, so a new list never starts as an old one.
    visit: usize,
    at: Point<Pixels>,
    anchor: Anchor,
    by_pointer: bool,
    /// The keyboard or the pointer is at the present item of an end date, when
    /// it is at no month and no year.
    at_present: bool,
    /// The text of a contact stays while the person empties it.
    has_label: bool,
}

impl Value {
    /// The contact whose form is open.
    pub fn contact(&self) -> Option<&Address> {
        let is_contact = self.text.spot.place.part == Part::Contact;
        is_contact.then_some(&self.text.address)
    }

    pub const fn address(&self) -> &Address {
        &self.text.address
    }
}

/// The key of the text that shows in place of a contact's address.
fn label_key(address: &Address) -> Option<String> {
    match address {
        Address::Header("email") => Some("email".into()),
        Address::Link(id) => Some(id.clone()),
        _ => None,
    }
}

/// The date of a letter opens a calendar.
fn is_day(address: &Address) -> bool {
    *address == Address::Letter(LetterField::Date)
}

impl Editor {
    /// Whether the person can use a text of the page. One control adds the
    /// first date of an entry that has none.
    pub fn is_offered(&self, text: &Printed) -> bool {
        text.spot.place.part != Part::End
            || !text.spot.stops.is_empty()
            || self.is_open_value(text)
            || words::has_date(self.resume(), &text.address)
    }

    /// Whether a form with inputs of the page is open.
    pub fn has_page_form(&self) -> bool {
        !self.page.inputs.is_empty()
    }

    pub(super) fn is_open_value(&self, text: &Printed) -> bool {
        self.shows_value(&text.address)
    }

    /// Whether the list or the form of this text is open.
    pub fn shows_value(&self, address: &Address) -> bool {
        let value = self.page.value.as_ref();
        value.is_some_and(|value| value.text.address == *address)
    }

    pub const fn has_open_value(&self) -> bool {
        self.page.value.is_some()
    }

    /// Where the list or the form that is open hangs.
    pub fn value_place(&self) -> Option<Point<Pixels>> {
        self.page.value.as_ref().map(|value| value.at)
    }

    /// Opens the list or the form of a printed value.
    pub fn open_value(
        &mut self,
        text: &Printed,
        by_pointer: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.end_text(false, window, cx);
        if !self.page.on || self.read_text(&text.address).is_none() {
            return;
        }
        let boxes = self.preview.read(cx).boxes().clone();
        let Some(page) = boxes.borrow().get(text.page).copied() else {
            return;
        };
        let scale = page.size.width / px(PAGE_WIDTH);
        let (left, right) = sides(text);
        let is_menu = text.spot.place.part.is_menu();
        let x = if is_menu { right } else { left };
        let top = page.origin + point(px(x * scale), px(text.spot.y * scale));
        let bottom = top + point(px(0.0), px(text.spot.height * scale));
        let is_low = crate::visible::area(window).bottom() - bottom.y < ROOM;
        let (at, anchor) = match (is_low, is_menu) {
            (true, true) => (top - point(px(0.0), px(4.0)), Anchor::BottomRight),
            (true, false) => (top - point(px(0.0), px(4.0)), Anchor::BottomLeft),
            (false, true) => (bottom + point(px(0.0), px(4.0)), Anchor::TopRight),
            (false, false) => (bottom + point(px(0.0), px(4.0)), Anchor::TopLeft),
        };
        let key = label_key(&text.address);
        let label = key.map(|key| styling::label_of(self.session.resume(), &key));
        self.end_step();
        self.page.at = Some((*text.spot.place).clone());
        self.page.visit += 1;
        self.page.quiet = by_pointer;
        self.page.value = Some(Value {
            text: text.clone(),
            visit: self.page.visit,
            at,
            anchor,
            by_pointer,
            at_present: false,
            has_label: label.is_some_and(|label| !label.is_empty()),
        });
        self.page.inputs.clear();
        if let Address::Entry {
            section,
            entry,
            key,
        } = &text.address
            && matches!(text.spot.place.part, Part::Start | Part::End)
        {
            self.show_page_date(section, entry, *key == "endDate", window);
            // The present item is the first one of its list.
            let is_present = self.is_present(&text.address);
            if let (Some(value), Some(open)) = (&mut self.page.value, &mut self.date_open)
                && *key == "endDate"
                && (is_present || open.at == Some(0))
            {
                value.at_present = true;
                open.at = None;
            }
        }
        if is_day(&text.address) {
            self.open_days(window, cx);
        }
        if text.spot.place.part == Part::Contact {
            // The form makes its fields, and the first one takes the focus.
            self.contact_form(window, cx);
            let first = match &text.address {
                Address::Link(id) => Field::LinkUrl(id.clone()),
                Address::Header(key) => Field::Header(key),
                _ => return,
            };
            if let Some((Input::Line(state), _)) = self.page.inputs.get(&first) {
                state.read(cx).focus_handle(cx).focus(window, cx);
            }
        }
        self.repaint(cx);
    }

    pub fn close_value(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(value) = self.page.value.take() else {
            return;
        };
        self.page.inputs.clear();
        self.hide_page_date();
        self.end_step();
        if value.contact().is_some() {
            self.show_page(false, cx);
        }
        self.page.quiet = value.by_pointer;
        self.focus_place(&value.text.spot.place, window, cx);
    }

    fn is_present(&self, address: &Address) -> bool {
        read_line(self.resume(), address).as_deref() == Some(lanjut_core::dates::PRESENT)
    }

    /// Checks or clears the present item of an end date.
    fn toggle_present(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(address) = self.page.value.as_ref().map(|value| &value.text.address) else {
            return;
        };
        let address = address.clone();
        let next = if self.is_present(&address) {
            ""
        } else {
            lanjut_core::dates::PRESENT
        };
        self.adjust(window, cx, |resume| {
            lanjut_core::page_text::write_line(resume, &address, next);
        });
    }

    /// The keys of a date list. The present item stands before the months.
    pub(super) fn on_page_date_key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let (Some(value), Some(open)) = (&mut self.page.value, &mut self.date_open) else {
            return;
        };
        let has_present = value.text.spot.place.part == Part::End;
        let key = event.keystroke.key.as_str();
        let (at, last) = (open.at, dates_last());
        let on_present = has_present && value.at_present && at.is_none();
        let goes_there = has_present
            && match key {
                "home" => true,
                "up" => at == Some(0),
                "down" => at == Some(last) || (at.is_none() && !on_present),
                _ => false,
            };
        if goes_there {
            value.at_present = true;
            open.at = None;
        } else if on_present && matches!(key, "enter" | "space") {
            self.toggle_present(window, cx);
        } else {
            return self.on_date_key(event, window, cx);
        }
        cx.stop_propagation();
        self.repaint(cx);
    }

    pub(super) fn list_of_dates(&self, address: &Address, cx: &mut Context<Self>) -> Stateful<Div> {
        let Address::Entry {
            section,
            entry,
            key,
        } = address
        else {
            return div().id("page-dates");
        };
        let end = *key == "endDate";
        let columns = self.date_columns(section, entry, end, cx);
        let popover = ui::popover(cx).id("page-dates").role(gpui::Role::Menu);
        if !end {
            return popover.child(columns);
        }
        let resume = self.session.resume();
        let present = self.is_present(address);
        let at = self.date_open.as_ref().and_then(|open| open.at);
        let value = self.page.value.as_ref();
        let is_here = at.is_none() && value.is_some_and(|value| value.at_present);
        let label =
            kind_of(resume, address).map_or(Word::Own(""), |kind| copy::section(kind).present);
        let row = h_flex()
            .id("present")
            .role(gpui::Role::MenuItemCheckBox)
            .aria_label(label)
            .h(px(32.0))
            .m(px(4.0))
            .px(px(8.0))
            .gap(px(8.0))
            .rounded(px(10.0))
            .text_size(px(14.0))
            .cursor_pointer()
            .when(is_here, |this| this.bg(cx.theme().accent))
            .child(div().flex_1().child(label))
            .children(present.then(|| ui::plain_icon("check", cx)))
            .on_mouse_move(cx.listener(|this, _, _, cx| {
                if let (Some(value), Some(open)) = (&mut this.page.value, &mut this.date_open)
                    && !(value.at_present && open.at.is_none())
                {
                    value.at_present = true;
                    open.at = None;
                    this.repaint(cx);
                }
            }))
            .on_click(cx.listener(|this, _, window, cx| this.toggle_present(window, cx)));
        popover.child(row).child(ui::separator(cx)).child(columns)
    }

    pub(super) fn list_of_levels(
        value: &Value,
        languages: bool,
        cx: &mut Context<Self>,
    ) -> OpenMenu {
        let levels: &'static [&'static str] = if languages {
            &labels::LANGUAGE_LEVELS
        } else {
            &labels::SKILL_LEVELS
        };
        let (reads, address, done) = (cx.entity(), value.text.address.clone(), cx.entity());
        let rows = move |cx: &App| -> Vec<Row> {
            let now = read_line(reads.read(cx).resume(), &address).unwrap_or_default();
            let row = |level: &&'static str| {
                let (editor, address, level) = (reads.clone(), address.clone(), *level);
                menu::item(level, move |window, cx| {
                    editor.update(cx, |this, cx| {
                        this.change(window, cx, |resume| {
                            lanjut_core::page_text::write_line(resume, &address, level);
                        });
                    });
                })
                .checked(now == level)
                .into()
            };
            levels.iter().map(row).collect()
        };
        let id = SharedString::from(format!("page-level-{}", value.visit));
        OpenMenu::new(id, value.at, value.anchor, rows, move |window, cx| {
            done.update(cx, |this, cx| this.close_value(window, cx));
        })
        .least(160.0)
    }

    /// The fields of the side panel behind one contact. They are inputs of
    /// their own, because the panel can show its own at the same time.
    pub(super) fn contact_form(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<Div> {
        let value = self.page.value.as_ref()?;
        let (address, has_label) = (value.text.address.clone(), value.has_label);
        std::mem::swap(&mut self.inputs, &mut self.page.inputs);
        let resume = self.session.resume();
        let title = words::kind(resume, Part::Contact, &address);
        let form = v_flex().w_full().gap(px(12.0));
        let form = match &address {
            Address::Header("city") => form
                .child(self.header_field("city", window, cx))
                .child(self.header_field("country", window, cx)),
            Address::Header(key) => form.child(self.header_field(key, window, cx)),
            Address::Link(id) => match link_of(self.resume(), id) {
                Some(link) => {
                    let inner = self.page.inner.clone();
                    form.child(self.link_row(&link, Some(inner), window, cx))
                }
                None => form,
            },
            _ => form,
        };
        let label = label_key(&address).filter(|_| has_label);
        let label = label.map(|key| {
            let state = self.line(Field::ContactLabel(key), "", window, cx);
            ui::form_field(words::SHOWN_TEXT, ui::field(&state, words::SHOWN_TEXT, cx))
        });
        std::mem::swap(&mut self.inputs, &mut self.page.inputs);
        Some(
            ui::popover(cx)
                .w(px(320.0))
                .p(px(16.0))
                .gap(px(12.0))
                .child(ui::label(title))
                .child(form.children(label))
                .capture_action(cx.listener(|this, _: &Enter, window, cx| {
                    cx.stop_propagation();
                    this.submit_contact(window, cx);
                })),
        )
    }

    /// Enter closes the form. An address that nobody can open stays, and shows
    /// its error once the field loses the focus.
    pub(super) fn submit_contact(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let value = self.page.value.as_ref();
        let wrong = value.is_some_and(|value| match &value.text.address {
            Address::Link(id) => link_of(self.resume(), id).is_some_and(|link| is_unusable(&link)),
            _ => false,
        });
        if let Some(Address::Link(id)) = value.map(|value| &value.text.address)
            && wrong
        {
            self.left_links.insert(id.clone());
            self.focus.focus(window, cx);
            self.repaint(cx);
        } else {
            self.close_value(window, cx);
        }
    }

    pub(super) fn value_popup(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let value = self.page.value.as_ref()?;
        let address = &value.text.address;
        if value.text.spot.place.part == Part::Level {
            let languages = kind_of(self.resume(), address) == Some(SectionKind::Languages);
            return Some(Self::list_of_levels(value, languages, cx).into_any_element());
        }
        let is_contact = value.text.spot.place.part == Part::Contact;
        let is_day = is_day(address);
        let (editor, content, address) = (cx.entity(), cx.entity(), address.clone());
        let id = SharedString::from(format!("page-value-{}", value.visit));
        let popup = Popup::new(id)
            .at(value.at)
            .anchor(value.anchor)
            .open(true)
            .on_open_change(move |open, window, cx| {
                // The list of the platforms opens over the form.
                if !open && !editor.read(cx).page.inner.get() {
                    editor.update(cx, |this, cx| this.close_value(window, cx));
                }
            })
            .content(move |window, cx| {
                content.update(cx, |this, cx| {
                    if is_day {
                        div().children(this.days()).into_any_element()
                    } else if is_contact {
                        this.contact_form(window, cx)
                            .unwrap_or_else(div)
                            .into_any_element()
                    } else {
                        this.list_of_dates(&address, cx).into_any_element()
                    }
                })
            });
        let keys = cx.entity();
        let popup = if is_contact || is_day {
            popup.focuses_itself()
        } else {
            popup.on_key(move |event, window, cx| {
                keys.update(cx, |this, cx| this.on_page_date_key(event, window, cx));
            })
        };
        Some(popup.into_any_element())
    }

    /// The list, the form, or the link that is open beside its text.
    pub(super) fn beside(&self, window: &Window, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let popup = self.value_popup(cx);
        // The pages stay where they are while it is open, and a click there
        // only closes it.
        let shield = popup.is_some();
        let shield = shield.then(|| div().absolute().inset_0().occlude().into_any_element());
        shield
            .into_iter()
            .chain(popup)
            .chain(self.line_link(window, cx))
            .collect()
    }
}
