//! The code mode, against the texts and the edits of the web app.

mod common;

use std::collections::HashSet;

use common::{hash_of, lines, matches_hash, resume, resumes, text};
use lanjut_core::code_edit::{CodeFormat, apply_code, code_text};
use lanjut_core::interchange::ReadError;
use lanjut_core::model::Resume;
use lanjut_core::yaml::to_yaml;
use serde_json::Value;

fn format_of(id: &str) -> CodeFormat {
    match id {
        "markdown" => CodeFormat::Markdown,
        "yaml" => CodeFormat::Yaml,
        _ => CodeFormat::Json,
    }
}

#[test]
fn every_resume_shows_the_text_of_the_web_app_and_reads_back() {
    let mut wrong = Vec::new();
    for (case, (name, resume)) in lines("code-text").iter().zip(resumes()) {
        assert_eq!(text(case, "name"), name);
        let markdown = code_text(&resume, CodeFormat::Markdown);
        let same = matches_hash(
            "markdown",
            &format!("{name}.md"),
            &markdown,
            text(case, "markdown"),
        );
        let others = ["yaml", "json"]
            .into_iter()
            .all(|id| hash_of(&code_text(&resume, format_of(id))) == text(case, id));
        if !same || !others {
            wrong.push(name);
            continue;
        }
        for id in ["markdown", "yaml", "json"] {
            let format = format_of(id);
            let edit = apply_code(&resume, &code_text(&resume, format), format).unwrap();
            let expected = id != "markdown" || case["same"] == true;
            assert_eq!(edit.resume.is_none(), expected, "{name} {id}");
            assert_eq!(edit.ignored, 0);
        }
    }
    assert!(wrong.is_empty(), "{wrong:?}");
}

/// The ids of the links and of each section with its entries.
fn ids_of(next: &Resume, old: &Resume) -> Vec<String> {
    let links = |resume: &Resume| -> Vec<String> {
        let links = resume.header.links.iter().flatten();
        links.map(|link| text(link, "id").to_owned()).collect()
    };
    let mut known: HashSet<String> = links(old).into_iter().collect();
    for section in &old.sections {
        known.insert(section.id.clone());
        known.extend(section.entries.iter().map(|entry| entry.id.clone()));
    }
    let shown = |id: &String| {
        if known.contains(id) {
            id.clone()
        } else {
            "new".into()
        }
    };
    let join = |ids: Vec<String>| ids.iter().map(shown).collect::<Vec<_>>().join(" ");
    let mut all = vec![join(links(next))];
    for section in &next.sections {
        let entries = section.entries.iter().map(|entry| entry.id.clone());
        all.push(join(
            std::iter::once(section.id.clone()).chain(entries).collect(),
        ));
    }
    all
}

/// What is wrong with the edit, if anything.
fn check_edit(resume: &Resume, case: &Value) -> Result<(), String> {
    let edit = apply_code(resume, text(case, "text"), format_of(text(case, "format")));
    let edit = match (edit, case["error"].as_str()) {
        (Err(ReadError::Syntax(_)), Some("syntax"))
        | (Err(ReadError::Schema(_)), Some("schema")) => return Ok(()),
        (Ok(edit), None) => edit,
        (edit, expected) => return Err(format!("web {expected:?}, here {edit:?}")),
    };
    if case["ignored"] != edit.ignored {
        return Err(format!("{} ignored", edit.ignored));
    }
    let Some(mut next) = edit.resume else {
        return if case["same"] == true {
            Ok(())
        } else {
            Err(format!("no change, web:\n{}", case["yaml"]))
        };
    };
    let photo = next.header.photo == resume.header.photo;
    let ids: Vec<Value> = ids_of(&next, resume).into_iter().map(Into::into).collect();
    if case["photo"] != photo || case["ids"] != Value::from(ids.clone()) {
        return Err(format!("web {}\nhere {ids:?}", case["ids"]));
    }
    next.header.photo = None;
    let yaml = to_yaml(&next);
    if case["hash"] != hash_of(&yaml).as_str() {
        let web = case["yaml"].as_str().unwrap_or("");
        let found = web.lines().zip(yaml.lines()).find(|(a, b)| a != b);
        return Err(format!("{found:?}"));
    }
    Ok(())
}

#[test]
fn an_edit_gives_the_resume_of_the_web_app() {
    let resume = resume("hard");
    let wrong: Vec<_> = lines("code-edits")
        .iter()
        .filter_map(|case| {
            let error = check_edit(&resume, case).err()?;
            Some(format!("{:?}\n    {error}", text(case, "text")))
        })
        .collect();
    assert!(
        wrong.is_empty(),
        "{} wrong\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}

#[test]
fn the_heading_of_a_core_section_is_fixed_and_the_edit_says_so() {
    let resume = resume("en");
    let text = code_text(&resume, CodeFormat::Markdown);
    let edited = text.replacen("## Experience", "## Work {type=experience}", 1);
    assert_ne!(edited, text);
    let edit = apply_code(&resume, &edited, CodeFormat::Markdown).unwrap();
    assert!(edit.resume.is_none(), "the title counts as a change");
    let fixed = edit.fixed.unwrap();
    assert_eq!(
        (fixed.title.as_str(), fixed.heading),
        ("Work", "Experience")
    );
    let edit = apply_code(&resume, &text, CodeFormat::Markdown).unwrap();
    assert_eq!(edit.fixed, None);
}

#[test]
fn a_hostile_text_never_hangs_or_panics() {
    let resume = resume("hard");
    let many = 100_000;
    for text in [
        "[".repeat(many),
        "[a](".repeat(many),
        "[a](<b".repeat(many),
        "[a](b \"".repeat(many),
        "[]".repeat(many),
        "*a ".repeat(many) + &"b* ".repeat(many),
        "*a_ ".repeat(many),
        "**".repeat(many),
        "\\".repeat(many),
        "- ".repeat(many),
        "- a\n".repeat(many),
        "> ".repeat(many),
        "&".repeat(many),
        "a\n".repeat(many),
        "\t\n ".repeat(many),
        "### x\n".repeat(2_000),
        "\0\u{feff}\u{2028}".repeat(many),
    ] {
        let started = std::time::Instant::now();
        let start: String = text.chars().take(12).collect();
        let _ = apply_code(&resume, &text, CodeFormat::Markdown);
        assert!(
            started.elapsed().as_secs() < 20,
            "{start}: {:?}",
            started.elapsed()
        );
    }
}
