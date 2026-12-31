//! The client of the desktop feedback endpoint against a fake server on this
//! computer. No test names another address.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::mpsc::{Receiver, channel};
use std::thread;
use std::time::{Duration, Instant};

use lanjut_core::feedback::*;
use serde_json::{Value, json};

const URL: &str = "https://github.com/rimzzlabs/lanjut/issues/7";

/// The head and the body of one request.
fn read_request(stream: &mut TcpStream) -> (String, String) {
    let mut bytes = Vec::new();
    let mut part = [0; 4096];
    loop {
        let count = stream.read(&mut part).unwrap();
        bytes.extend_from_slice(&part[..count]);
        let text = String::from_utf8_lossy(&bytes);
        if let Some((head, body)) = text.split_once("\r\n\r\n") {
            let length = head
                .to_lowercase()
                .lines()
                .find_map(|line| line.strip_prefix("content-length: ")?.parse().ok())
                .unwrap_or(0);
            if body.len() >= length {
                return (head.into(), body.into());
            }
        }
        assert!(count > 0, "the request ended early");
    }
}

/// A server that gives each request the next answer, and what it was sent.
fn serve(answers: Vec<String>) -> (String, Receiver<(String, String)>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!(
        "http://{}/api/feedback/desktop",
        listener.local_addr().unwrap()
    );
    let (sender, requests) = channel();
    thread::spawn(move || {
        for answer in answers {
            let (mut stream, _) = listener.accept().unwrap();
            sender.send(read_request(&mut stream)).unwrap();
            stream.write_all(answer.as_bytes()).unwrap();
        }
    });
    (address, requests)
}

fn answer(status: u16, headers: &str, body: &str) -> String {
    format!(
        "HTTP/1.1 {status} X\r\nContent-Length: {}\r\nConnection: close\r\n{headers}\r\n{body}",
        body.len()
    )
}

fn form() -> Form {
    let mut form = Form::new(Kind::Bug, Area::Pdf, WordingLanguage::English);
    form.set_text(Field::Title, " The PDF misses my photo ");
    form.set_text(
        Field::Steps,
        "1. Added a photo\n2. Pressed \"Download\" 漢字",
    );
    form.set_text(Field::Expected, "It shows.");
    form.set_text(Field::Actual, "It does not.");
    form
}

fn outgoing() -> Outgoing {
    let details = Details::of_app("2.0.0", WordingLanguage::English, Page::Editor, None);
    Outgoing::prepare(None, &form().report().unwrap(), Some(&details)).unwrap()
}

fn outcome(answer: String) -> Outcome {
    let (address, _requests) = serve(vec![answer]);
    Client::new(&address).unwrap().send(&outgoing())
}

#[test]
fn sends_what_the_contract_asks_for() {
    let (address, requests) = serve(vec![answer(201, "", &json!({ "url": URL }).to_string())]);
    let outgoing = outgoing();
    let sent = Client::new(&address).unwrap().send(&outgoing);
    assert_eq!(sent, Outcome::Filed { url: URL.into() });

    let (head, body) = requests.recv().unwrap();
    assert!(head.starts_with("POST /api/feedback/desktop HTTP/1.1"));
    assert!(
        head.to_lowercase()
            .contains("content-type: application/json")
    );
    let body: Value = serde_json::from_str(&body).unwrap();
    assert_eq!(
        body,
        json!({
            "id": outgoing.id(),
            "report": {
                "kind": "bug",
                "title": "The PDF misses my photo",
                "area": "pdf",
                "steps": "1. Added a photo\n2. Pressed \"Download\" 漢字",
                "expected": "It shows.",
                "actual": "It does not.",
                "frequency": "always",
                "name": "",
            },
            "details": {
                "app": "2.0.0",
                "os": body["details"]["os"],
                "language": "English",
                "page": "Editor",
            },
        })
    );
    assert_eq!(outgoing.id().len(), 36);
}

