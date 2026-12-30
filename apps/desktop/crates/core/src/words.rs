//! The words of the interface, from the message files of the web app, in the
//! language that the person uses. The messages have the ICU form: `{name}`,
//! `{count, plural, …}`, `{item, select, …}`, and tags such as `<b>`.

use std::collections::HashMap;
use std::fmt::Display;
use std::sync::LazyLock;
use std::sync::atomic::{AtomicUsize, Ordering};

/// The languages of the web app, in its order. The first one is the default.
pub const LANGUAGES: [&str; 7] = ["en", "id", "fr", "es", "de", "pt", "zh"];

type Messages = HashMap<String, HashMap<String, String>>;

static MESSAGES: LazyLock<Messages> = LazyLock::new(|| {
    serde_json::from_str(include_str!(concat!(env!("OUT_DIR"), "/words.json"))).unwrap_or_default()
});

static CURRENT: AtomicUsize = AtomicUsize::new(0);

/// A value that goes into a message, under its name.
pub type Value<'a> = (&'a str, &'a dyn Display);

/// The language that the interface shows.
pub fn language() -> &'static str {
    LANGUAGES[CURRENT.load(Ordering::Relaxed) % LANGUAGES.len()]
}

/// Changes the language of the interface. An unknown one changes nothing.
pub fn set_language(id: &str) {
    if let Some(at) = LANGUAGES.iter().position(|known| *known == id) {
        CURRENT.store(at, Ordering::Relaxed);
    }
}

/// The first language of the list that the app has, as the web takes it from
/// the languages of the browser: `pt-BR` gives `pt`.
pub fn first_known(tags: &[String]) -> &'static str {
    let known = |tag: &String| {
        let tag = tag.to_lowercase();
        let base = tag.split(['-', '_']).next().unwrap_or_default().to_owned();
        LANGUAGES.into_iter().find(|id| *id == base)
    };
    tags.iter().find_map(known).unwrap_or(LANGUAGES[0])
}

/// Whether the web has a message with this key.
pub fn exists(key: &str) -> bool {
    LANGUAGES.iter().all(|id| find(id, key).is_some())
}

fn find(language: &str, key: &str) -> Option<&'static str> {
    MESSAGES.get(language)?.get(key).map(String::as_str)
}

/// The message as it is written. A key that does not exist shows itself.
pub fn word(key: &'static str) -> &'static str {
    word_in(language(), key)
}

/// A message whose key is not known before the app runs.
pub fn message(key: &str) -> Option<&'static str> {
    find(language(), key)
}

pub fn word_in(language: &str, key: &'static str) -> &'static str {
    find(language, key)
        .or_else(|| find(LANGUAGES[0], key))
        .unwrap_or(key)
}

/// The message with its values, without its tags.
pub fn fill(key: &'static str, values: &[Value]) -> String {
    fill_in(language(), key, values)
}

pub fn fill_in(language: &str, key: &'static str, values: &[Value]) -> String {
    let parts = pieces_in(language, key, values);
    parts.into_iter().map(|part| part.text).collect()
}

/// A run of a message, inside the tag that marks it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Piece {
    pub tag: Option<String>,
    pub text: String,
}

/// The message with its values, split where a tag starts or ends.
pub fn pieces(key: &'static str, values: &[Value]) -> Vec<Piece> {
    pieces_in(language(), key, values)
}

pub fn pieces_in(language: &str, key: &'static str, values: &[Value]) -> Vec<Piece> {
    pieces_of(language, word_in(language, key), values)
}

/// A message that is not in the files of the web, with its values.
pub fn fill_message(language: &str, message: &str, values: &[Value]) -> String {
    let parts = pieces_of(language, message, values);
    parts.into_iter().map(|part| part.text).collect()
}

fn pieces_of(language: &str, message: &str, values: &[Value]) -> Vec<Piece> {
    let mut writer = Writer {
        language,
        values,
        tag: None,
        out: Vec::new(),
    };
    writer.write(message, None);
    writer.out
}

struct Writer<'a> {
    language: &'a str,
    values: &'a [Value<'a>],
    tag: Option<String>,
    out: Vec<Piece>,
}

