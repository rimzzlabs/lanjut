//! The calendar of the date of a letter, over the two quick choices: today, and
//! no date. Its words and the first day of its week are those of the language
//! of the app.

use std::sync::LazyLock;

use gpui::{
    Context, EventEmitter, FocusHandle, InteractiveElement as _, IntoElement, KeyDownEvent,
    ParentElement as _, Render, SharedString, StatefulInteractiveElement as _, Styled as _, Window,
    div, prelude::FluentBuilder as _, px,
};
use gpui_component::{ActiveTheme as _, h_flex, v_flex};
use jiff::ToSpan as _;
use jiff::civil::Date;
use lanjut_core::letter::today;
use lanjut_core::letter_words::letter_date;

use crate::copy::{self, letter as text};
use crate::glow::glow;
use crate::over::Over;
use crate::ui::outline::{Line, line};
use crate::ui::{self, Look};
use crate::{moving, theme};

const CELL: f32 = 32.0;

struct Words {
    language: &'static str,
    /// The days from Sunday to the first day of a week.
    first: i8,
    before: &'static str,
    after: &'static str,
    months: Vec<&'static str>,
    days: Vec<&'static str>,
}

/// Each line is a language, as `scripts/generate-calendar.ts` writes it.
static WORDS: LazyLock<Vec<Words>> = LazyLock::new(|| {
    let lines = include_str!("calendar_words.txt").lines();
    let words = lines.filter_map(|line| {
        let mut words = line.split('\t');
        Some(Words {
            language: words.next()?,
            first: words.next()?.parse().ok()?,
            before: words.next()?,
            after: words.next()?,
            months: words.by_ref().take(12).collect(),
            days: words.collect(),
        })
    });
    words.collect()
});

fn words(language: &str) -> &'static Words {
    let mut all = WORDS.iter();
    all.find(|words| words.language == language)
        .unwrap_or(&WORDS[0])
}

impl Words {
    fn caption(&self, month: Date) -> String {
        let name = self.months[usize::from(month.month().unsigned_abs()) - 1];
        let year = month.year();
        if self.language == "zh" {
            return format!("{year}年{}月", month.month());
        }
        format!("{name} {year}")
    }

    /// The first day of the week that a day is in.
    fn week_of(&self, day: Date) -> Option<Date> {
        let from_sunday = day.weekday().to_sunday_zero_offset();
        let back = (from_sunday - self.first).rem_euclid(7);
        day.checked_sub(i64::from(back).days()).ok()
    }

    /// The weeks that a month touches, with the days of its neighbors.
    fn weeks(&self, month: Date) -> Vec<Vec<Date>> {
        let last = month.last_of_month();
        let mut weeks = Vec::new();
        let mut start = self.week_of(month.first_of_month());
        while let Some(first) = start.filter(|first| *first <= last) {
            let week = (0..7).filter_map(|day| first.checked_add(i64::from(day).days()).ok());
            weeks.push(week.collect());
            start = first.checked_add(7.days()).ok();
        }
        weeks
    }
}

/// The day that a key goes to.
fn step(words: &Words, day: Date, key: &str, shift: bool) -> Option<Date> {
    let by = match key {
        "left" => (-1).days(),
        "right" => 1.day(),
        "up" => (-7).days(),
        "down" => 7.days(),
        "home" => return words.week_of(day),
        "end" => return words.week_of(day)?.checked_add(6.days()).ok(),
        "pageup" if shift => (-1).years(),
        "pagedown" if shift => 1.year(),
        "pageup" => (-1).months(),
        "pagedown" => 1.month(),
        _ => return None,
    };
    day.checked_add(by).ok()
}

/// The day that the person chose, as a letter stores it. Empty for no date.
pub struct Chosen(pub String);

pub struct DayCalendar {
    chosen: Option<Date>,
    /// The day that the keyboard is at.
    at: Date,
    /// A day of the month that shows.
    month: Date,
    today: Date,
    pub focus: FocusHandle,
}

