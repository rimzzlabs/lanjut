//! The start and the end of an entry: a menu of months and years for each, and
//! a box for work that still goes on.

use gpui::{
    Anchor, Context, Div, InteractiveElement as _, IntoElement, KeyDownEvent, ParentElement as _,
    ScrollHandle, SharedString, StatefulInteractiveElement as _, Styled as _, Window, div,
    prelude::FluentBuilder as _, px,
};
use gpui_component::{ActiveTheme as _, h_flex, v_flex};
use lanjut_core::dates::{MONTHS, PRESENT, from_parts, month_and_year};
use lanjut_core::model::{Entry, Section};
use lanjut_core::{edit, sections};

use super::Editor;
use super::entries::Place;
use crate::check_box::CheckBox;
use crate::copy::editor::{self as copy, dates as text};
use crate::popup::Popup;
use crate::ui::{self, Look};

const FIRST_YEAR: i16 = 1970;

fn years() -> Vec<String> {
    let now = jiff::Timestamp::now().to_string();
    let now = now.get(..4).and_then(|year| year.parse().ok());
    (FIRST_YEAR..=now.unwrap_or(FIRST_YEAR))
        .rev()
        .map(|year| year.to_string())
        .collect()
}

const fn key(end: bool) -> &'static str {
    if end { "endDate" } else { "startDate" }
}

/// The last row of a date menu.
pub(super) fn last() -> usize {
    MONTHS.len() + years().len() - 1
}

/// The date menu that is open.
pub struct Open {
    section: String,
    entry: String,
    end: bool,
    /// The page opened it, and not the side panel.
    on_page: bool,
    /// The date as the menu opened.
    before: String,
    /// It opens over its button, and not under it.
    above: bool,
    /// The entries stay in this order until the date is chosen, and do not move
    /// at each click in the menu.
    order: Vec<String>,
    /// The row that the keyboard or the pointer is at: the months, then the
    /// years.
    pub at: Option<usize>,
    scroll: [ScrollHandle; 2],
}

/// The row that a key goes to among `count` rows. The ends meet.
fn step(key: &str, at: Option<usize>, count: usize) -> Option<usize> {
    let last = count - 1;
    Some(match key {
        "home" => 0,
        "end" => last,
        "down" => at.filter(|at| *at < last).map_or(0, |at| at + 1),
        "up" => at.filter(|at| *at > 0).map_or(last, |at| at - 1),
        _ => return None,
    })
}

fn ids(section: &Section) -> Vec<String> {
    let ids = section.entries.iter().map(|entry| entry.id.clone());
    ids.collect()
}

impl Editor {
    /// The date menu of the side panel, while it is open.
    fn panel_date(&self) -> Option<&Open> {
        self.date_open.as_ref().filter(|open| !open.on_page)
    }

    /// The section with its entries in the order of the form.
    pub(super) fn in_form_order(&self, section: &Section) -> Section {
        let mut section = section.clone();
        sections::sort_by_date(&mut section);
        let open = self.panel_date();
        if let Some(open) = open.filter(|open| open.section == section.id) {
            let place = |id: &str| open.order.iter().position(|other| other == id);
            section.entries.sort_by_key(|entry| place(&entry.id));
        }
        section
    }

    /// The entries in the form while a date menu is open.
    pub(crate) fn shown_dates(&self) -> Option<Vec<String>> {
        let open = self.panel_date()?;
        Some(self.form_order(&open.section))
    }

    fn form_order(&self, section: &str) -> Vec<String> {
        let sections = &self.resume().sections;
        let section = sections.iter().find(|other| other.id == section);
        section.map_or_else(Vec::new, |section| ids(&self.in_form_order(section)))
    }

    /// Follows an entry that went to another place.
    fn follow(&self, section: &str, entry: &str, before: &[String], cx: &mut Context<Self>) {
        if self.form_order(section) != before {
            self.scroll_to(entry, false, cx);
        }
    }

    pub fn show_dates(
        &mut self,
        open: Option<(String, bool)>,
        section: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(before) = self.date_open.take_if(|open| !open.on_page)
            && self.date_of(&before.section, &before.entry, before.end) != before.before
        {
            self.adjust(window, cx, |resume| {
                sections::place_by_date(resume, &before.section, &before.entry);
            });
            self.follow(&before.section, &before.entry, &before.order, cx);
        }
        self.date_open = open.map(|(entry, end)| self.date_state(section, entry, end, window));
        self.repaint(cx);
    }

    fn date_state(&self, section: &str, entry: String, end: bool, window: &Window) -> Open {
        let value = self.date_of(section, &entry, end);
        let month = month_and_year(&value).0;
        let chosen = MONTHS.iter().position(|name| Some(*name) == month);
        // Near the bottom of the window the menu opens over the button.
        let room = crate::visible::area(window).bottom() - window.mouse_position().y;
        let by_key = window.last_input_was_keyboard();
        Open {
            order: self.form_order(section),
            section: section.to_owned(),
            before: value,
            entry,
            end,
            on_page: false,
            above: !by_key && room < px(290.0),
            at: chosen.or(by_key.then_some(0)),
            scroll: Default::default(),
        }
    }

