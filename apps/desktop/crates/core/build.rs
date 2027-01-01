//! Puts the words of the feedback form and of the interface into the library,
//! from the messages of the web app.

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{Map, Value, json};

fn read(path: &Path) -> String {
    println!("cargo:rerun-if-changed={}", path.display());
    fs::read_to_string(path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

/// The texts of a list in a TypeScript file, which opens with `start`.
fn list(path: &Path, start: &str) -> Vec<String> {
    let text = read(path);
    let found = text
        .split_once(start)
        .and_then(|(_, rest)| rest.split_once(']'))
        .map(|(list, _)| list.split('"').skip(1).step_by(2).map(String::from));
    let found: Vec<String> = found.into_iter().flatten().collect();
    assert!(!found.is_empty(), "no {start} in {}", path.display());
    found
}

/// The parts of the web's messages that the app shows through its own code.
const INTERFACE: [&str; 12] = [
    "conflict",
    "contributors",
    "editor",
    "forms",
    "language",
    "letter",
    "nav",
    "platform",
    "profile",
    "tour",
    "tracker",
    "ui",
];

/// Each text under its whole key, such as `profile.theme`.
fn flatten(key: &str, value: &Value, found: &mut Map<String, Value>) {
    match value {
        Value::Object(parts) => {
            for (name, part) in parts {
                flatten(&format!("{key}.{name}"), part, found);
            }
        }
        Value::String(_) if !key.starts_with("platform.changelog.") => {
            found.insert(key.to_owned(), value.clone());
        }
        _ => {}
    }
}

fn main() {
    let root = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap()).join("../../../..");
    let languages = list(&root.join("packages/i18n/src/routing.ts"), "locales: [");

    let mut feedback = Map::new();
    let mut interface = Map::new();
    for language in &languages {
        let path = root.join(format!("packages/i18n/messages/{language}.json"));
        let messages: Value = serde_json::from_str(&read(&path)).expect("the messages are JSON");
        let mut words = Map::new();
        for part in INTERFACE {
            flatten(part, &messages[part], &mut words);
        }
        interface.insert(language.clone(), Value::Object(words));
        let validation = &messages["forms"]["validation"];
        assert!(validation["feedbackRequired"].is_string());
        feedback.insert(
            language.clone(),
            json!({
                "feedback": messages["feedback"],
                "language": messages["language"],
                "validation": {
                    "feedbackRequired": validation["feedbackRequired"],
                    "titleMax": validation["titleMax"],
                },
            }),
        );
    }
    let out = PathBuf::from(std::env::var("OUT_DIR").unwrap());
    fs::write(out.join("words.json"), Value::Object(interface).to_string()).unwrap();
    fs::write(
        out.join("feedback.json"),
        Value::Object(feedback).to_string(),
    )
    .unwrap();
}
