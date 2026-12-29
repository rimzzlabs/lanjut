//! Stored dates: "Jan 2020", "2020", or "Present". It mirrors
//! `month-year-menu-data.ts` of the web app.

use crate::labels::Labels;
use crate::text::{is_js_space, join_present, js_trim};

pub const PRESENT: &str = "Present";
pub const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

fn is_year(token: &str) -> bool {
    token.len() == 4 && token.bytes().all(|b| b.is_ascii_digit())
}

/// The month and year of a value, in any order. The last one of each wins.
fn parts(value: &str) -> (Option<&str>, Option<&str>) {
    let tokens = || value.split(is_js_space).filter(|token| !token.is_empty());
    (
        tokens().rfind(|token| !is_year(token)),
        tokens().rfind(|token| is_year(token)),
    )
}

fn month_index(month: &str) -> Option<usize> {
    MONTHS.iter().position(|known| *known == month)
}

/// The month and the year of a stored date, each when it has one.
pub fn month_and_year(value: &str) -> (Option<&str>, Option<&str>) {
    parts(value)
}

/// A stored date from its parts, such as `Jan 2020` or `2020`.
pub fn from_parts(month: Option<&str>, year: Option<&str>) -> String {
    join_present(&[month.unwrap_or(""), year.unwrap_or("")], " ")
}

/// A stored date in the words of the document's language.
pub fn localize(value: &str, labels: &Labels) -> String {
    let value = js_trim(value);
    if value.is_empty() {
        return String::new();
    }
    if value == PRESENT {
        return labels.present.into();
    }
    let (month, year) = parts(value);
    let month = month.map_or("", |month| {
        month_index(month).map_or(month, |index| labels.months[index])
    });
    match (labels.year_first, year) {
        (Some(mark), Some(year)) => format!("{year}{mark}{month}"),
        _ => join_present(&[month, year.unwrap_or("")], " "),
    }
}

/// An ordinal for sorting. An ongoing or undated entry is the most recent.
fn sort_value(value: &str) -> f64 {
    let value = js_trim(value);
    if value.is_empty() || value == PRESENT {
        return f64::INFINITY;
    }
    let (month, year) = parts(value);
    let Some(year) = year.and_then(|year| year.parse::<u16>().ok()) else {
        return f64::INFINITY;
    };
    let month = month.and_then(month_index).unwrap_or(0);
    f64::from(year) * 12.0 + month as f64
}

/// Orders two (start, end) pairs from the newest: by end date, then start date.
pub fn by_recency(a: (&str, &str), b: (&str, &str)) -> std::cmp::Ordering {
    sort_value(b.1)
        .total_cmp(&sort_value(a.1))
        .then_with(|| sort_value(b.0).total_cmp(&sort_value(a.0)))
}