    /// Opens the same menu for a date on the page. There an entry never moves,
    /// as on the web.
    pub(super) fn show_page_date(
        &mut self,
        section: &str,
        entry: &str,
        end: bool,
        window: &Window,
    ) {
        let open = self.date_state(section, entry.to_owned(), end, window);
        self.date_open = Some(Open {
            on_page: true,
            ..open
        });
    }

    pub(super) fn hide_page_date(&mut self) {
        self.date_open.take_if(|open| open.on_page);
    }

    fn date_of(&self, section: &str, entry: &str, end: bool) -> String {
        let section = self
            .resume()
            .sections
            .iter()
            .find(|other| other.id == section);
        let entry =
            section.and_then(|section| section.entries.iter().find(|other| other.id == entry));
        entry.map_or_else(String::new, |entry| entry.fields.plain(key(end)).to_owned())
    }

    /// Writes the month or the year of a row, and keeps the other one.
    fn pick_date(&mut self, row: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(open) = &self.date_open else {
            return;
        };
        let (section, entry, end) = (open.section.clone(), open.entry.clone(), open.end);
        let value = self.date_of(&section, &entry, end);
        // Work that still goes on has no month and no year to keep.
        let value = if value == PRESENT { "" } else { &value };
        let (month, year) = month_and_year(value);
        let next = match row.checked_sub(MONTHS.len()) {
            None => from_parts(Some(MONTHS[row]), year),
            Some(row) => {
                let years = years();
                from_parts(month, years.get(row).map(String::as_str))
            }
        };
        self.adjust(window, cx, |resume| {
            edit::set_plain(resume, (&section, &entry), key(end), &next);
        });
    }