#[test]
fn reads_every_answer_of_the_contract() {
    let wait = Some(Duration::from_secs(12));
    let error = |status, code: &str| {
        let body = json!({ "error": code }).to_string();
        outcome(answer(status, "Retry-After: 12\r\n", &body))
    };
    let filed = outcome(answer(200, "", &json!({ "url": URL }).to_string()));
    assert_eq!(filed, Outcome::Filed { url: URL.into() });
    for (status, code) in [
        (400, "invalid-payload"),
        (405, "method-not-allowed"),
        (413, "payload-too-large"),
        (415, "unsupported-media-type"),
    ] {
        assert_eq!(error(status, code), Outcome::Refused { status });
    }
    // The site before the endpoint, and a server that failed on the way.
    let empty = |status| outcome(answer(status, "", ""));
    assert_eq!(empty(405), Outcome::Unexpected { status: 405 });
    assert_eq!(empty(404), Outcome::Unexpected { status: 404 });
    for status in [500, 502, 503, 504, 520] {
        assert_eq!(empty(status), Outcome::NoAnswer);
    }
    assert_eq!(error(500, "oops"), Outcome::NoAnswer);
    assert_eq!(error(409, "in-progress"), Outcome::InProgress { wait });
    assert_eq!(error(409, "id-reused"), Outcome::IdReused);
    assert_eq!(error(429, "rate-limited"), Outcome::RateLimited { wait });
    assert_eq!(error(429, "daily-limit"), Outcome::DailyLimit { wait });
    assert_eq!(error(502, "github-error"), Outcome::GithubRefused);
    assert_eq!(error(502, "github-unconfirmed"), Outcome::Unconfirmed);
    assert_eq!(error(503, "feedback-disabled"), Outcome::Disabled);
    assert_eq!(
        error(503, "limiter-unavailable"),
        Outcome::LimiterUnavailable
    );
    assert!(!Outcome::Unconfirmed.can_send_again());
    assert!(Outcome::NoAnswer.can_send_again());
}

#[test]
fn reads_an_answer_outside_the_contract_by_its_status() {
    let page = "<!doctype html><title>Not found</title>";
    assert_eq!(
        outcome(answer(404, "", page)),
        Outcome::Unexpected { status: 404 }
    );
    assert_eq!(
        outcome(answer(429, "Retry-After: soon\r\n", page)),
        Outcome::RateLimited { wait: None }
    );
    assert_eq!(outcome(answer(503, "", "")), Outcome::NoAnswer);
    assert_eq!(outcome(answer(502, "", page)), Outcome::NoAnswer);
    // A sign-in page of a public network is not a filed report.
    assert_eq!(outcome(answer(200, "", page)), Outcome::Unconfirmed);
    for url in [
        "javascript:alert(1)",
        "https://github.com.evil.test/x",
        "http://github.com/x",
        "https://a@github.com/x",
        "file:///c:/x",
    ] {
        let body = json!({ "url": url }).to_string();
        assert_eq!(
            outcome(answer(201, "", &body)),
            Outcome::Unconfirmed,
            "{url}"
        );
    }
    // A report never follows a redirect to another place.
    let redirect = answer(302, "Location: http://127.0.0.1:1/\r\n", "");
    assert_eq!(outcome(redirect), Outcome::Unexpected { status: 302 });
    let long = answer(
        201,
        "",
        &format!("{{\"url\":\"{URL}\",\"x\":\"{}\"}}", "x".repeat(200_000)),
    );
    assert_eq!(outcome(long), Outcome::Unconfirmed);
}

#[test]
fn tells_a_lost_answer_from_a_server_it_did_not_reach() {
    assert_eq!(outcome(String::new()), Outcome::NoAnswer);
    assert_eq!(outcome("nonsense\r\n\r\n".into()), Outcome::NoAnswer);

    let closed = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://{}/", closed.local_addr().unwrap());
    drop(closed);
    let client = Client::with_timeout(&address, Duration::from_secs(5)).unwrap();
    assert!(matches!(
        client.send(&outgoing()),
        Outcome::NotReached | Outcome::NoAnswer
    ));
}

#[test]
fn stops_waiting_for_a_server_that_says_nothing_or_drips() {
    for drips in [false, true] {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = format!("http://{}/", listener.local_addr().unwrap());
        thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            read_request(&mut stream);
            for _ in 0..100 {
                if drips && stream.write_all(b"H").is_err() {
                    return;
                }
                thread::sleep(Duration::from_millis(100));
            }
        });
        let start = Instant::now();
        let client = Client::with_timeout(&address, Duration::from_millis(700)).unwrap();
        assert_eq!(client.send(&outgoing()), Outcome::NoAnswer);
        assert!(start.elapsed() < Duration::from_secs(5));
    }
    assert!(TIMEOUT >= Duration::from_secs(20));
}

