//! The words, the template, and the dates of a cover letter, against what the
//! web code gives (`scripts/generate-letter-fixtures.ts`).

mod common;

use std::time::Instant;

use common::{lines, read, resume, text};
use lanjut_core::application::{Application, ApplicationForm};
use lanjut_core::letter::Letter;
use lanjut_core::letter_words::{
    LetterField, ResolvedLetter, changed, count_placeholders, hints, letter_date, placeholder_spans,
};
use lanjut_core::markdown::from_markdown;
use lanjut_core::model::{Resume, sample};
use lanjut_core::readiness::{Check, measure};
use lanjut_core::session::LetterSession;
use lanjut_core::store::Library;
use lanjut_core::words::fill;
use serde_json::{Value, json};

const LANGUAGES: [&str; 7] = ["en", "id", "fr", "es", "de", "pt", "zh"];

#[test]
fn a_date_prints_as_the_web_prints_it() {
    let mut printed = 0;
    for case in lines("letter-dates") {
        let day = text(&case, "day");
        for (at, language) in LANGUAGES.iter().enumerate() {
            let expected = case["printed"][at].as_str().unwrap();
            assert_eq!(letter_date(language, day), expected, "{language} {day:?}");
            printed += usize::from(!expected.is_empty());
        }
    }
    assert!(printed > 7 * 366);
}

fn edits(letter: &mut ResolvedLetter, case: usize) {
    use LetterField::{Address, Closing, Date, Greeting, Signature, Subject};
    let lines: &[_] = match case {
        1 => &[(Address, "Berlin")],
        2 => &[(Date, ""), (Subject, "Application for Lead")],
        3 => &[(Greeting, "Dear Hiring Manager,"), (Closing, "")],
        4 => &[(Signature, "Ana Lin")],
        5 => return letter.set_body(from_markdown("**Bold** and\n\n1. one")),
        _ => &[],
    };
    for (field, value) in lines {
        letter.set_line(*field, value);
        assert_eq!(letter.line(*field), Some(*value));
    }
}

fn check(letter: &Letter, resume: &Resume, case: &Value, name: &str) {
    let resolved = ResolvedLetter::of(letter, resume);
    let found = json!({
        "subject": resolved.subject,
        "greeting": resolved.greeting,
        "closing": resolved.closing,
        "signature": resolved.signature,
        "body": resolved.body(),
    });
    assert_eq!(found, case["resolved"], "{name}");
    let count = count_placeholders(resolved.body());
    assert_eq!(count, case["placeholders"], "{name}");
    assert_eq!(resolved.file_name(resume), case["fileName"], "{name}");
    let expected = case["edits"].as_array().unwrap();
    assert_eq!(expected.len(), 6);
    for (at, expected) in expected.iter().enumerate() {
        let mut found = letter.clone();
        changed(resume, |letter| edits(letter, at))(&mut found);
        let found = serde_json::to_value(found).unwrap();
        assert_eq!(&found, expected, "{name}, edit {at}");
    }
}

#[test]
fn a_letter_reads_as_the_web_shows_it() {
    let mut cases = lines("letter-words").into_iter();
    let head = cases.next().unwrap();
    let letters: Vec<Letter> = serde_json::from_value(head["letters"].clone()).unwrap();
    let names: Vec<_> = letters.iter().map(Letter::name).collect();
    assert_eq!(json!(names), head["names"]);
    let mut count = 0;
    for case in cases {
        let (name, resume): (_, Resume) = match case["name"].as_str() {
            Some(name) => (name.to_owned(), resume(name)),
            None => {
                let resume: Resume = serde_json::from_value(case["resume"].clone()).unwrap();
                (format!("own {count} {}", resume.language), resume)
            }
        };
        let found = case["cases"].as_array().unwrap();
        for (at, (letter, case)) in letters.iter().zip(found).enumerate() {
            check(letter, &resume, case, &format!("{name}, letter {at}"));
            count += 1;
        }
    }
    assert!(count > 400, "{count}");
}

#[test]
fn finds_the_placeholders_that_are_left() {
    let rules = &lines("letter-rules")[0];
    for case in rules["spans"].as_array().unwrap() {
        let text = text(case, "text");
        let found: Vec<_> = placeholder_spans(text)
            .into_iter()
            .map(|span| &text[span])
            .collect();
        assert_eq!(json!(found), case["found"], "{text}");
    }
    for language in LANGUAGES {
        assert_eq!(hints(language).len(), 3);
    }
    assert_eq!(hints("xx"), hints("en"));
}

#[test]
fn a_letter_with_no_name_has_a_number() {
    let letters: Vec<_> = ["3", "1", "2", "4"]
        .map(|day| {
            let mut letter = Letter::new("r", "", None);
            letter.id = format!("n{day}");
            letter.title = if day == "4" { "Named" } else { " " }.into();
            letter.created_at = format!("2026-01-0{day}T00:00:00.000Z");
            letter
        })
        .into();
    let expected = &lines("letter-rules")[0]["numbers"];
    let mut library = Library {
        letters,
        ..Library::default()
    };
    for (at, letter) in library.letters.iter().enumerate() {
        let name = match expected[at].as_u64() {
            Some(number) => fill("letter.numbered", &[("number", &number)]),
            None => "Named".into(),
        };
        assert_eq!(library.letter_name(letter), name);
    }
    library.letters.truncate(1);
    let only = library.letter_name(&library.letters[0]);
    assert_eq!(only, fill("letter.title", &[]));
    assert!(!only.is_empty() && !only.contains("letter."));
}

