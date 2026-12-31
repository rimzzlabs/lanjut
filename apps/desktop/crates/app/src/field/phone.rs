//! A phone number with its spaces, as the field shows it while a person types.
//! The rules and the data are those of the web app's library (libphonenumber),
//! for a number that starts with its country code. See `assets/phone`.

mod partial;
mod pattern;
pub mod typing;

use std::collections::HashMap;
use std::sync::LazyLock;

use serde_json::Value;

use self::partial::can_start;
use self::pattern::Pattern;

/// One way to write a number, as far as this app needs it.
struct Format {
    words: String,
    pattern: Pattern,
    international: String,
    /// The patterns for the first digits: the longer the number, the later one.
    leading: Vec<(String, Pattern)>,
    /// How the prefix of a number at home goes before the first group.
    rule: Option<String>,
    prefix_is_optional: bool,
}

/// The numbers of one country.
struct Plan {
    code: String,
    all: Pattern,
    lengths: Option<Vec<usize>>,
    formats: Vec<Format>,
    prefix: Option<String>,
    prefix_pattern: Option<Pattern>,
    transform: Option<String>,
    leading: Option<Pattern>,
    types: Vec<(Pattern, Option<Vec<usize>>)>,
}

struct Data {
    /// The countries of a calling code. The first is the main one.
    codes: HashMap<String, Vec<String>>,
    plans: HashMap<String, Plan>,
}

static DATA: LazyLock<Data> = LazyLock::new(|| {
    let json = serde_json::from_str(include_str!("../../assets/phone/plans.txt"));
    Data::read(&json.unwrap_or_default())
});

fn words(value: &Value) -> Option<String> {
    let words = value.as_str().filter(|words| !words.is_empty());
    words.map(ToOwned::to_owned)
}

fn lengths(value: &Value) -> Option<Vec<usize>> {
    let lengths = value.as_array()?.iter();
    Some(
        lengths
            .filter_map(|length| length.as_u64()?.try_into().ok())
            .collect(),
    )
}

/// A value that stands for yes in JavaScript.
fn is_on(value: &Value) -> bool {
    value.as_bool() == Some(true) || value.as_u64().is_some_and(|number| number > 0)
}

fn format(value: &Value, plan: &Value, main: &Value) -> Option<Format> {
    let pattern = value[0].as_str()?;
    let leading = value[2].as_array().into_iter().flatten();
    let leading = leading.filter_map(Value::as_str);
    Some(Format {
        words: pattern.to_owned(),
        pattern: Pattern::new(pattern),
        international: words(&value[5]).or_else(|| words(&value[1]))?,
        leading: leading
            .map(|leading| (leading.to_owned(), Pattern::new(leading)))
            .collect(),
        rule: words(&value[3])
            .or_else(|| words(&plan[6]))
            .or_else(|| words(&main[6])),
        prefix_is_optional: [&value[4], &plan[9], &main[9]].into_iter().any(is_on),
    })
}

fn plan(plan: &Value, main: &Value) -> Option<Plan> {
    let formats = [&plan[4], &main[4]].into_iter().find_map(Value::as_array);
    let formats = formats.into_iter().flatten();
    let types = plan[11].as_array().into_iter().flatten();
    let all_lengths = lengths(&plan[3]);
    let prefix_pattern = words(&plan[7]).or_else(|| words(&plan[5]));
    Some(Plan {
        code: words(&plan[0])?,
        all: Pattern::new(plan[2].as_str().unwrap_or_default()),
        formats: formats
            .filter_map(|value| format(value, plan, main))
            .collect(),
        prefix: words(&plan[5]),
        prefix_pattern: prefix_pattern.map(|words| Pattern::new(&words)),
        transform: words(&plan[8]),
        leading: words(&plan[10]).map(|words| Pattern::new(&words)),
        types: types
            .filter_map(|kind| {
                let pattern = Pattern::new(&words(&kind[0])?);
                Some((pattern, lengths(&kind[1]).or_else(|| all_lengths.clone())))
            })
            .collect(),
        lengths: all_lengths,
    })
}

