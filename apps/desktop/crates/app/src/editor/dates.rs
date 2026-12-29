//! The start and the end of an entry: a menu of months and years for each, and
//! a box for work that still goes on.

use std::rc::Rc;

use gpui::{
    Anchor, Context, Div, InteractiveElement as _, IntoElement, ParentElement as _, SharedString,
    StatefulInteractiveElement as _, Styled as _, Window, div, px,
};
use gpui_component::{
    ActiveTheme as _, Disableable as _, checkbox::Checkbox, h_flex, popover::Popover, v_flex,
};
use lanjut_core::dates::{MONTHS, from_parts, month_and_year};
use lanjut_core::model::{Entry, Resume};
use lanjut_core::{edit, sections};

use super::Editor;
use super::entries::Place;
use crate::copy::editor::{self as copy, dates as text};
use crate::ui::{self, Look};

type Pick = Rc<dyn Fn(&mut Resume, &str)>;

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

impl Editor {
    pub fn show_dates(
        &mut self,
        open: Option<(String, bool)>,
        section: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // The entry goes to its place once the date is chosen, not at each
        // click in the menu.
        if let Some((entry, _)) = self.date_open.take()
            && open.is_none()
        {
            self.adjust(window, cx, |resume| {
                sections::place_by_date(resume, section, &entry);
            });
        }
        // Near the bottom of the window the menu opens over the button.
        let room = window.viewport_size().height - window.mouse_position().y;
        self.date_above = room < px(290.0);
        self.date_open = open;
        cx.notify();
    }

    fn date_column(
        &self,
        id: &'static str,
        width: f32,
        options: Vec<(String, SharedString)>,
        chosen: Option<&str>,
        pick: &Pick,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let hover = cx.theme().accent;
        let rows = options.into_iter().map(|(value, label)| {
            let (on, pick) = (chosen == Some(value.as_str()), pick.clone());
            h_flex()
                .id(SharedString::from(value.clone()))
                .role(gpui::Role::MenuItemRadio)
                .aria_label(label.clone())
                .h(px(32.0))
                .flex_none()
                .pl(px(8.0))
                .pr(px(8.0))
                .gap(px(8.0))
                .rounded(px(10.0))
                .text_size(px(14.0))
                .cursor_pointer()
                .hover(move |this| this.bg(hover))
                .child(div().flex_1().min_w_0().truncate().child(label))
                .children(on.then(|| ui::plain_icon("check", cx)))
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.adjust(window, cx, |resume| pick(resume, &value));
                }))
        });
        v_flex()
            .id(id)
            .w(px(width))
            .max_h(px(256.0))
            .p(px(4.0))
            .overflow_y_scroll()
            .children(rows)
    }

    fn date_menu(
        &self,
        section: &str,
        entry: &str,
        end: bool,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let read = move |resume: &Resume, section: &str, entry: &str| {
            let section = resume.sections.iter().find(|other| other.id == section);
            let entry =
                section.and_then(|section| section.entries.iter().find(|other| other.id == entry));
            entry.map_or_else(String::new, |entry| entry.fields.plain(key(end)).to_owned())
        };
        let value = read(self.resume(), section, entry);
        let (month, year) = month_and_year(&value);
        let write = {
            let (section, entry) = (section.to_owned(), entry.to_owned());
            move |resume: &mut Resume, month: Option<&str>, year: Option<&str>| {
                let value = read(resume, &section, &entry);
                let (old_month, old_year) = month_and_year(&value);
                let next = from_parts(month.or(old_month), year.or(old_year));
                edit::set_plain(resume, (&section, &entry), key(end), &next);
            }
        };
        let months = MONTHS.iter().zip(text::MONTHS);
        let months = months.map(|(value, name)| ((*value).to_owned(), name.into()));
        let years = years().into_iter().map(|year| (year.clone(), year.into()));
        let by_month = write.clone();
        ui::popover(cx)
            .flex_row()
            .child(self.date_column(
                "months",
                144.0,
                months.collect(),
                month,
                &(Rc::new(move |resume: &mut Resume, month: &str| {
                    by_month(resume, Some(month), None);
                }) as Pick),
                cx,
            ))
            .child(div().w(px(1.0)).flex_none().bg(cx.theme().border))
            .child(self.date_column(
                "years",
                96.0,
                years.collect(),
                year,
                &(Rc::new(move |resume: &mut Resume, year: &str| {
                    write(resume, None, Some(year));
                }) as Pick),
                cx,
            ))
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
        let open = self.date_open == Some((entry.id.clone(), end));
        let (editor, menu) = (cx.entity(), cx.entity());
        let (section, entry) = (place.section.to_owned(), entry.id.clone());
        let (in_section, in_entry) = (section.clone(), entry.clone());
        Popover::new(SharedString::from(format!("menu-{id}")))
            .appearance(false)
            .anchor(if self.date_above {
                Anchor::BottomLeft
            } else {
                Anchor::TopLeft
            })
            .offset(px(4.0))
            .open(open)
            .trigger_style(gpui::StyleRefinement::default().w_full())
            .on_open_change(move |open, window, cx| {
                let next = open.then(|| (entry.clone(), end));
                editor.update(cx, |this, cx| this.show_dates(next, &section, window, cx));
            })
            .trigger(trigger)
            .content(move |_, _, cx| {
                menu.update(cx, |this, cx| {
                    this.date_menu(&in_section, &in_entry, end, cx)
                })
            })
    }

    pub(super) fn dates(
        &mut self,
        place: Place<'_>,
        entry: &Entry,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let present = entry.fields.plain("endDate") == text::PRESENT;
        let end = if present {
            ui::button("present", Look::Outline, cx)
                .w_full()
                .disabled(true)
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
                Checkbox::new(SharedString::from(format!("present-{}", entry.id)))
                    .label(label)
                    .checked(present)
                    .on_click(cx.listener(move |this, checked: &bool, window, cx| {
                        let value = if *checked { text::PRESENT } else { "" };
                        this.change(window, cx, |resume| {
                            edit::set_plain(resume, (&section, &id), "endDate", value);
                            sections::place_by_date(resume, &section, &id);
                        });
                    })),
            )
    }
}
