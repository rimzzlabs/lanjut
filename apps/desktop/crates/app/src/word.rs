//! A text of the interface, by its key in the message files of the web app. It
//! reads in the language that the person uses, each time that it shows.

use std::ops::Deref;

use gpui::{ElementId, IntoElement, SharedString};
use lanjut_core::words;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Word {
    /// A message of the web app, by its key.
    Key(&'static str),
    /// A text that only the desktop app has, in English.
    Own(&'static str),
    /// A text that only the desktop app has, in the order of `LANGUAGES`.
    Ours([&'static str; words::LANGUAGES.len()]),
}

impl Word {
    pub fn text(self) -> &'static str {
        match self {
            Self::Key(key) => {
                let text = words::word(key);
                // It needs values, so it goes through `fill`.
                debug_assert!(!text.contains(['{', '<']), "{key} shows its template");
                text
            }
            Self::Own(text) => text,
            Self::Ours(texts) => {
                let now = words::language();
                let at = words::LANGUAGES.iter().position(|id| *id == now);
                texts[at.unwrap_or(0)]
            }
        }
    }
}

impl Word {
    /// The text of `Ours` with its values, which it names as a message does.
    pub fn fill(self, values: &[words::Value]) -> String {
        words::fill_message(words::language(), self.text(), values)
    }
}

impl Deref for Word {
    type Target = str;

    fn deref(&self) -> &str {
        self.text()
    }
}

impl std::fmt::Display for Word {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.text())
    }
}

impl From<Word> for SharedString {
    fn from(word: Word) -> Self {
        word.text().into()
    }
}

impl From<Word> for gpui_component::text::Text {
    fn from(word: Word) -> Self {
        SharedString::from(word).into()
    }
}

impl From<Word> for ElementId {
    fn from(word: Word) -> Self {
        let (Word::Key(name) | Word::Own(name) | Word::Ours([name, ..])) = word;
        name.into()
    }
}

impl From<Word> for String {
    fn from(word: Word) -> Self {
        word.text().into()
    }
}

impl IntoElement for Word {
    type Element = <&'static str as IntoElement>::Element;

    fn into_element(self) -> Self::Element {
        self.text().into_element()
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::Path;

    use super::*;

    /// The keys that a file of this crate names.
    fn keys(text: &str) -> Vec<String> {
        let calls = ["Key(\"", "fill(\"", "pieces(\"", "word(\"", "pair!(\""];
        // `rustfmt` can put the key on a line of its own.
        let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
        let text = text.replace("( \"", "(\"");
        let found = calls.iter().flat_map(|call| {
            text.split(call)
                .skip(1)
                .filter_map(|rest| rest.split_once('"'))
                .flat_map(|(key, _)| {
                    let pair = (*call == "pair!(\"").then(|| format!("{key}Placeholder"));
                    std::iter::once(key.to_owned()).chain(pair)
                })
                .collect::<Vec<_>>()
        });
        found.collect()
    }

    /// Each message that a file fills in place, with the names of its values.
    fn filled(text: &str) -> Vec<(String, Vec<String>)> {
        let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
        let calls = text
            .split("fill( \"")
            .flat_map(|part| part.split("fill(\""));
        let read = |call: &str| {
            let (key, rest) = call.split_once("\", &[")?;
            let (values, _) = rest.split_once(']')?;
            let names = values.split("(\"").skip(1);
            let names = names.filter_map(|name| Some(name.split_once('"')?.0.to_owned()));
            Some((key.to_owned(), names.collect()))
        };
        calls.skip(1).filter_map(read).collect()
    }

    /// The names of the values that a message asks for.
    fn asked(message: &str) -> Vec<&str> {
        // The choices of a select have braces too. It has one value.
        if message.contains(", select,") {
            return Vec::new();
        }
        // The choices of a plural have braces inside those of the value.
        let mut depth = 0;
        let starts = message.match_indices(['{', '}']).filter_map(|(at, sign)| {
            let is_open = sign == "{";
            depth += if is_open { 1 } else { -1 };
            (is_open && depth == 1).then_some(at + 1)
        });
        let names = starts.filter_map(|at| message[at..].split(['}', ',']).next());
        let is_name =
            |name: &&str| !name.is_empty() && name.chars().all(|sign| sign.is_ascii_lowercase());
        names.filter(is_name).collect()
    }

    fn check(folder: &Path, count: &mut usize) {
        for entry in fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                check(&path, count);
            } else if path.file_name().is_some_and(|name| name != "word.rs") {
                let text = fs::read_to_string(&path).unwrap();
                for (key, values) in filled(&text) {
                    let message = words::message(&key).unwrap();
                    for name in asked(message) {
                        assert!(values.iter().any(|value| value == name), "{key}: {name}");
                    }
                }
                for key in keys(&text) {
                    assert!(words::exists(&key), "{}: no {key}", path.display());
                    *count += 1;
                }
            }
        }
    }

    /// The seven texts of each `Ours` in a file.
    fn own(text: &str) -> Vec<Vec<String>> {
        let lists = text.split("Ours([").skip(1);
        let lists = lists.filter_map(|rest| rest.split_once("])").map(|(list, _)| list));
        let lists = lists.map(|list| {
            // Every second part stands between quotation marks.
            let hidden = list.replace("\\\"", "'");
            hidden
                .split('"')
                .skip(1)
                .step_by(2)
                .map(String::from)
                .collect()
        });
        lists.filter(|list: &Vec<_>| list.len() == 7).collect()
    }

    fn check_own(folder: &Path, count: &mut usize) {
        for entry in fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                check_own(&path, count);
                continue;
            }
            for texts in own(&fs::read_to_string(&path).unwrap()) {
                let names = |text| {
                    let mut names = asked(text);
                    names.sort_unstable();
                    names.dedup();
                    names
                };
                let english = names(&texts[0]);
                for text in &texts {
                    assert!(!text.trim().is_empty(), "{}", texts[0]);
                    assert_eq!(names(text), english, "{text}");
                }
                *count += 1;
            }
        }
    }

    #[test]
    fn every_language_of_our_own_texts_names_the_same_values() {
        let mut count = 0;
        check_own(
            &Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
            &mut count,
        );
        assert!(count > 20, "{count}");
    }

    #[test]
    fn every_key_is_a_message_of_the_web_app() {
        let mut count = 0;
        check(
            &Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
            &mut count,
        );
        assert!(count > 100, "{count}");
    }
}
