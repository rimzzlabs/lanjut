//! A report from the first question to each answer of the
//! server. The server is a thread of this test on this computer, and what the
//! app would open in the browser only goes into a list.

use std::cell::RefCell;
use std::io::{Read as _, Write as _};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex, PoisonError};

use lanjut_core::feedback::{Account, Field, Kind, NEW_ISSUE_URL, Outcome};
use serde_json::Value;

use super::*;
use crate::feedback::{FeedbackView, Sent, Step, Trouble, outside};

const ISSUE: &str = "https://github.com/rimzzlabs/lanjut/issues/7";
/// What the server answers, one after the other.
const ANSWERS: [(u16, &str); 7] = [
    (404, "<!doctype html>"),
    (429, r#"{"error":"rate-limited"}"#),
    (503, r#"{"error":"feedback-disabled"}"#),
    (409, r#"{"error":"id-reused"}"#),
    (502, r#"{"error":"github-unconfirmed"}"#),
    (
        201,
        r#"{"url":"https://github.com/rimzzlabs/lanjut/issues/7"}"#,
    ),
    (503, r#"{"error":"feedback-disabled"}"#),
];

type Bodies = Arc<Mutex<Vec<Value>>>;

/// Reads the body of one request.
fn request(stream: &mut TcpStream) -> Option<Value> {
    stream.set_read_timeout(Some(Duration::from_secs(5))).ok()?;
    let (mut bytes, mut part) = (Vec::new(), [0; 4096]);
    loop {
        let count = stream.read(&mut part).ok().filter(|count| *count > 0)?;
        bytes.extend_from_slice(&part[..count]);
        let text = String::from_utf8_lossy(&bytes);
        let Some((head, body)) = text.split_once("\r\n\r\n") else {
            continue;
        };
        let head = head.to_lowercase();
        let length = head
            .lines()
            .find_map(|line| line.strip_prefix("content-length: ")?.parse().ok());
        if body.len() >= length.unwrap_or(0) {
            return serde_json::from_str(body).ok();
        }
    }
}

/// Starts the server and gives its port, and the reports that reach it.
fn serve() -> Check<(u16, Bodies)> {
    let listener = TcpListener::bind("127.0.0.1:0").map_err(text)?;
    let port = listener.local_addr().map_err(text)?.port();
    let bodies = Bodies::default();
    let kept = bodies.clone();
    std::thread::spawn(move || {
        for (status, body) in ANSWERS {
            let Ok((mut stream, _)) = listener.accept() else {
                return;
            };
            let Some(sent) = request(&mut stream) else {
                return;
            };
            kept.lock()
                .unwrap_or_else(PoisonError::into_inner)
                .push(sent);
            let answer = format!(
                "HTTP/1.1 {status} X\r\nRetry-After: 600\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            stream.write_all(answer.as_bytes()).ok();
        }
    });
    Ok((port, bodies))
}

fn sent(bodies: &Bodies) -> Vec<Value> {
    bodies
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .clone()
}

impl Smoke {
    pub(super) async fn reach(&self, cx: &mut AsyncApp) -> Check {
        ensure(
            self.update(cx, |_, _, cx| outside::reports(cx).is_none())?,
            "the smoke test started with the real address",
        )?;
        let (port, bodies) = serve()?;
        let opened = Rc::new(RefCell::new(Vec::new()));
        let list = opened.clone();
        self.update(cx, |_, _, cx| {
            let open = move |address: &str, _: &mut App| list.borrow_mut().push(address.into());
            outside::pretend(port, open, cx);
        })?;
        self.report(&bodies, &opened, cx).await?;
        self.report_in_browser(&bodies, &opened, cx).await?;
        self.closed_while_sending(&bodies, cx).await?;
        self.update(cx, |workspace, window, cx| {
            workspace.update(cx, |workspace, cx| {
                workspace.close_feedback(window, cx);
                workspace.close(window, cx);
            });
        })
    }

    /// Types in what has the focus. A line break is Enter.
    async fn fill(&self, words: &str, cx: &mut AsyncApp) -> Check {
        for letter in words.chars() {
            let stroke = Keystroke {
                key: letter.to_lowercase().to_string(),
                key_char: Some(letter.to_string()),
                ..Keystroke::default()
            };
            self.update(cx, |_, window, cx| window.dispatch_keystroke(stroke, cx))?;
        }
        self.still(cx).await
    }

    async fn go_on(&self, view: &Entity<FeedbackView>, cx: &mut AsyncApp) -> Check {
        self.update(cx, |_, window, cx| {
            view.update(cx, |view, cx| view.go_on(window, cx));
        })?;
        self.still(cx).await
    }

    /// Presses Send and waits for the answer.
    async fn send(&self, view: &Entity<FeedbackView>, cx: &mut AsyncApp) -> Check {
        self.go_on(view, cx).await?;
        for _ in 0..200 {
            if !self.update(cx, |_, _, cx| view.read(cx).is_sending())? {
                return Ok(());
            }
            cx.background_executor()
                .timer(Duration::from_millis(30))
                .await;
        }
        Err("a report got no answer".into())
    }

    fn step(&self, view: &Entity<FeedbackView>, cx: &mut AsyncApp) -> Check<Step> {
        self.update(cx, |_, _, cx| view.read(cx).step)
    }

    async fn report(
        &self,
        bodies: &Bodies,
        opened: &RefCell<Vec<String>>,
        cx: &mut AsyncApp,
    ) -> Check {
        self.update(cx, |workspace, window, cx| {
            workspace.update(cx, |workspace, cx| {
                workspace.show_templates(window, cx);
                workspace.show_feedback(window, cx);
            });
        })?;
        self.draw("feedback-kind", cx).await?;
        let view = self
            .update(cx, |workspace, _, cx| workspace.read(cx).feedback.clone())?
            .ok_or("the feedback page did not open")?;
        self.go_on(&view, cx).await?;
        // Next goes to the first question that is still empty, each time.
        for (field, words) in [
            (Field::Title, "The PDF misses my photo"),
            (Field::Steps, "Added a photo"),
            (Field::Expected, "It shows"),
            (Field::Actual, "It does not"),
        ] {
            self.go_on(&view, cx).await?;
            if field == Field::Title {
                self.draw("feedback-details", cx).await?;
            }
            ensure(
                self.step(&view, cx)? == Step::Details,
                "a report went on with an empty question",
            )?;
            self.fill(words, cx).await?;
            let (typed, seen) = self.update(cx, |_, _, cx| {
                let view = view.read(cx);
                (view.form.text(field) == words, view.is_in_view(field))
            })?;
            ensure(typed, "Next did not go to the first empty question")?;
            ensure(seen, "the question that Next went to is not on screen")?;
        }
        self.go_on(&view, cx).await?;
        self.draw("feedback-review", cx).await?;
        ensure(
            self.step(&view, cx)? == Step::Review,
            "a full report did not come to its last step",
        )?;
        ensure(
            sent(bodies).is_empty() && opened.borrow().is_empty(),
            "the app sent something before Send",
        )?;
        self.answers(&view, bodies, cx).await?;
        ensure(
            opened.borrow().is_empty(),
            "the app opened the browser by itself",
        )
    }

    async fn answers(
        &self,
        view: &Entity<FeedbackView>,
        bodies: &Bodies,
        cx: &mut AsyncApp,
    ) -> Check {
        let wait = Some(Duration::from_secs(600));
        let expected = [
            ("missing", Outcome::Unexpected { status: 404 }),
            ("limit", Outcome::RateLimited { wait }),
            ("disabled", Outcome::Disabled),
            ("reused", Outcome::IdReused),
            ("unconfirmed", Outcome::Unconfirmed),
        ];
        for (name, outcome) in expected {
            self.send(view, cx).await?;
            self.draw(&format!("feedback-{name}"), cx).await?;
            let (trouble, kept) = self.update(cx, |_, _, cx| {
                let view = view.read(cx);
                let kept = view.form.text(Field::Actual) == "It does not";
                (view.trouble.clone(), kept && view.sent.is_none())
            })?;
            ensure(
                trouble == Some(Trouble::Answer(outcome)),
                &format!("the form does not say what happened: {name}, {trouble:?}"),
            )?;
            ensure(kept, "a failed report lost its text")?;
        }
        // It may be filed, so another press sends nothing.
        self.send(view, cx).await?;
        let all = sent(bodies);
        ensure(
            all.len() == 5,
            "the app sent a report again that may be filed",
        )?;
        ensure(
            all[0] == all[1] && all[1] == all[2] && all[2] == all[3],
            "a retry was not the same report",
        )?;
        ensure(
            all[4]["id"] != all[3]["id"] && all[4]["report"] == all[3]["report"],
            "a used id was sent again",
        )?;
        ensure(
            all[0]["details"]["page"] == "Templates",
            "a report does not name the page it is about",
        )?;
        // Another report goes out again.
        self.update(cx, |_, _, cx| {
            view.update(cx, |view, cx| view.include_details(false, cx));
        })?;
        self.send(view, cx).await?;
        self.draw("feedback-sent", cx).await?;
        let done = self.update(cx, |_, _, cx| view.read(cx).sent.clone())?;
        ensure(
            done == Some(Sent::Filed(ISSUE.into())),
            "a filed report shows no link",
        )?;
        let details = sent(bodies).pop().map(|body| body["details"].clone());
        ensure(
            details == Some(serde_json::json!({ "app": "Not shared", "os": "Not shared" })),
            "technical details were sent although they are off",
        )
    }

    /// With a GitHub account, the app only opens the browser.
    async fn report_in_browser(
        &self,
        bodies: &Bodies,
        opened: &RefCell<Vec<String>>,
        cx: &mut AsyncApp,
    ) -> Check {
        let view = self
            .update(cx, |workspace, _, cx| workspace.read(cx).feedback.clone())?
            .ok_or("the feedback page is gone")?;
        self.update(cx, |_, window, cx| {
            view.update(cx, |view, cx| {
                view.start_again(window, cx);
                view.pick_kind(Kind::Idea, window, cx);
                view.pick_account(Account::Github, cx);
            });
        })?;
        self.draw("feedback-account", cx).await?;
        let clean = self.update(cx, |_, _, cx| {
            view.read(cx).form.text(Field::Title).is_empty()
        })?;
        ensure(clean, "another report starts with the text of the last")?;
        self.go_on(&view, cx).await?;
        for words in ["Copy a resume", "Two countries", "A copy button"] {
            self.go_on(&view, cx).await?;
            self.fill(words, cx).await?;
        }
        self.draw("feedback-idea", cx).await?;
        self.go_on(&view, cx).await?;
        self.draw("feedback-review-github", cx).await?;
        self.go_on(&view, cx).await?;
        self.draw("feedback-github", cx).await?;
        let addresses = opened.borrow();
        ensure(
            addresses.len() == 1 && addresses[0].starts_with(NEW_ISSUE_URL),
            "the report did not open on GitHub, filled in",
        )?;
        ensure(
            sent(bodies).len() == ANSWERS.len() - 1,
            "a report for GitHub went to the server too",
        )
    }
    /// A report that is on the way when the form closes is not lost: the same
    /// form opens again, with what became of it.
    async fn closed_while_sending(&self, bodies: &Bodies, cx: &mut AsyncApp) -> Check {
        let view = self
            .update(cx, |workspace, _, cx| workspace.read(cx).feedback.clone())?
            .ok_or("the feedback form is gone")?;
        self.update(cx, |workspace, window, cx| {
            view.update(cx, |view, cx| {
                view.sent = None;
                view.pick_account(Account::None, cx);
                view.go_on(window, cx);
            });
            ensure(view.read(cx).is_sending(), "the report did not go out")?;
            workspace.update(cx, |workspace, cx| workspace.close_feedback(window, cx));
            Check::Ok(())
        })??;
        for _ in 0..200 {
            if !self.update(cx, |_, _, cx| view.read(cx).is_sending())? {
                break;
            }
            cx.background_executor()
                .timer(Duration::from_millis(30))
                .await;
        }
        self.draw("feedback-left", cx).await?;
        self.update(cx, |workspace, window, cx| {
            workspace.update(cx, |workspace, cx| workspace.show_feedback(window, cx));
        })?;
        self.still(cx).await?;
        let (same, trouble) = self.update(cx, |workspace, _, cx| {
            let now = workspace.read(cx).feedback.clone();
            (now.as_ref() == Some(&view), view.read(cx).trouble.clone())
        })?;
        ensure(
            same && trouble == Some(Trouble::Answer(Outcome::Disabled)),
            "a form that closed while it sent does not say what happened",
        )?;
        ensure(
            sent(bodies).len() == ANSWERS.len(),
            "closing the form changed what was sent",
        )
    }
}