impl EventEmitter<Chosen> for DayCalendar {}

impl DayCalendar {
    /// Opens at the chosen day, or at today.
    pub fn new(value: &str, cx: &Context<Self>) -> Self {
        let today = today().parse().unwrap_or(Date::MIN);
        // `letter_date` knows what a stored day looks like.
        let is_day = !letter_date("en", value).is_empty();
        let chosen = value.parse().ok().filter(|_| is_day);
        let at = chosen.unwrap_or(today);
        Self {
            chosen,
            at,
            month: at,
            today,
            focus: cx.focus_handle().tab_stop(true),
        }
    }

    fn choose(day: Date, cx: &mut Context<Self>) {
        cx.emit(Chosen(day.to_string()));
    }

    fn turn(&mut self, by: i64, cx: &mut Context<Self>) {
        if let Ok(month) = self.month.first_of_month().checked_add(by.months()) {
            self.month = month;
            // The keyboard comes back at a day that shows.
            let chosen = self.chosen.filter(|day| day.first_of_month() == month);
            self.at = chosen.unwrap_or(month);
            cx.notify();
        }
    }

    fn on_key(&mut self, event: &KeyDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        let keys = &event.keystroke;
        let key = keys.key.as_str();
        if matches!(key, "enter" | "space") {
            cx.stop_propagation();
            return Self::choose(self.at, cx);
        }
        let words = words(copy::language());
        if let Some(day) = step(words, self.at, key, keys.modifiers.shift) {
            cx.stop_propagation();
            (self.at, self.month) = (day, day);
            cx.notify();
        }
    }

    fn arrow(
        &self,
        icon: &'static str,
        label: &'static str,
        by: i64,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        ui::button(icon, Look::Ghost, cx)
            .size(px(CELL))
            .px(px(0.0))
            .accessibility_label(label)
            .child(ui::plain_icon(icon, cx))
            .on_click(cx.listener(move |this, _, _, cx| this.turn(by, cx)))
    }

    fn day(&self, day: Date, focused: bool, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let theme = cx.theme();
        let is_chosen = self.chosen == Some(day);
        let is_out = day.first_of_month() != self.month.first_of_month();
        let is_soft = is_out && !is_chosen && day != self.today;
        let (hover, muted) = (theme::extra(cx).ghost_hover, theme.muted);
        div()
            .id(SharedString::from(day.to_string()))
            .role(gpui::Role::Button)
            .aria_label(letter_date(copy::language(), &day.to_string()))
            .aria_selected(is_chosen)
            .relative()
            .size(px(CELL))
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(ui::RADIUS_MD))
            .text_size(px(14.0))
            .cursor_pointer()
            .map(|this| {
                if is_chosen {
                    return this.bg(theme.primary).text_color(gpui::white());
                }
                let this = if day == self.today {
                    this.bg(muted)
                } else {
                    this
                };
                this.child(glow("day-glow", hover).radius(ui::RADIUS_MD))
            })
            .when(focused && self.at == day, |this| {
                this.child(line(Line::Soft(ui::RADIUS_MD), cx))
            })
            .child(Over::new(move |share, cx| {
                let theme = cx.theme();
                let soft = theme::mixed(theme.muted_foreground, theme.foreground, share);
                h_flex()
                    .size(px(CELL))
                    .justify_center()
                    .when(is_soft, |this| this.text_color(soft))
                    .child(day.day().to_string())
            }))
            .on_click(cx.listener(move |_, _, _, cx| Self::choose(day, cx)))
    }
}

