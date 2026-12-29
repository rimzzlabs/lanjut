//! What the parity tests share: the fixtures of
//! `apps/desktop/scripts/generate-parity-fixtures.ts`, and the résumés by the
//! name that the script gives them.

#![allow(dead_code)]

use std::path::PathBuf;

use lanjut_core::model::Resume;
use lanjut_core::store::parse_resume;
use serde_json::Value;

pub fn read(path: &str) -> String {
    let path = format!("{}/{path}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{path}: {error}"))
}

/// The values of a parity fixture, one from each line.
pub fn lines(name: &str) -> Vec<Value> {
    read(&format!("tests/fixtures/parity/{name}.txt"))
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect()
}

/// The hash that the script gives a text.
pub fn hash_of(text: &str) -> String {
    let hash = text.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
    });
    format!("{hash:016x}")
}

pub fn text<'a>(value: &'a Value, key: &str) -> &'a str {
    value[key]
        .as_str()
        .unwrap_or_else(|| panic!("no text at {key}"))
}

/// Every résumé that the script writes fixtures for.
pub fn resumes() -> Vec<(String, Resume)> {
    let mut found: Vec<_> = ["en", "id", "fr", "es", "de", "pt", "zh"]
        .into_iter()
        .map(|language| {
            let sample = read(&format!("assets/samples/{language}.json"));
            (language.to_owned(), parse_resume(&sample).unwrap())
        })
        .collect();
    let hard = parse_resume(&read("tests/fixtures/hard.json")).unwrap();
    found.push(("hard".into(), hard));
    let fields: Value = serde_json::from_str(&read("assets/samples/fields.txt")).unwrap();
    for (field, people) in fields.as_object().unwrap() {
        for (language, resume) in people.as_object().unwrap() {
            let resume = parse_resume(&resume.to_string()).unwrap();
            found.push((format!("{field}.{language}"), resume));
        }
    }
    found
}

pub fn resume(name: &str) -> Resume {
    let found = resumes().into_iter().find(|(known, _)| known == name);
    found.unwrap_or_else(|| panic!("no résumé {name}")).1
}

/// Compares a text with its hash. With `PARITY_OUT` set, the text goes beside
/// the one of the script as `<name>.rust`, so `diff` shows what differs.
pub fn matches_hash(folder: &str, name: &str, text: &str, hash: &str) -> bool {
    if let Ok(out) = std::env::var("PARITY_OUT") {
        let folder = PathBuf::from(out).join(folder);
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join(format!("{name}.rust")), text).unwrap();
    }
    hash_of(text) == hash
}

/// A folder of the test's own, deleted at its end.
pub struct Folder(pub PathBuf);

impl Folder {
    pub fn new() -> Self {
        let name = format!("lanjut-test-{}", nanoid::nanoid!());
        let path = std::env::temp_dir().join(name);
        std::fs::create_dir_all(&path).unwrap();
        Self(path)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