impl Data {
    fn read(json: &Value) -> Self {
        let mut codes: HashMap<String, Vec<String>> = HashMap::new();
        for (code, countries) in json["codes"].as_object().into_iter().flatten() {
            let countries = countries.as_array().into_iter().flatten();
            let countries = countries.filter_map(words).collect();
            codes.insert(code.clone(), countries);
        }
        let main_of = |value: &Value| {
            let main = value[0].as_str().and_then(|code| codes.get(code)?.first());
            main.map_or(&Value::Null, |main| &json["countries"][main.as_str()])
        };
        let countries = json["countries"].as_object().into_iter().flatten();
        let mut plans: HashMap<_, _> = countries
            .filter_map(|(id, value)| Some((id.clone(), plan(value, main_of(value))?)))
            .collect();
        for (code, value) in json["others"].as_object().into_iter().flatten() {
            if let Some(plan) = plan(value, &Value::Null) {
                plans.insert(code.clone(), plan);
                codes.insert(code.clone(), vec![code.clone()]);
            }
        }
        Self { codes, plans }
    }

    /// The country whose number this is, when more than one has the code.
    fn country(&self, code: &str, national: &str) -> Option<&Plan> {
        let countries = self.codes.get(code)?;
        let mut plans = countries.iter().filter_map(|id| self.plans.get(id));
        if countries.len() == 1 {
            return plans.next();
        }
        plans.find(|plan| match &plan.leading {
            Some(leading) => !national.is_empty() && leading.starts(national).is_some(),
            None => plan.is_number(national),
        })
    }
}

impl Plan {
    /// Whether this is a whole number of a kind that the country has.
    fn is_number(&self, national: &str) -> bool {
        self.all.is_all_of(national)
            && self.types.iter().any(|(pattern, lengths)| {
                let fits = |lengths: &Vec<usize>| lengths.contains(&national.len());
                lengths.as_ref().is_none_or(fits) && pattern.is_all_of(national)
            })
    }

    fn can_be_whole(&self, national: &str) -> bool {
        let lengths = self.lengths.as_ref();
        lengths.is_none_or(|lengths| lengths.contains(&national.len()))
    }

    /// The number without the prefix of a number at home, and that prefix when
    /// it is the one of the country.
    fn without_prefix(&self, digits: &str) -> Option<(String, Option<String>)> {
        let pattern = self.prefix_pattern.as_ref()?;
        let groups = pattern.starts(digits)?;
        let whole = groups[0].clone()?;
        let kept = groups.len() > 1
            && groups
                .last()
                .is_some_and(|last| last.as_ref().is_some_and(|last| !last.is_empty()));
        let national = match &self.transform {
            Some(transform) if kept => pattern.replace(digits, transform),
            _ => digits[whole.end..].to_owned(),
        };
        let prefix = if kept {
            // The library looks for the first group in the text. With none, it
            // takes everything but the last digit.
            let first = groups[1]
                .clone()
                .and_then(|group| digits.find(&digits[group]));
            let before = &digits[..first.unwrap_or(digits.len().saturating_sub(1))];
            self.prefix.clone().filter(|prefix| prefix == before)
        } else {
            Some(digits[whole].to_owned())
        };
        Some((national, prefix))
    }
}

/// What stands before the national number: the prefix of a number at home, or
/// other digits.
#[derive(Default)]
struct Before {
    prefix: Option<String>,
    other: Option<String>,
}

fn is_mark(letter: char) -> bool {
    letter.is_whitespace()
        || matches!(
            letter,
            '-' | '/' | '.' | '(' | ')' | '[' | ']' | '~' | '\u{2010}'
                ..='\u{2015}'
                    | '\u{2212}'
                    | '\u{30fc}'
                    | '\u{ff0d}'
                    | '\u{ff0f}'
                    | '\u{ff0e}'
                    | '\u{ad}'
                    | '\u{200b}'
                    | '\u{2060}'
                    | '\u{3000}'
                    | '\u{ff08}'
                    | '\u{ff09}'
                    | '\u{ff3b}'
                    | '\u{ff3d}'
                    | '\u{2053}'
                    | '\u{223c}'
                    | '\u{ff5e}'
        )
}

/// Only spaces part the digits of a number with its country code.
fn spaced(text: &str) -> String {
    let parts = text.split(is_mark).filter(|part| !part.is_empty());
    parts.collect::<Vec<_>>().join(" ")
}

fn digits_of(text: &str) -> String {
    text.chars().filter(char::is_ascii_digit).collect()
}

impl Format {
    /// Whether the rule brings the prefix of a number at home with it.
    fn uses_prefix(&self) -> bool {
        let rule = self.rule.as_deref();
        rule.is_some_and(|rule| !matches!(rule, "$1" | "($1)" | "($1" | "$1)"))
    }

