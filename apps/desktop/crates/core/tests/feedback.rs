//! Compares the feedback module with the web code, whose results
//! `scripts/generate-feedback-fixtures.ts` writes.

mod common;

use std::time::{Duration, Instant};

use common::{lines, resumes, text};
use lanjut_core::feedback::*;
use lanjut_core::rich_edit::{Mark, RichText};
use serde_json::{Value, json};

const LANGUAGES: [&str; 7] = ["en", "id", "fr", "es", "de", "pt", "zh"];

fn form_of(values: &Value) -> Form {
    let mut form = Form::default();
    form.kind = Kind::parse(text(values, "kind")).unwrap();
    for field in Field::ALL {
        match field.input() {
            Input::Choice(_) => form.choose(*field, text(values, field.id())),
            _ => form.set_text(*field, text(values, field.id())),
        }
    }
    form
}

#[test]
fn writes_each_text_as_the_web_does() {
    for case in lines("feedback-texts") {
        let source = text(&case, "text");
        let marked = read_marked(source);
        let plain = read_plain(source);
        assert_eq!(lines_to_markdown(&marked), case["marked"], "{source:?}");
        assert_eq!(lines_to_text(&marked), case["markedText"], "{source:?}");
        assert_eq!(lines_to_markdown(&plain), case["plain"], "{source:?}");
        assert_eq!(lines_to_text(&plain), case["plainText"], "{source:?}");

        // A title and a detail show the two short forms.
        let mut form = Form::new(Kind::Bug, Area::Other, WordingLanguage::English);
        for field in [Field::Steps, Field::Expected, Field::Actual] {
            form.set_text(field, "x");
        }
        form.set_text(Field::Title, source);
        if let Ok(report) = form.report() {
            assert_eq!(title(&report), format!("bug: {}", text(&case, "title")));
        }
        form.set_text(Field::Title, "x");
        form.set_text(Field::Name, source);
        if let Ok(report) = form.report() {
            let body = issue(&report, None, Delivery::Relay, Answers::Plain).body;
            let name = text(&case, "inline");
            if name.is_empty() {
                assert!(body.contains("_Sent anonymously"), "{source:?}");
            } else {
                assert!(body.contains(&format!("by **{name}**")), "{source:?}");
            }
        }
    }
}

/// Reads a document of the web, with the underlines that only a field holds.
fn underlined(doc: &Value) -> RichText {
    fn walk(node: &Value, rich: &mut RichText, at: &mut usize) {
        if let Some(text) = node["text"].as_str() {
            while rich.text().as_bytes()[*at] == b'\n' {
                *at += 1;
            }
            let range = *at..*at + text.len();
            let marks = node["marks"].as_array().into_iter().flatten();
            if marks.into_iter().any(|mark| mark["type"] == "underline") {
                rich.toggle(range.clone(), Mark::Underline);
            }
            *at = range.end;
        }
        for child in node["content"].as_array().into_iter().flatten() {
            walk(child, rich, at);
        }
    }
    let mut rich = RichText::from_doc(Some(doc));
    walk(doc, &mut rich, &mut 0);
    rich
}

#[test]
fn writes_a_formatted_answer_as_the_web_does() {
    for case in lines("feedback-rich") {
        let rich = underlined(&case["doc"]);
        assert_eq!(write_marked(&rich), case["marked"], "{}", case["doc"]);
    }
}

#[test]
fn an_underline_stays_through_the_keys_of_a_list() {
    let mut deep = 0;
    for case in lines("feedback-keys") {
        let mut rich = underlined(&case["doc"]);
        let place = |at: usize| usize::try_from(case["place"][at].as_u64().unwrap()).unwrap();
        let at = rich.lines().nth(place(0)).unwrap().0.start + place(1);
        let did = match text(&case, "key") {
            "tab" => rich.sink(&(at..at)),
            "up" => rich.lift(&(at..at)),
            "back" => rich.back(at).is_some(),
            _ => rich.delete_forward(at).is_some(),
        };
        assert!(did, "{case}");
        let marked = write_marked(&rich);
        assert_eq!(marked, case["marked"], "{case}");
        let is_deep = |line: &str| line.starts_with("   ") && line.contains("<ins>");
        deep += usize::from(case["key"] == "tab" && marked.lines().any(is_deep));
    }
    assert!(deep > 20, "only {deep} cases underline a new sub-point");
}

#[test]
fn asks_for_similar_issues_as_the_web_does() {
    let cases = &lines("feedback-similar")[0];
    for case in cases["queries"].as_array().unwrap() {
        let title = case[0].as_str().unwrap();
        assert_eq!(similar_query(title), case[1], "{title:?}");
    }
}

#[test]
fn checks_and_files_each_report_as_the_web_does() {
    let mut details = Details::default();
    details.set(Detail::App, "2.0.0");
    details.set(Detail::Platform, "Desktop");
    details.set(Detail::Browser, " ");
    details.set(Detail::Os, "Windows | 11 @x");
    details.set(Detail::Language, "English");
    details.set(Detail::Page, "Editor");
    for case in lines("feedback-reports") {
        match form_of(&case["form"]).report() {
            Err(problems) => {
                let mut found: Vec<Value> = problems
                    .into_iter()
                    .map(|(field, problem)| match problem {
                        Problem::Required => json!([field.id(), "feedbackRequired"]),
                        Problem::TooLong { max } => json!([field.id(), format!("titleMax {max}")]),
                    })
                    .collect();
                let mut expected = case["problems"].as_array().unwrap().clone();
                found.sort_by_key(Value::to_string);
                expected.sort_by_key(Value::to_string);
                assert_eq!(found, expected);
            }
            Ok(report) => {
                assert_eq!(report.to_json(), case["report"]);
                let relay = issue(&report, Some(&details), Delivery::Relay, Answers::Marked);
                let github = issue(&report, None, Delivery::Github, Answers::Marked);
                for (ours, web) in [(&relay, &case["relay"]), (&github, &case["github"])] {
                    assert_eq!(ours.title, web["title"]);
                    assert_eq!(ours.body, web["body"]);
                    assert_eq!(json!(ours.labels), web["labels"]);
                }
                assert_eq!(relay.web_url(), case["url"]);
            }
        }
    }
}