impl Writer<'_> {
    fn push(&mut self, text: &str) {
        if text.is_empty() {
            return;
        }
        match self.out.last_mut() {
            Some(last) if last.tag == self.tag => last.text.push_str(text),
            _ => self.out.push(Piece {
                tag: self.tag.clone(),
                text: text.to_owned(),
            }),
        }
    }

    fn value(&self, name: &str) -> Option<String> {
        let found = self.values.iter().find(|(known, _)| *known == name);
        found.map(|(_, value)| value.to_string())
    }

    /// Writes a message. `count` stands for `#` inside a plural.
    fn write(&mut self, message: &str, count: Option<&str>) {
        let mut rest = message;
        while let Some(at) = rest.find(['{', '<', '#']) {
            let (before, from) = rest.split_at(at);
            self.push(before);
            let after = &from[1..];
            rest = match from.as_bytes()[0] {
                b'{' => match closing(after) {
                    Some(end) => {
                        self.argument(&after[..end]);
                        &after[end + 1..]
                    }
                    None => {
                        self.push("{");
                        after
                    }
                },
                b'<' => match after.find('>') {
                    Some(end) => {
                        let name = &after[..end];
                        self.tag = (!name.starts_with('/')).then(|| name.to_owned());
                        &after[end + 1..]
                    }
                    None => {
                        self.push("<");
                        after
                    }
                },
                _ => {
                    self.push(count.unwrap_or("#"));
                    after
                }
            };
        }
        self.push(rest);
    }

    fn argument(&mut self, inside: &str) {
        let mut parts = inside.splitn(3, ',');
        let name = parts.next().unwrap_or_default().trim();
        let kind = parts.next().map(str::trim);
        // A message that also speaks of letters asks which thing it means. Where
        // the caller does not say, it is the résumé.
        let which = || (kind == Some("select")).then(|| "resume".to_owned());
        let Some(value) = self.value(name).or_else(which) else {
            self.push(&format!("{{{name}}}"));
            return;
        };
        let Some(options) = parts.next() else {
            self.push(&value);
            return;
        };
        let options = choices(options);
        let pick = |wanted: &str| {
            let found = options.iter().find(|(name, _)| *name == wanted);
            found.map(|(_, message)| *message)
        };
        let plural = kind == Some("plural");
        let chosen = if plural {
            pick(&format!("={value}")).or_else(|| pick(category(self.language, &value)))
        } else {
            pick(&value)
        };
        if let Some(message) = chosen.or_else(|| pick("other")) {
            self.write(message, plural.then_some(value.as_str()));
        }
    }
}

/// Where the brace that is already open closes.
fn closing(text: &str) -> Option<usize> {
    let mut depth = 1;
    for (at, sign) in text.char_indices() {
        match sign {
            '{' => depth += 1,
            '}' => depth -= 1,
            _ => {}
        }
        if depth == 0 {
            return Some(at);
        }
    }
    None
}

/// The choices of a plural or a select, such as `one {…} other {…}`.
fn choices(text: &str) -> Vec<(&str, &str)> {
    let mut rest = text;
    let mut found = Vec::new();
    while let Some((name, after)) = rest.split_once('{') {
        let Some(end) = closing(after) else { break };
        found.push((name.trim(), &after[..end]));
        rest = &after[end + 1..];
    }
    found
}

/// The plural form of a whole number, by the rules that `Intl` uses.
pub(crate) fn category(language: &str, value: &str) -> &'static str {
    let one = match language {
        "id" | "zh" => false,
        "fr" | "pt" => matches!(value, "0" | "1"),
        _ => value == "1",
    };
    if one { "one" } else { "other" }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_language_has_the_same_messages() {
        let english = &MESSAGES["en"];
        assert!(english.len() > 600, "{}", english.len());
        for id in LANGUAGES {
            for key in english.keys() {
                assert!(MESSAGES[id].contains_key(key), "{id} has no {key}");
            }
        }
        assert_eq!(MESSAGES.len(), LANGUAGES.len());
    }

    #[test]
    fn a_message_takes_its_values_and_the_plural_of_the_language() {
        let count =
            |language, count: usize| fill_in(language, "profile.resumeCount", &[("count", &count)]);
        assert_eq!(count("en", 0), "No résumés");
        assert_eq!(count("en", 1), "1 résumé");
        assert_eq!(count("en", 12), "12 résumés");
        assert!(count("id", 1).starts_with('1'));
        let one = fill_in("en", "conflict.changedTitle", &[("item", &"resume")]);
        assert_eq!(one, "Another window changed this résumé");
        let label = fill_in("en", "forms.rename.label", &[]);
        assert_eq!(label, "Résumé label", "a message about a letter shows");
        assert_eq!(category("fr", "0"), "one");
        assert_eq!(category("de", "0"), "other");
    }

    #[test]
    fn a_name_with_signs_of_a_message_stays_a_name() {
        let name = "<b>{title}</b> #1";
        let parts = pieces_in("en", "forms.delete.title", &[("title", &name)]);
        let texts: Vec<_> = parts.iter().map(|part| part.text.as_str()).collect();
        assert_eq!(texts, ["Delete ", name, "?"]);
        assert_eq!(parts[1].tag.as_deref(), Some("b"));
        assert_eq!(parts[2].tag, None);
    }

    #[test]
    fn no_message_shows_a_brace_when_it_has_its_values() {
        for id in LANGUAGES {
            for message in MESSAGES[id].values() {
                let depth = message.chars().fold(0_i32, |depth, sign| match sign {
                    '{' => depth + 1,
                    '}' => depth - 1,
                    _ => depth,
                });
                assert_eq!(depth, 0, "{id}: {message}");
                assert!(!message.contains("''"), "{id}: {message}");
            }
        }
    }

    #[test]
    fn the_first_start_takes_the_language_of_the_device() {
        let first =
            |tags: &[&str]| first_known(&tags.iter().map(ToString::to_string).collect::<Vec<_>>());
        assert_eq!(first(&["pt-BR", "en-US"]), "pt");
        assert_eq!(first(&["ja-JP", "zh-Hans-CN"]), "zh");
        assert_eq!(first(&["ID"]), "id");
        assert_eq!(first(&["ja"]), "en");
        assert_eq!(first(&[]), "en");
    }
}
