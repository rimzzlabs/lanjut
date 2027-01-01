//! Numbers as the language of the interface writes them: `format.number` of
//! the web.

use lanjut_core::words;

/// "1.40", or "1,40" where a comma parts the digits.
pub fn decimal(text: &str) -> String {
    decimal_in(words::language(), text)
}

fn decimal_in(language: &str, text: &str) -> String {
    match language {
        "en" | "zh" => text.to_owned(),
        _ => text.replace('.', ","),
    }
}

/// "100%", or "100 %" with a space that does not break.
pub fn percent(value: f64) -> String {
    percent_in(words::language(), value)
}

fn percent_in(language: &str, value: f64) -> String {
    let space = match language {
        "fr" | "es" | "de" => "\u{a0}",
        _ => "",
    };
    format!("{value:.0}{space}%")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_follow_the_language() {
        for language in ["en", "zh"] {
            assert_eq!(percent_in(language, 100.0), "100%");
            assert_eq!(decimal_in(language, "+0.05"), "+0.05");
        }
        for language in ["id", "pt"] {
            assert_eq!(percent_in(language, 100.0), "100%");
            assert_eq!(decimal_in(language, "1.40"), "1,40");
        }
        for language in ["fr", "es", "de"] {
            assert_eq!(percent_in(language, 99.6), "100\u{a0}%");
            assert_eq!(decimal_in(language, "1.40"), "1,40");
        }
    }
}
