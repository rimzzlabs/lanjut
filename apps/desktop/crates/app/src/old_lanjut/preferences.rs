//! The preferences that both apps have, from the form of the web app.

use lanjut_core::older::Preferences;
use lanjut_core::words::LANGUAGES;
use serde_json::{Value, json};

use crate::editor::code;
use crate::{language, library, motion, theme, tours, workspace};

/// What a store of the web app saved under a name.
fn state(found: &Preferences, name: &str) -> Value {
    let saved = found.get(name).map(String::as_str);
    let saved = saved.and_then(|text| serde_json::from_str::<Value>(text).ok());
    let state = saved.and_then(|mut saved| saved.get_mut("state").map(Value::take));
    state.unwrap_or_default()
}

/// The settings of this app, by their keys. A value that it does not know is
/// left out.
pub fn read(found: &Preferences) -> Vec<(&'static str, Value)> {
    let one_of = |known: &[&str], value: &Value| {
        let value = value.as_str().filter(|value| known.contains(value));
        value.map(Value::from)
    };
    let themes = theme::Choice::ALL.map(theme::Choice::id);
    let motions = motion::Choice::ALL.map(motion::Choice::id);
    let theme = found.get("theme").map_or(Value::Null, |id| json!(id));
    let folded = found.get("lanjut:sidebar-state").map(String::as_str) == Some("collapsed");
    let developer = state(found, "lanjut:developer-mode");
    let seen = state(found, "lanjut:tour-seen");
    let seen = seen["seen"].as_object().into_iter().flatten();
    let seen: Vec<_> = seen
        .filter(|(_, seen)| **seen == true)
        .map(|(id, _)| id)
        .collect();
    [
        (theme::SETTING, one_of(&themes, &theme)),
        (
            motion::SETTING,
            one_of(&motions, &state(found, "lanjut:motion")["setting"]),
        ),
        (
            language::SETTING,
            one_of(&LANGUAGES, &state(found, "lanjut:sidebar")["locale"]),
        ),
        (
            library::LAYOUT,
            one_of(
                &["grid", "list"],
                &state(found, "lanjut:library-view")["view"],
            ),
        ),
        (workspace::FOLDED, folded.then(|| true.into())),
        (code::SETTING, developer.is_object().then_some(developer)),
        (tours::SEEN, (!seen.is_empty()).then(|| json!(seen))),
    ]
    .into_iter()
    .filter_map(|(key, value)| Some((key, value?)))
    .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn saved(pairs: &[(&str, &str)]) -> Preferences {
        let own = |(name, text): &(&str, &str)| ((*name).to_owned(), (*text).to_owned());
        pairs.iter().map(own).collect()
    }

    #[test]
    fn takes_each_preference_of_the_older_app() {
        let found = saved(&[
            ("theme", "dark"),
            (
                "lanjut:motion",
                r#"{"state":{"setting":"off"},"version":0}"#,
            ),
            ("lanjut:sidebar", r#"{"state":{"locale":"fr"},"version":1}"#),
            ("lanjut:sidebar-state", "collapsed"),
            ("lanjut:library-view", r#"{"state":{"view":"list"}}"#),
            (
                "lanjut:developer-mode",
                r#"{"state":{"enabled":true,"format":"yaml","view":"code"}}"#,
            ),
            (
                "lanjut:tour-seen",
                r#"{"state":{"seen":{"library":true,"editor":false}}}"#,
            ),
        ]);
        let wanted = [
            ("theme", json!("dark")),
            ("animation", json!("off")),
            ("language", json!("fr")),
            ("libraryView", json!("list")),
            ("sidebarFolded", json!(true)),
            (
                "developerMode",
                json!({ "enabled": true, "format": "yaml", "view": "code" }),
            ),
            ("seenTours", json!(["library"])),
        ];
        assert_eq!(read(&found), wanted);
    }

    #[test]
    fn leaves_out_what_it_does_not_know() {
        let found = saved(&[
            ("theme", "sepia"),
            ("lanjut:motion", "not JSON"),
            ("lanjut:sidebar", r#"{"state":{"locale":null}}"#),
            ("lanjut:sidebar-state", "expanded"),
            ("lanjut:library-view", "[]"),
        ]);
        assert_eq!(read(&found), []);
        assert_eq!(read(&Preferences::new()), []);
    }
}