    pub(super) fn on_date_key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(open) = &mut self.date_open else {
            return;
        };
        let pressed = event.keystroke.key.as_str();
        let months = MONTHS.len();
        if let Some(to) = step(pressed, open.at, months + years().len()) {
            open.at = Some(to);
            match to.checked_sub(months) {
                None => open.scroll[0].scroll_to_item(to),
                Some(year) => open.scroll[1].scroll_to_item(year),
            }
        } else if let ("enter" | "space", Some(at)) = (pressed, open.at) {
            self.pick_date(at, window, cx);
        } else {
            return;
        }
        cx.stop_propagation();
        self.repaint(cx);
    }

    /// The months, or the years after them.
    fn date_column(
        &self,
        column: usize,
        width: f32,
        options: Vec<SharedString>,
        chosen: Option<usize>,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let open = self.date_open.as_ref();
        let at = open.and_then(|open| open.at);
        let scroll = open.map(|open| open.scroll[column].clone());
        let first = column * MONTHS.len();
        let rows = options.into_iter().enumerate().map(|(index, label)| {
            let row = first + index;
            let on = chosen == Some(index);
            h_flex()
                .id(row)
                .role(gpui::Role::MenuItemRadio)
                .aria_label(label.clone())
                .aria_selected(on)
                .h(px(32.0))
                .flex_none()
                .pl(px(8.0))
                .pr(px(8.0))
                .gap(px(8.0))
                .rounded(px(10.0))
                .text_size(px(14.0))
                .cursor_pointer()
                .when(at == Some(row), |this| this.bg(cx.theme().accent))
                .child(div().flex_1().min_w_0().truncate().child(label))
                .children(on.then(|| ui::plain_icon("check", cx)))
                .on_mouse_move(cx.listener(move |this, _, _, cx| {
                    if let Some(open) = &mut this.date_open
                        && open.at != Some(row)
                    {
                        open.at = Some(row);
                        this.repaint(cx);
                    }
                }))
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.pick_date(row, window, cx);
                }))
        });
        let rows: Vec<_> = rows.collect();
        v_flex()
            .id(if column == 0 { "months" } else { "years" })
            .w(px(width))
            .max_h(px(256.0))
            .p(px(4.0))
            .overflow_y_scroll()
            .when_some(scroll, |this, scroll| this.track_scroll(&scroll))
            .children(rows)
    }

    fn date_menu(
        &self,
        section: &str,
        entry: &str,
        end: bool,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        ui::popover(cx)
            .id("dates")
            .role(gpui::Role::Menu)
            .child(self.date_columns(section, entry, end, cx))
    }

    /// The months and the years of a date.
    pub(super) fn date_columns(
        &self,
        section: &str,
        entry: &str,
        end: bool,
        cx: &mut Context<Self>,
    ) -> Div {
        let value = self.date_of(section, entry, end);
        let (month, year) = month_and_year(&value);
        let years = years();
        let month = MONTHS.iter().position(|name| Some(*name) == month);
        let year = years.iter().position(|name| Some(name.as_str()) == year);
        let months = text::MONTHS.map(SharedString::from).to_vec();
        let years = years.into_iter().map(SharedString::from).collect();
        div()
            .flex()
            .flex_row()
            .child(self.date_column(0, 144.0, months, month, cx))
            .child(div().w(px(1.0)).flex_none().bg(cx.theme().border))
            .child(self.date_column(1, 96.0, years, year, cx))
    }

    fn date_button(
        &self,
        place: Place<'_>,
        entry: &Entry,
        end: bool,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let value = entry.fields.plain(key(end)).to_owned();
        let (label, placeholder) = if end {
            (text::END, text::END_PLACEHOLDER)
        } else {
            (text::START, text::START_PLACEHOLDER)
        };
        let quiet = cx.theme().muted_foreground;
        let shown = if value.is_empty() {
            div().text_color(quiet).child(placeholder)
        } else {
            div().child(SharedString::from(value))
        };
        let id = SharedString::from(format!("{}-{}", key(end), entry.id));
        let trigger = ui::button(id.clone(), Look::Outline, cx)
            .w_full()
            .accessibility_label(label)
            .child(
                ui::content()
                    .w_full()
                    .justify_between()
                    .font_weight(gpui::FontWeight::NORMAL)
                    .child(shown)
                    .child(ui::quiet_icon("caret-down", cx)),
            );
        let menu_open = self.panel_date();
        let menu_open = menu_open.filter(|open| open.entry == entry.id && open.end == end);
        let (open, above) = (
            menu_open.is_some(),
            menu_open.is_some_and(|open| open.above),
        );
        let (editor, menu, keys) = (cx.entity(), cx.entity(), cx.entity());
        let (section, entry) = (place.section.to_owned(), entry.id.clone());
        let (in_section, in_entry) = (section.clone(), entry.clone());
        Popup::new(SharedString::from(format!("menu-{id}")))
            .anchor(if above {
                Anchor::BottomLeft
            } else {
                Anchor::TopLeft
            })
            .gap(4.0)
            .open(open)
            .wide()
            .on_open_change(move |open, window, cx| {
                let next = open.then(|| (entry.clone(), end));
                editor.update(cx, |this, cx| this.show_dates(next, &section, window, cx));
            })
            .trigger(trigger)
            .on_key(move |event, window, cx| {
                keys.update(cx, |this, cx| this.on_date_key(event, window, cx));
            })
            .content(move |_, cx| {
                menu.update(cx, |this, cx| {
                    this.date_menu(&in_section, &in_entry, end, cx)
                })
            })
    }

    /// Marks an entry as still going on.
    pub(crate) fn set_present(
        &mut self,
        section: &str,
        id: &str,
        present: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let value = if present { PRESENT } else { "" };
        let before = self.form_order(section);
        self.change(window, cx, |resume| {
            edit::set_plain(resume, (section, id), "endDate", value);
            sections::place_by_date(resume, section, id);
        });
        self.follow(section, id, &before, cx);
    }

    pub(super) fn dates(
        &mut self,
        place: Place<'_>,
        entry: &Entry,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let present = entry.fields.plain("endDate") == PRESENT;
        let end = if present {
            ui::enabled(ui::button("present", Look::Outline, cx), false)
                .w_full()
                .child(
                    ui::content()
                        .w_full()
                        .font_weight(gpui::FontWeight::NORMAL)
                        .text_color(cx.theme().muted_foreground)
                        .child(text::PRESENT),
                )
                .into_any_element()
        } else {
            self.date_button(place, entry, true, cx).into_any_element()
        };
        let (section, id) = (place.section.to_owned(), entry.id.clone());
        let editor = cx.entity();
        let label = copy::section(place.kind).present;
        v_flex()
            .w_full()
            .gap(px(12.0))
            .child(
                h_flex()
                    .w_full()
                    .items_start()
                    .gap(px(12.0))
                    .child(
                        ui::form_field(text::START, self.date_button(place, entry, false, cx))
                            .flex_1(),
                    )
                    .child(
                        div()
                            .mt(px(48.0))
                            .w(px(8.0))
                            .h(px(1.0))
                            .flex_none()
                            .bg(cx.theme().muted_foreground),
                    )
                    .child(ui::form_field(text::END, end).flex_1()),
            )
            .child(
                // As wide as its words, or a click far beside them would count.
                h_flex().child(
                    CheckBox::new(
                        SharedString::from(format!("present-{}", entry.id)),
                        label,
                        present,
                    )
                    .labeled()
                    .on_change(move |checked, window, cx| {
                        editor.update(cx, |this, cx| {
                            this.set_present(&section, &id, checked, window, cx);
                        });
                    }),
                ),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_arrows_go_through_the_months_and_then_the_years() {
        assert_eq!(step("down", None, 70), Some(0));
        assert_eq!(step("down", Some(11), 70), Some(12));
        assert_eq!(step("down", Some(69), 70), Some(0));
        assert_eq!(step("up", Some(0), 70), Some(69));
        assert_eq!(step("home", Some(30), 70), Some(0));
        assert_eq!(step("end", None, 70), Some(69));
        assert_eq!(step("x", Some(3), 70), None);
    }
}