#[test]
fn keeps_one_id_for_a_report_and_its_retries() {
    let (address, requests) = serve(vec![
        String::new(),
        answer(200, "", &json!({ "url": URL }).to_string()),
    ]);
    let client = Client::new(&address).unwrap();
    let details = Details::of_app("2.0.0", WordingLanguage::English, Page::Library, None);
    let report = form().report().unwrap();
    let first = Outgoing::prepare(None, &report, Some(&details)).unwrap();
    assert_eq!(client.send(&first), Outcome::NoAnswer);
    let second = Outgoing::prepare(Some(first.clone()), &report, Some(&details)).unwrap();
    assert_eq!(client.send(&second), Outcome::Filed { url: URL.into() });
    assert_eq!(requests.recv().unwrap().1, requests.recv().unwrap().1);

    let mut changed = form();
    changed.set_text(Field::Actual, "Something else.");
    let other = Outgoing::prepare(Some(first.clone()), &changed.report().unwrap(), None).unwrap();
    assert_ne!(other.id(), first.id());
    assert_ne!(first.clone().with_new_id().id(), first.id());
}

#[test]
fn shares_no_details_that_the_person_left_out() {
    let sent = Outgoing::prepare(None, &form().report().unwrap(), None).unwrap();
    let body: Value = serde_json::from_str(&sent.body()).unwrap();
    assert_eq!(
        body["details"],
        json!({ "app": "Not shared", "os": "Not shared" })
    );
}

#[test]
fn keeps_the_longest_report_under_the_limit_of_the_server() {
    let mut form = form();
    form.set_text(Field::Title, "漢".repeat(90));
    form.set_text(Field::Name, "漢".repeat(80));
    let long = [Field::Steps, Field::Expected, Field::Actual];
    for field in long {
        form.set_text(field, "漢".repeat(4000));
    }
    let report = form.report().unwrap();
    let body = Outgoing::prepare(None, &report, None).unwrap().body();
    assert!(body.len() <= 40 * 1024);
    for field in long {
        form.set_text(field, "\u{1}".repeat(4000));
    }
    let report = form.report().unwrap();
    assert_eq!(Outgoing::prepare(None, &report, None), Err(TooLarge));
}

#[test]
fn takes_only_a_safe_address() {
    for address in [
        "",
        "x",
        "http://example.test/",
        "ftp://127.0.0.1/",
        "file:///c:/x",
        "http://127.0.0.1.example.test/",
    ] {
        assert!(Client::new(address).is_err(), "{address}");
    }
    assert!(Client::new("https://example.test/").is_ok());
    assert!(Client::new("http://[::1]:9/").is_ok());
}

fn similar(answer: String) -> Option<Vec<SimilarIssue>> {
    let (address, _requests) = serve(vec![answer]);
    Client::new(&address).unwrap().similar("photo missing")
}

#[test]
fn a_search_sends_the_words_of_the_title_and_nothing_else() {
    let issue = json!({ "number": 7, "title": "PDF", "state": "open", "url": URL });
    let body = json!({ "issues": [issue] }).to_string();
    let (address, requests) = serve(vec![answer(200, "", &body)]);
    let query = similar_query("The PDF: misses my photo? \u{6f22}");
    let found = Client::new(&address).unwrap().similar(&query);
    let wanted = SimilarIssue {
        number: 7,
        title: "PDF".into(),
        is_open: true,
        url: URL.into(),
    };
    assert_eq!(found, Some(vec![wanted]));
    let (head, body) = requests.recv().unwrap();
    let line = head.lines().next().unwrap();
    assert!(
        line.ends_with("?q=The%20PDF%20misses%20my%20photo%20%E6%BC%A2 HTTP/1.1"),
        "{line}"
    );
    assert!(body.is_empty());
}

#[test]
fn a_search_takes_only_issues_that_it_can_open() {
    let issue =
        |state: &str, url: &str| json!({ "number": 7, "title": "PDF", "state": state, "url": url });
    let body = json!({ "issues": [
        issue("open", "https://x.test/7"),
        issue("open", "javascript:alert(1)"),
        issue("merged", URL),
        issue("closed", URL),
        null,
    ]});
    let found = similar(answer(200, "", &body.to_string())).unwrap();
    assert_eq!(found.len(), 1);
    assert!(!found[0].is_open);
}

#[test]
fn a_search_that_fails_finds_nothing() {
    assert_eq!(similar(answer(503, "", "{}")), Some(vec![]));
    assert_eq!(similar(answer(404, "", "<!doctype html>")), Some(vec![]));
    assert_eq!(similar(answer(200, "", r#"{"issues":{}}"#)), Some(vec![]));
    assert_eq!(similar(answer(200, "", "<!doctype html>")), None);
    // Nobody listens there.
    let client = Client::new("http://127.0.0.1:1/api/feedback/similar").unwrap();
    assert_eq!(client.similar("photo missing"), None);
}