impl Render for DayCalendar {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let words = words(copy::language());
        let focused = self.focus.is_focused(window);
        let key = (self.month.year(), self.month.month());
        let month = moving::entrance("month", &key, false, window, cx);
        let head = h_flex()
            .h(px(CELL))
            .justify_between()
            .child(self.arrow("caret-left", words.before, -1, cx))
            .child(ui::label(words.caption(self.month)).opacity(month.opacity()))
            .child(self.arrow("caret-right", words.after, 1, cx));
        let first = usize::from(words.first.unsigned_abs());
        let names = words.days.iter().cycle().skip(first).take(words.days.len());
        let names: Vec<_> = names
            .map(|name| {
                ui::muted(*name, 12.8, cx)
                    .line_height(px(18.3))
                    .w(px(CELL))
                    .text_center()
            })
            .collect();
        let weeks: Vec<_> = words
            .weeks(self.month)
            .into_iter()
            .map(|week| {
                let days = week.into_iter().map(|day| self.day(day, focused, cx));
                h_flex().mt(px(8.0)).children(days.collect::<Vec<_>>())
            })
            .collect();
        let quick = |id: &'static str, label, cx: &mut Context<Self>| {
            ui::small(ui::plain(id, Look::Ghost, label, cx))
        };
        ui::popover(cx)
            .p(px(0.0))
            .gap(px(0.0))
            .child(
                v_flex()
                    .w(px(CELL * 7.0 + 24.0))
                    .p(px(12.0))
                    .gap(px(16.0))
                    .child(head)
                    .child(
                        div()
                            .id("days")
                            .role(gpui::Role::Grid)
                            .aria_label(words.caption(self.month))
                            .track_focus(&self.focus)
                            .on_key_down(cx.listener(Self::on_key))
                            .child(h_flex().children(names))
                            .child(
                                v_flex()
                                    .relative()
                                    .left(month.off(12.0, cx))
                                    .opacity(month.opacity())
                                    .children(weeks),
                            ),
                    ),
            )
            .child(
                h_flex()
                    .justify_between()
                    .gap(px(8.0))
                    .p(px(8.0))
                    .border_t_1()
                    .border_color(cx.theme().border)
                    .child(
                        quick("today", text::TODAY, cx)
                            .on_click(cx.listener(|_, _, _, cx| cx.emit(Chosen(today())))),
                    )
                    .child(
                        ui::enabled(
                            quick("no-date", text::CLEAR_DATE, cx),
                            self.chosen.is_some(),
                        )
                        .on_click(cx.listener(|_, _, _, cx| cx.emit(Chosen(String::new())))),
                    ),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use jiff::civil::date;

    #[test]
    fn a_month_shows_whole_weeks_from_the_first_day_of_the_language() {
        let english = words("en").weeks(date(2026, 12, 30));
        assert_eq!(english[0][0], date(2026, 11, 29));
        assert_eq!(english.last().unwrap()[6], date(2027, 1, 2));
        let german = words("de").weeks(date(2026, 12, 30));
        assert_eq!(german[0][0], date(2026, 11, 30));
        assert_eq!(german.last().unwrap()[6], date(2027, 1, 3));
    }

    #[test]
    fn the_caption_is_the_one_of_the_web_app() {
        assert_eq!(words("fr").caption(date(2026, 12, 1)), "décembre 2026");
        assert_eq!(words("zh").caption(date(2026, 12, 1)), "2026年12月");
    }

    #[test]
    fn a_key_goes_to_another_day_and_stops_at_the_ends_of_time() {
        let go = |day, key, shift| step(words("en"), day, key, shift);
        assert_eq!(
            go(date(2026, 1, 31), "pagedown", false),
            Some(date(2026, 2, 28))
        );
        assert_eq!(
            go(date(2024, 2, 29), "pageup", true),
            Some(date(2023, 2, 28))
        );
        assert_eq!(
            go(date(2026, 12, 30), "home", false),
            Some(date(2026, 12, 27))
        );
        assert_eq!(go(Date::MAX, "right", false), None);
        assert!(!words("en").weeks(Date::MAX).is_empty());
        assert_eq!(go(date(2026, 12, 30), "a", false), None);
    }
}
