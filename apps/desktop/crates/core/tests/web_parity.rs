//! Compares this crate with what the web code wrote into `tests/fixtures`
//! (`apps/desktop/scripts/generate-fixtures.ts`).

use lanjut_core::backup::{BackupError, parse_backup};
use lanjut_core::export_text::to_text;
use lanjut_core::interchange::{from_json, to_interchange, to_json};
use lanjut_core::interchange_check::check;
use lanjut_core::markdown::{edit_markdown, from_markdown, to_markdown};
use lanjut_core::model::Resume;
use lanjut_core::presets;
use lanjut_core::store::parse_resume;
use lanjut_core::templates::Template;
use serde_json::{Value, json};

fn read(path: &str) -> String {
    let path = format!("{}/{path}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("{path}: {error}"))
        .replace("\r\n", "\n")
}

fn cases() -> Vec<(&'static str, String)> {
    let mut cases: Vec<_> = ["en", "id", "fr", "es", "de", "pt", "zh"]
        .into_iter()
        .map(|language| (language, read(&format!("assets/samples/{language}.json"))))
        .collect();
    cases.push(("hard", read("tests/fixtures/hard.json")));
    cases
}

fn parse(text: &str) -> Resume {
    parse_resume(text).expect("a fixture is a valid résumé")
}

#[test]
fn a_stored_resume_survives_a_read_and_a_write() {
    for (name, text) in cases() {
        let before: Value = serde_json::from_str(&text).unwrap();
        let after = serde_json::to_value(parse(&text)).unwrap();
        assert_eq!(before, after, "{name}");
    }
}

#[test]
fn the_interchange_file_is_the_one_the_web_app_writes() {
    for (name, text) in cases() {
        let expected = read(&format!("tests/fixtures/{name}.interchange.txt"));
        assert_eq!(to_json(&parse(&text)), expected, "{name}");
    }
}

#[test]
fn a_file_of_the_web_app_reads_back_as_the_same_file() {
    for (name, _) in cases() {
        let file = read(&format!("tests/fixtures/{name}.interchange.txt"));
        let resume = from_json(&file, "Untitled").expect(name);
        assert_eq!(to_json(&resume), file, "{name}");
    }
}

#[test]
fn the_text_export_is_the_one_the_web_app_writes() {
    for (name, text) in cases() {
        let expected = read(&format!("tests/fixtures/{name}.export.txt"));
        assert_eq!(to_text(&parse(&text)), expected, "{name}");
    }
}

#[test]
fn markdown_reads_and_writes_as_in_the_web_app() {
    let cases: Vec<Value> = serde_json::from_str(&read("tests/fixtures/markdown.json")).unwrap();
    for case in cases {
        let markdown = case["markdown"].as_str().unwrap();
        let doc = from_markdown(markdown);
        assert_eq!(doc, case["doc"], "{markdown:?}");
        assert_eq!(to_markdown(Some(&doc)), case["back"].as_str().unwrap());
    }
}

#[test]
fn an_edit_of_one_paragraph_keeps_the_others_whole() {
    let odd = json!({ "type": "paragraph", "attrs": { "future": 1 }, "content": [
        { "type": "text", "text": "odd", "marks": [{ "type": "underline" }] }
    ] });
    let plain = json!({ "type": "paragraph", "content": [{ "type": "text", "text": "plain" }] });
    let doc = json!({ "type": "doc", "content": [odd, plain, odd] });
    let next = edit_markdown(Some(&doc), "odd\n\n**changed**\n\nodd");
    assert_eq!(next["content"][0], odd);
    assert_eq!(next["content"][1]["content"][0]["text"], "changed");
    assert_eq!(next["content"][2], odd);
}

#[test]
fn a_document_that_the_web_app_refuses_is_refused_at_the_same_place() {
    let cases: Vec<Value> = serde_json::from_str(&read("tests/fixtures/invalid.json")).unwrap();
    for case in cases {
        let mut found: Vec<_> = check(&case["document"])
            .into_iter()
            .map(|issue| issue.path)
            .collect();
        let mut expected: Vec<String> = serde_json::from_value(case["paths"].clone()).unwrap();
        found.sort();
        expected.sort();
        assert_eq!(found, expected, "{}", case["document"]);
    }
}

#[test]
fn a_backup_of_each_version_gives_the_same_resumes() {
    let hard = parse(&read("tests/fixtures/hard.json"));
    for version in 1..=4 {
        let backups = parse_backup(&read(&format!("tests/fixtures/backup-v{version}.json")))
            .unwrap_or_else(|error| panic!("version {version}: {error:?}"));
        assert_eq!(backups.len(), if version == 1 { 1 } else { 2 });
        let first = &backups[0];
        assert_eq!(first.profile.id, "profile-one");
        assert_eq!(first.profile.applications.len(), usize::from(version >= 3));
        assert_eq!(first.resumes.len(), 2);
        assert_eq!(first.resumes[0].id, "hard");
        assert_eq!(first.resumes[0].updated_at, hard.updated_at);
        assert_eq!(first.resumes[0].profile_id.as_deref(), Some("profile-one"));
        assert_eq!(to_interchange(&first.resumes[0]), to_interchange(&hard));
    }
}

#[test]
fn a_backup_that_is_not_whole_is_refused() {
    let text = read("tests/fixtures/backup-v4.json");
    let change = |edit: fn(&mut Value)| {
        let mut value: Value = serde_json::from_str(&text).unwrap();
        edit(&mut value);
        parse_backup(&value.to_string())
    };
    assert_eq!(parse_backup("{").unwrap_err(), BackupError::Syntax);
    assert_eq!(parse_backup("{}").unwrap_err(), BackupError::NotBackup);
    let resume = read("tests/fixtures/en.interchange.txt");
    assert_eq!(parse_backup(&resume).unwrap_err(), BackupError::ResumeFile);
    let newer = change(|value| value["version"] = 5.into());
    assert_eq!(newer.unwrap_err(), BackupError::NewerVersion);
    let edits: [fn(&mut Value); 5] = [
        |value| value["profiles"] = json!([]),
        |value| value["photos"] = json!({}),
        |value| value["profiles"][1]["id"] = "profile-one".into(),
        |value| value["profiles"][0]["resumes"][1]["id"] = "hard".into(),
        |value| value["profiles"][0]["resumes"][0]["resume"]["typo"] = 1.into(),
    ];
    for edit in edits {
        assert_eq!(change(edit).unwrap_err(), BackupError::Invalid);
    }
}

#[test]
fn readiness_counts_what_the_web_app_counts() {
    let cases: Vec<Value> = serde_json::from_str(&read("tests/fixtures/readiness.json")).unwrap();
    for (index, case) in cases.iter().enumerate() {
        let measured = lanjut_core::readiness::measure(&parse(&case["resume"].to_string()));
        let checks: Vec<_> = measured
            .checks
            .iter()
            .map(|(check, done)| json!({ "id": check.id(), "done": done }))
            .collect();
        assert_eq!(json!(checks), case["checks"], "case {index}");
        assert_eq!(json!(measured.percent), case["percent"], "case {index}");
    }
}

#[test]
fn the_templates_and_the_gallery_are_those_of_the_web_app() {
    let web: Value = serde_json::from_str(&read("tests/fixtures/templates.json")).unwrap();
    let templates: Vec<_> = Template::ALL
        .into_iter()
        .map(|template| {
            let look = template.look();
            json!({
                "id": look.id,
                "name": look.name,
                "lineHeight": look.line_height,
                "icons": template.has_icons(),
                "sans": look.sans,
                "serif": look.serif,
                "mono": look.mono,
            })
        })
        .collect();
    assert_eq!(Value::from(templates), web["templates"]);
    let presets: Vec<_> = presets::all()
        .map(|preset| {
            json!({
                "id": preset.id(),
                "field": preset.field.id(),
                "layout": preset.layout.id(),
                "font": preset.font,
                "colors": preset.colors(),
            })
        })
        .collect();
    assert_eq!(Value::from(presets), web["presets"]);
}

#[test]
fn a_preset_changes_only_the_look() {
    for preset in presets::all() {
        let before = presets::field_sample(preset.field, "en");
        let after = preset.sample("en");
        assert!(preset.is_worn_by(&after), "{}", preset.id());
        assert_eq!(before.sections, after.sections);
        assert_eq!(before.header, after.header);
    }
}