    fn fits(&self, national: &str, before: &Before) -> bool {
        if before.prefix.is_some() && !self.uses_prefix() && !self.prefix_is_optional {
            return false;
        }
        let at = national.len().saturating_sub(3);
        let at = at.min(self.leading.len().saturating_sub(1));
        self.leading.get(at).is_none_or(|(words, pattern)| {
            if national.len() < 3 {
                can_start(words, national)
            } else {
                pattern.starts(national).is_some()
            }
        })
    }

    /// The space between the prefix of a number at home and the number.
    fn gap(&self, plan: &Plan) -> &'static str {
        let rule = self.rule.as_deref().unwrap_or("");
        if plan.code == "1" || rule.contains(['-', ' ']) {
            " "
        } else {
            ""
        }
    }

    fn tries_rule(&self, before: &Before) -> bool {
        self.uses_prefix() && before.prefix.is_some()
    }

    /// A whole number.
    fn whole(&self, national: &str, digits: &str, before: &Before, plan: &Plan) -> Option<String> {
        if !self.pattern.is_all_of(national) {
            return None;
        }
        let written = spaced(&self.pattern.replace(national, &self.international));
        if self.tries_rule(before) && digits_of(&written) == digits {
            return Some(written);
        }
        let written = match (&before.prefix, &before.other) {
            (Some(prefix), _) => format!("{prefix}{}{written}", self.gap(plan)),
            (None, Some(other)) => format!("{other} {written}"),
            (None, None) => written,
        };
        (digits_of(&written) == digits).then_some(written)
    }

    /// The places of the digits, each one an `x`, for a number that is not
    /// whole yet.
    fn template(&self, national: &str, before: &Before, plan: &Plan) -> Option<String> {
        if self.words.contains('|') {
            return None;
        }
        let pattern = Pattern::new(&any_digits(&self.words));
        let nines = "9".repeat(15);
        let longest = pattern.find(&nines)?[0].clone()?.len();
        if national.len() > longest {
            return None;
        }
        let shorter = &nines[..national.len().min(nines.len())];
        let nines = if pattern.is_all_of(shorter) {
            shorter
        } else {
            &nines[..longest]
        };
        let mut international = self.international.clone();
        let mut with_rule = false;
        if let Some(rule) = self.rule.as_deref().filter(|_| self.tries_rule(before)) {
            let prefix = before.prefix.as_deref().unwrap_or("");
            if digits_of(rule) == format!("{prefix}1")
                && let Some(first) = first_group(&international)
            {
                let group = international[first..first + 2].to_owned();
                let rule = rule.replace("$1", &group);
                international.replace_range(first..first + 2, &rule);
                with_rule = true;
                for _ in 0..prefix.len() {
                    if let Some(digit) = international.find(|letter: char| letter.is_ascii_digit())
                    {
                        international.replace_range(digit..=digit, "x");
                    }
                }
            }
        }
        let template = pattern.replace(nines, &international).replace('9', "x");
        let template = match (&before.prefix, &before.other) {
            _ if with_rule => template,
            (_, Some(other)) => format!("{} {template}", "x".repeat(other.len())),
            (Some(prefix), None) => {
                format!("{}{}{template}", "x".repeat(prefix.len()), self.gap(plan))
            }
            (None, None) => template,
        };
        Some(spaced(&template))
    }

    /// Whether the groups come in their order with only marks between them.
    fn keeps_order(&self) -> bool {
        self.international.match_indices("$1").any(|(at, _)| {
            let mut letters = self.international[at..].chars();
            loop {
                match letters.next() {
                    None => return true,
                    Some('$') if letters.next().is_some_and(|next| next.is_ascii_digit()) => {}
                    Some(letter) if is_mark(letter) => {}
                    Some(_) => return false,
                }
            }
        })
    }
}

fn first_group(text: &str) -> Option<usize> {
    let bytes = text.as_bytes();
    (0..bytes.len().saturating_sub(1))
        .find(|at| bytes[*at] == b'$' && bytes[at + 1].is_ascii_digit())
}

