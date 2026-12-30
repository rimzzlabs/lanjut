//! How long ago something happened.

use jiff::Timestamp;

use crate::copy;

pub fn since(moment: &str) -> String {
    since_at(moment, Timestamp::now())
}

/// The day of a moment where the person is, such as "December 30, 2026".
pub fn long_date(moment: &str) -> Option<String> {
    let then = moment.parse::<Timestamp>().ok()?;
    let local = then.to_zoned_datetime(jiff::tz::TimeZone::system());
    Some(local.strftime("%B %-d, %Y").to_string())
}

fn since_at(moment: &str, now: Timestamp) -> String {
    let Ok(then) = moment.parse::<Timestamp>() else {
        return copy::time::NOW.into();
    };
    let seconds = now.as_second() - then.as_second();
    let minutes = seconds / 60;
    let (count, unit) = match minutes {
        ..1 if seconds < 1 => return copy::time::NOW.into(),
        ..1 => (seconds, "second"),
        1..60 => (minutes, "minute"),
        60..1440 => (minutes / 60, "hour"),
        1440..43_200 => (minutes / 1440, "day"),
        43_200..525_600 => (minutes / 43_200, "month"),
        _ => (minutes / 525_600, "year"),
    };
    copy::time::ago(count, unit)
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

    #[test]
    fn a_past_moment_reads_in_its_largest_unit() {
        let now: Timestamp = "2026-12-30T12:00:00.000Z".parse().unwrap();
        let cases = [
            ("2026-12-30T11:59:30.000Z", "30 seconds ago"),
            ("2026-12-30T11:59:00.000Z", "1 minute ago"),
            ("2026-12-30T09:00:00.000Z", "3 hours ago"),
            ("2026-12-28T12:00:00.000Z", "2 days ago"),
            ("2024-12-28T12:00:00.000Z", "2 years ago"),
            ("2027-01-01T00:00:00.000Z", "now"),
        ];
        for (moment, expected) in cases {
            assert_eq!(since_at(moment, now), expected);
        }
    }
}
