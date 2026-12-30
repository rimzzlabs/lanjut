//! How the languages of the interface say a past moment and a day. The file
//! comes from `Intl`, which the web app uses, through
//! `scripts/generate-moments.ts`.

use std::collections::HashMap;
use std::sync::LazyLock;

use serde::Deserialize;

use crate::words;

#[derive(Deserialize)]
struct Forms {
    one: String,
    other: String,
}

#[derive(Deserialize)]
struct Moments {
    now: String,
    past: HashMap<String, Forms>,
    short: HashMap<String, Forms>,
    /// One pattern for each month.
    days: Vec<String>,
}

static MOMENTS: LazyLock<HashMap<String, Moments>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../assets/moments.json")).unwrap_or_default()
});

const SECOND: f64 = 1.0;
const MINUTE: f64 = 60.0;
const HOUR: f64 = 60.0 * MINUTE;
const DAY: f64 = 24.0 * HOUR;
const WEEK: f64 = 7.0 * DAY;
const MONTH: f64 = DAY * (365.0 / 12.0);
const YEAR: f64 = 365.0 * DAY;

/// The largest units first, as use-intl picks them.
const UNITS: [(&str, f64); 7] = [
    ("year", YEAR),
    ("month", MONTH),
    ("week", WEEK),
    ("day", DAY),
    ("hour", HOUR),
    ("minute", MINUTE),
    ("second", SECOND),
];

/// How long ago something was, in its largest unit.
pub fn ago(seconds: f64) -> String {
    ago_in(words::language(), seconds, false)
}

/// The same in few letters, for a narrow list.
pub fn short_ago(seconds: f64) -> String {
    ago_in(words::language(), seconds, true)
}

fn ago_in(language: &str, seconds: f64, short: bool) -> String {
    let Some(moments) = MOMENTS.get(language) else {
        return String::new();
    };
    let largest = UNITS.into_iter().find(|(_, size)| seconds >= *size);
    let (unit, size) = largest.unwrap_or(("second", SECOND));
    // JavaScript rounds a half towards the later moment.
    let count = (seconds / size - 0.5).ceil().max(0.0);
    if count == 0.0 {
        return moments.now.clone();
    }
    let count = format!("{count:.0}");
    let forms = if short { &moments.short } else { &moments.past };
    let Some(forms) = forms.get(unit) else {
        return String::new();
    };
    let form = match words::category(language, &count) {
        "one" => &forms.one,
        _ => &forms.other,
    };
    form.replace("{count}", &count)
}

/// A day in its long form, such as "December 30, 2026". `month` starts at 1.
pub fn long_date(year: i16, month: i8, day: i8) -> Option<String> {
    long_date_in(words::language(), year, month, day)
}

fn long_date_in(language: &str, year: i16, month: i8, day: i8) -> Option<String> {
    let at = usize::try_from(month).ok()?.checked_sub(1)?;
    let pattern = MOMENTS.get(language)?.days.get(at)?;
    let filled = pattern.replace("{year}", &year.to_string());
    Some(filled.replace("{day}", &day.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_past_moment_reads_in_its_largest_unit() {
        let long = |language, seconds| ago_in(language, seconds, false);
        let cases = [
            (-5.0, "now"),
            (0.4, "now"),
            (30.0, "30 seconds ago"),
            (60.0, "1 minute ago"),
            (100.0, "2 minutes ago"),
            (3.0 * HOUR, "3 hours ago"),
            (1.5 * DAY, "1 day ago"),
            (1.6 * DAY, "2 days ago"),
            (8.0 * DAY, "1 week ago"),
            (40.0 * DAY, "1 month ago"),
            (800.0 * DAY, "2 years ago"),
        ];
        for (seconds, expected) in cases {
            assert_eq!(long("en", seconds), expected);
        }
        assert_eq!(long("de", HOUR), "vor 1 Stunde");
        assert_eq!(long("de", 2.0 * HOUR), "vor 2 Stunden");
        assert_eq!(long("id", 2.0 * HOUR), "2 jam yang lalu");
        assert_eq!(ago_in("en", 3.0 * HOUR, true), "3h ago");
    }

    #[test]
    fn a_day_reads_in_the_order_of_the_language() {
        let day = |language| long_date_in(language, 2026, 12, 5).unwrap();
        assert_eq!(day("en"), "December 5, 2026");
        assert_eq!(day("es"), "5 de diciembre de 2026");
        assert_eq!(day("zh"), "2026年12月5日");
        assert_eq!(long_date_in("en", 2026, 13, 5), None);
    }

    #[test]
    fn every_language_has_all_the_forms() {
        for id in words::LANGUAGES {
            let moments = &MOMENTS[id];
            assert_eq!(moments.days.len(), 12);
            for day in &moments.days {
                assert!(day.contains("{year}") && day.contains("{day}"), "{day}");
            }
            for forms in moments.past.values().chain(moments.short.values()) {
                assert!(forms.one.contains("{count}") && forms.other.contains("{count}"));
            }
        }
    }
}