/// The pattern with `\d` for each digit and each set of digits.
fn any_digits(words: &str) -> String {
    let mut open = String::new();
    let mut rest = words;
    while let Some(start) = rest.find('[') {
        let Some(end) = rest[start..].find(']') else {
            break;
        };
        open.push_str(&rest[..start]);
        open.push_str("\\d");
        rest = &rest[start + end + 1..];
    }
    open.push_str(rest);
    let bytes = open.as_bytes();
    let mut written = String::new();
    for (at, letter) in open.char_indices() {
        let is_free = |at: usize| {
            bytes
                .get(at)
                .is_some_and(|byte| !matches!(byte, b',' | b'}'))
        };
        if letter.is_ascii_digit() && is_free(at + 1) && is_free(at + 2) {
            written.push_str("\\d");
        } else {
            written.push(letter);
        }
    }
    written
}

/// The digits in their places, up to the last one.
fn fill(template: &str, digits: &str) -> Option<String> {
    let mut digits = digits.chars().peekable();
    let mut written = String::new();
    for letter in template.chars() {
        if digits.peek().is_none() {
            break;
        }
        written.push(if letter == 'x' {
            digits.next()?
        } else {
            letter
        });
    }
    digits.peek().is_none().then_some(written)
}

fn written(
    formats: &Plan,
    plan: &Plan,
    national: &str,
    digits: &str,
    before: &Before,
) -> Option<String> {
    let mut fitting = formats
        .formats
        .iter()
        .filter(|format| national.is_empty() || format.fits(national, before));
    if plan.can_be_whole(national) {
        let whole = fitting
            .clone()
            .find_map(|format| format.whole(national, digits, before, formats));
        if whole.is_some() {
            return whole;
        }
    }
    let template = fitting.find_map(|format| {
        let orders = format.keeps_order();
        orders.then(|| format.template(national, before, formats))?
    })?;
    fill(&template, digits)
}

/// The number as the field shows it. `digits` come after the "+".
fn international(digits: &str) -> String {
    let data = &*DATA;
    let code = (1..=digits.len().min(3))
        .filter_map(|end| digits.get(..end))
        .take_while(|code| !code.starts_with('0'))
        .find(|code| data.codes.contains_key(*code));
    let Some(code) = code else {
        return format!("+{digits}");
    };
    let digits = &digits[code.len()..];
    let main = data.codes[code].first().and_then(|id| data.plans.get(id));
    let Some(main) = main.filter(|_| !digits.is_empty()) else {
        return format!("+{code}{digits}");
    };
    let plan = data.country(code, digits).unwrap_or(main);
    let shown = written(main, plan, digits, digits, &Before::default()).or_else(|| {
        // It may start with the prefix of a number at home.
        let (national, prefix) = plan.without_prefix(digits)?;
        if national == digits {
            return None;
        }
        let other = digits
            .strip_suffix(national.as_str())
            .filter(|other| !other.is_empty() && Some(*other) != prefix.as_deref())
            .map(ToOwned::to_owned);
        let plan = data.country(code, &national).unwrap_or(plan);
        written(plan, plan, &national, digits, &Before { prefix, other })
    });
    format!("+{code} {}", shown.as_deref().unwrap_or(digits))
}

/// A stored number with its spaces. It changes nothing but the spaces.
pub fn shown(stored: &str) -> String {
    match stored.strip_prefix('+') {
        Some(digits) if digits.bytes().all(|byte| byte.is_ascii_digit()) => international(digits),
        _ => stored.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each line is what the web's field shows for its digits.
    #[test]
    fn a_number_shows_as_on_the_web() {
        let more = std::env::var("PHONE_CASES").ok();
        let more = more.map(|path| std::fs::read_to_string(path).expect("the cases"));
        let cases = more.as_deref();
        let cases = cases.unwrap_or(include_str!("../../tests/fixtures/phone.txt"));
        let wrong: Vec<_> = cases
            .lines()
            .map(|line| (line, shown(&line.replace(' ', ""))))
            .filter(|(line, shown)| line != shown)
            .collect();
        let count = cases.lines().count();
        assert!(count > 7000, "only {count} numbers");
        assert!(
            wrong.is_empty(),
            "{} of {count}: {:#?}",
            wrong.len(),
            &wrong[..wrong.len().min(25)]
        );
    }

    #[test]
    fn a_text_that_is_no_number_stays() {
        for text in ["", "0812 345", "call me", "+62 abc"] {
            assert_eq!(shown(text), text);
        }
        assert_eq!(shown("+"), "+");
    }
}