#[test]
fn knows_the_page_and_the_look_as_the_web_does() {
    let case = &lines("feedback-details")[0];
    for pair in case["pages"].as_array().unwrap() {
        let page = Page::parse(pair[0].as_str().unwrap()).unwrap();
        assert_eq!(page.area().id(), pair[1]);
    }
    let mut resume = resumes().remove(0).1;
    for look in case["looks"].as_array().unwrap() {
        resume.template_id = text(look, "templateId").into();
        resume.font = look["font"].as_str().map(String::from);
        resume.language = text(look, "language").into();
        let details = Details::of_app(
            "2.0.0",
            WordingLanguage::English,
            Page::Editor,
            Some(&resume),
        );
        let rows = details.rows();
        for key in ["template", "font", "documentLanguage"] {
            let row = rows.iter().find(|row| row.0.id() == key).unwrap();
            assert_eq!(row.1, look["details"][key]);
        }
    }
}

#[test]
fn never_puts_text_of_a_resume_in_the_details() {
    for (name, resume) in resumes() {
        for page in Page::ALL {
            let details = Details::of_app("2.0.0", WordingLanguage::English, *page, Some(&resume));
            let has_look = details.rows().iter().any(|row| row.0 == Detail::Template);
            assert_eq!(has_look, matches!(page, Page::Editor | Page::CoverLetter));
            for (_, value) in details.rows() {
                assert!(!value.contains(&resume.title), "{name}");
            }
        }
    }
}

#[test]
fn has_every_word_in_every_language() {
    for language in LANGUAGES {
        let words = words(language);
        for kind in Kind::ALL {
            assert!(!words.text(&format!("kinds.{}.title", kind.id())).is_empty());
            for field in kind.fields().iter().chain([&Field::Name]) {
                assert!(!words.label(*kind, *field).is_empty(), "{field:?}");
                match field.input() {
                    Input::Choice(ids) => {
                        for id in ids {
                            assert!(!words.choice(*field, id).is_empty(), "{language} {id}");
                        }
                    }
                    _ => assert!(words.placeholder(*kind, *field).is_some(), "{field:?}"),
                }
            }
        }
        for detail in Detail::ALL {
            assert!(!words.detail(*detail).is_empty());
        }
        assert!(!words.problem(Problem::Required).is_empty());
        assert!(words.problem(Problem::TooLong { max: 90 }).contains("90"));
    }
    let english = words("en");
    assert_eq!(english.label(Kind::Bug, Field::Area), "Where in Lanjut?");
    assert_eq!(
        english.label(Kind::Wording, Field::Area),
        "Where does the text show?"
    );
    assert_eq!(english.hint(Field::Goal).unwrap().chars().next(), Some('T'));
    assert_eq!(
        words("xx").text("sentTitle"),
        english.text("sentTitle"),
        "an unknown language gives English"
    );
}

#[test]
fn keeps_the_choices_of_a_list_in_step() {
    fn ids(field: Field) -> &'static [&'static str] {
        match field.input() {
            Input::Choice(ids) => ids,
            _ => panic!("no list"),
        }
    }
    let areas: Vec<_> = Area::ALL.iter().map(|value| value.id()).collect();
    let times: Vec<_> = Frequency::ALL.iter().map(|value| value.id()).collect();
    let impacts: Vec<_> = Impact::ALL.iter().map(|value| value.id()).collect();
    let languages: Vec<_> = WordingLanguage::ALL
        .iter()
        .map(|value| value.id())
        .collect();
    assert_eq!(ids(Field::Area), areas);
    assert_eq!(ids(Field::Frequency), times);
    assert_eq!(ids(Field::Impact), impacts);
    assert_eq!(ids(Field::Language), languages);
}

#[test]
fn cuts_an_address_to_the_room_it_has() {
    let mut form = Form::new(Kind::Bug, Area::Pdf, WordingLanguage::English);
    form.set_text(Field::Title, "x".repeat(90));
    for field in [Field::Steps, Field::Expected, Field::Actual] {
        form.set_text(field, "漢字 & more ".repeat(300));
    }
    let report = form.report().unwrap();
    let whole = issue(&report, None, Delivery::Github, Answers::Plain);
    let short = whole.url_up_to(WINDOWS_URL_LIMIT);
    assert!(short.is_cut);
    assert!(short.url.len() <= WINDOWS_URL_LIMIT && short.url.len() > WINDOWS_URL_LIMIT - 12);
    let body = url::Url::parse(&short.url).unwrap();
    let body = body.query_pairs().find(|pair| pair.0 == "body").unwrap().1;
    assert!(whole.body.starts_with(&*body));
    let all = whole.url_up_to(usize::MAX);
    assert!(!all.is_cut);
    assert!(all.url.starts_with(NEW_ISSUE_URL));
}

#[test]
fn reads_hostile_answers_quickly() {
    let start = Instant::now();
    for piece in [
        "[",
        "[a",
        "**",
        "\\",
        "`",
        "@",
        "a`",
        "- ",
        "\n",
        "[](<",
        "1. x\n   ",
    ] {
        let answer: String = piece.chars().cycle().take(4000).collect();
        lines_to_markdown(&read_marked(&answer));
        lines_to_markdown(&read_plain(&answer));
    }
    assert!(start.elapsed() < Duration::from_secs(10));
}
