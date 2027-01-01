//! How long ago something happened, and on which day.

use jiff::Timestamp;
use lanjut_core::moments;

fn seconds_since(moment: &str) -> f64 {
    let then = moment.parse::<Timestamp>();
    then.map_or(0.0, |then| {
        Timestamp::now().duration_since(then).as_secs_f64()
    })
}

pub fn since(moment: &str) -> String {
    moments::ago(seconds_since(moment))
}

/// In few letters, for the list of the "+".
pub fn short_since(moment: &str) -> String {
    moments::short_ago(seconds_since(moment))
}

/// The day of a moment where the person is, such as "December 30, 2026".
pub fn long_date(moment: &str) -> Option<String> {
    let then = moment.parse::<Timestamp>().ok()?;
    let local = then.to_zoned_datetime(jiff::tz::TimeZone::system());
    moments::long_date(local.year(), local.month(), local.day())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_day_reads_in_words() {
        assert_eq!(
            long_date("2026-12-15T12:00:00.000Z").unwrap(),
            "December 15, 2026"
        );
        assert_eq!(long_date("soon"), None);
    }
}
