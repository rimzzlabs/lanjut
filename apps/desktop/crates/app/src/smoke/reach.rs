//! The guides, and a report from the first question to each answer of the
//! server. The server is a thread of this test on this computer, and what the
//! app would open in the browser only goes into a list.

use std::cell::RefCell;
use std::io::{Read as _, Write as _};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex, PoisonError};

use lanjut_core::feedback::{Account, Field, Kind, NEW_ISSUE_URL, Outcome};
use lanjut_core::guide::Link;
use serde_json::Value;

use super::*;
use crate::feedback::{FeedbackView, Sent, Step, Trouble, outside};
use crate::guide::GuideView;
use crate::workspace::Page;

const ISSUE: &str = "https://github.com/rimzzlabs/lanjut/issues/7";
/// What the server answers, one after the other.
const ANSWERS: [(u16, &str); 6] = [
    (404, "<!doctype html>"),
    (429, r#"{"error":"rate-limited"}"#),
    (503, r#"{"error":"feedback-disabled"}"#),
    (409, r#"{"error":"id-reused"}"#),
    (502, r#"{"error":"github-unconfirmed"}"#),
    (
        201,
        r#"{"url":"https://github.com/rimzzlabs/lanjut/issues/7"}"#,
    ),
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
        self.guides(&opened, cx).await?;
        self.report(&bodies, &opened, cx).await?;
        self.report_in_browser(&bodies, &opened, cx).await?;
        self.update(cx, |workspace, window, cx| {
            workspace.update(cx, |workspace, cx| workspace.close(window, cx));
        })
    }

    async fn guides(&self, opened: &RefCell<Vec<String>>, cx: &mut AsyncApp) -> Check {
        self.update(cx, |workspace, window, cx| {
            workspace.update(cx, |workspace, cx| workspace.show_guide(window, cx));
        })?;
        self.draw("guide-list", cx).await?;
        let view = self
            .update(cx, |workspace, _, cx| workspace.read(cx).guide.clone())?
            .ok_or("the guides did not open")?;
        let follow = |link: Link, cx: &mut AsyncApp| {
            self.update(cx, |_, _, cx| {
                view.update(cx, |view, cx| view.follow(&link, cx));
            })
        };
        for guide in lanjut_core::guide::guides("en") {
            follow(Link::Guide(guide.slug.clone(), None), cx)?;
            self.draw(&format!("guide-{}", guide.slug), cx).await?;
            let last = guide.contents.last().ok_or("a guide has no headings")?;
            follow(Link::Heading(last.id.clone()), cx)?;
            self.draw(&format!("guide-{}-end", guide.slug), cx).await?;
            let (shown, top) = self.update(cx, |_, _, cx| {
                let view = view.read(cx);
                (view.shown().map(ToOwned::to_owned), view.scrolled())
            })?;
            ensure(
                shown.as_ref() == Some(&guide.slug),
                "a link to a guide did not open it",
            )?;
            ensure(top > px(300.0), "a link to a heading did not scroll to it")?;
        }
        // The keys scroll the page without a click in it first.
        self.key("home", cx).await?;
        let top = self.update(cx, |_, _, cx| view.read(cx).scrolled())?;
        ensure(top == px(0.0), "Home did not go to the start of a guide")?;
        self.key("pagedown", cx).await?;
        let top = self.update(cx, |_, _, cx| view.read(cx).scrolled())?;
        ensure(top > px(300.0), "Page Down did not scroll a guide")?;
        ensure(
            opened.borrow().is_empty(),
            "a link between guides went to the browser",
        )?;
        follow(Link::Site("/privacy".into()), cx)?;
        ensure(
            opened
                .borrow_mut()
                .drain(..)
                .eq(["https://lanjut.org/privacy"]),
            "a page of the site did not go to the browser",
        )?;
        self.guide_sample(&view, cx).await?;
        follow(Link::Templates(Some("klasik".into())), cx)?;
        self.draw("guide-to-template", cx).await?;
        let page = self.update(cx, |workspace, _, cx| workspace.read(cx).page)?;
        ensure(
            page == Page::Templates,
            "a guide did not lead to the templates",
        )
    }

    /// A tile of the gallery shows its template at full size.
    async fn guide_sample(&self, view: &Entity<GuideView>, cx: &mut AsyncApp) -> Check {
        self.update(cx, |_, window, cx| {
            view.update(cx, |view, cx| {
                view.show(Some("ats-resume-examples"), None, cx);
                view.show_first_sample(window, cx);
            });
        })?;
        self.draw("guide-sample", cx).await?;
        cx.background_executor().timer(ANIMATION).await;
        self.draw("guide-sample", cx).await?;
        let (open, pages) = self.update(cx, |_, window, cx| {
            let sample = view.read(cx).sample();
            let pages = sample.map_or(0, |sample| sample.read(cx).page_count());
            let open = window.has_active_dialog(cx);
            window.close_all_dialogs(cx);
            (open, pages)
        })?;
        ensure(open && pages > 0, "a sample did not open at full size")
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
            sent(bodies).len() == ANSWERS.len(),
            "a report for GitHub went to the server too",
        )
    }
}