#[test]
fn every_field_has_a_name() {
    use LetterField::{Body, Closing, Date, Greeting, Signature, Subject};
    let others = [Date, Subject, Greeting, Body, Closing, Signature];
    for field in others.into_iter().chain(LetterField::RECIPIENT) {
        let name = fill(field.label_key(), &[]);
        assert!(!name.is_empty() && !name.contains("letter."), "{field:?}");
        assert_eq!(field.has_placeholder(), ![Date, Body].contains(&field));
    }
}

#[test]
fn an_edit_and_its_undo_bring_the_template_back() {
    let resume = sample("en", "Mine");
    let mut session = LetterSession::stored(Letter::new(&resume.id, "2026-05-01", None));
    let template = ResolvedLetter::of(session.letter(), &resume).body().clone();
    assert!(count_placeholders(&template) > 0);
    // The same words count as the person's from the first edit on.
    let same = template.clone();
    let now = Instant::now();
    assert!(session.edit(now, changed(&resume, |letter| letter.set_body(same))));
    assert_eq!(session.letter().body.as_ref(), Some(&template));
    assert!(session.undo());
    assert_eq!(session.letter().body, None);
    // An edit that puts the word of Lanjut back leaves nothing to save.
    let greeting = "Dear Hiring Manager,";
    let edit = |letter: &mut ResolvedLetter| letter.set_line(LetterField::Greeting, greeting);
    assert!(!session.edit(Instant::now(), changed(&resume, edit)));
}

#[test]
fn an_edit_keeps_the_fields_that_this_version_does_not_know() {
    let resume = sample("en", "Mine");
    let mut value = serde_json::to_value(Letter::new("r", "", None)).unwrap();
    value["later"] = json!([1]);
    value["recipient"]["phone"] = "1".into();
    let mut letter: Letter = serde_json::from_value(value.clone()).unwrap();
    changed(&resume, |letter| letter.set_line(LetterField::Company, "A"))(&mut letter);
    value["recipient"]["company"] = "A".into();
    assert_eq!(serde_json::to_value(letter).unwrap(), value);
}

#[test]
fn odd_texts_do_no_harm() {
    let mut resume = sample("en", "Mine");
    resume.language = "xx".into();
    let bodies = [
        json!(null),
        json!([]),
        json!({"type": "doc", "content": [{"type": "text"}, 1, {"type": "bulletList"}]}),
        from_markdown(&"[".repeat(20_000)),
    ];
    for body in bodies {
        let mut letter = Letter::new("r", "9999-99-99", None);
        letter.recipient.company = "..".repeat(5_000) + "{{role}} \u{feff}..";
        letter.subject_role = Some("{".repeat(5_000));
        assert_eq!(
            count_placeholders(ResolvedLetter::of(&letter, &resume).body()),
            4
        );
        letter.body = Some(body);
        assert_eq!(
            count_placeholders(ResolvedLetter::of(&letter, &resume).body()),
            0
        );
    }
}

#[test]
fn a_job_keeps_the_letter_of_its_own_resume_only() {
    let (own, other) = (Letter::new("r", "", None), Letter::new("s", "", None));
    let letters = [own.clone(), other];
    let mut job = Application::new("p");
    job.resume_id = Some("r".into());
    job.letter_id = Some(own.id.clone());
    let mut form = ApplicationForm::of(&job);
    form.link_resume(Some("r".into()), &letters);
    assert_eq!(form.letter_id, Some(own.id));
    form.link_resume(Some("s".into()), &letters);
    assert_eq!(
        (form.letter_id.clone(), form.resume_id.as_deref()),
        (None, Some("s"))
    );
    form.apply(&mut job, "2026-05-01T00:00:00.000Z");
    assert_eq!((job.letter_id, job.resume_id.as_deref()), (None, Some("s")));
}

/// The marker of a list item is no word of the person.
#[test]
fn a_bullet_of_two_words_does_not_count_for_the_readiness() {
    let mut resume: Resume = serde_json::from_str(&read("assets/samples/en.json")).unwrap();
    let jobs = |section: &&mut lanjut_core::model::Section| {
        ["experience", "internship", "projects", "organizations"].contains(&&*section.type_id)
    };
    for section in resume.sections.iter_mut().filter(jobs) {
        for entry in &mut section.entries {
            let text = from_markdown("- two words\n- two words\n- two words");
            entry.fields.set_rich("description", text);
        }
    }
    let bullets = |resume: &Resume| {
        let checks = measure(resume).checks;
        checks
            .into_iter()
            .find(|(check, _)| *check == Check::Bullets)
            .unwrap()
            .1
    };
    assert!(!bullets(&resume));
}
