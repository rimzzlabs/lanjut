//! The search for similar issues, against a server on this computer: when it
//! asks, what it sends, and that the form never waits for it.

use std::cell::RefCell;
use std::io::{Read as _, Write as _};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex, PoisonError};

use lanjut_core::feedback::Field;
use lanjut_core::words::{LANGUAGES, set_language};

use super::*;
use crate::feedback::{FeedbackView, Step, outside};

const FOUND: &str = r#"{"issues":[
    {"number":12,"title":"PDF misses the photo in the header","state":"open","url":"https://github.com/rimzzlabs/lanjut/issues/12"},
    {"number":7,"title":"A photo that is very wide is cut on the right side of the page in the PDF and in the Word file too","state":"closed","url":"https://github.com/rimzzlabs/lanjut/issues/7"},
    {"number":3,"title":"Somewhere else","state":"open","url":"https://x.test/3"}]}"#;

type Lines = Arc<Mutex<Vec<String>>>;

fn answer(mut stream: TcpStream, lines: &Lines) {
    let mut bytes = [0; 4096];
    let count = stream.read(&mut bytes).unwrap_or(0);
    let head = String::from_utf8_lossy(&bytes[..count]);
    let line = head.lines().next().unwrap_or_default().to_owned();
    lines
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .push(line.clone());
    let (status, body) = if line.contains("broken") {
        (503, "")
    } else {
        (200, FOUND)
    };
    if line.contains("slow") {
        std::thread::sleep(Duration::from_secs(3));
    }
    let answer = format!(
        "HTTP/1.1 {status} X\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    stream.write_all(answer.as_bytes()).ok();
}

fn serve() -> Check<(u16, Lines)> {
    let listener = TcpListener::bind("127.0.0.1:0").map_err(text)?;
    let port = listener.local_addr().map_err(text)?.port();
    let lines = Lines::default();
    let kept = lines.clone();
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let kept = kept.clone();
            std::thread::spawn(move || answer(stream, &kept));
        }
    });
    Ok((port, lines))
}

fn asked(lines: &Lines) -> Vec<String> {
    lines.lock().unwrap_or_else(PoisonError::into_inner).clone()
}

impl Smoke {
    fn found(&self, cx: &mut AsyncApp) -> Check<usize> {
        let view = self.feedback_form(cx)?;
        self.update(cx, |_, _, cx| view.read(cx).similar().len())
    }

    /// Writes another title over the one that is there.
    async fn retitle(&self, title: &str, cx: &mut AsyncApp) -> Check {
        self.key("ctrl-a", cx).await?;
        self.type_fast(title, cx)?;
        self.still(cx).await
    }

    async fn waits(&self, time: u64, cx: &mut AsyncApp) -> Check {
        cx.background_executor()
            .timer(Duration::from_millis(time))
            .await;
        self.still(cx).await
    }

    /// The list in the smallest window, and the note of the last step in a
    /// tall one, which shows all of it.
    async fn in_each_language(&self, view: &Entity<FeedbackView>, cx: &mut AsyncApp) -> Check {
        let go_to = |step: Step, cx: &mut AsyncApp| {
            self.update(cx, |_, _, cx| {
                view.update(cx, |view, cx| {
                    view.step = step;
                    cx.notify();
                });
            })
        };
        for (step, height) in [(Step::Details, 600), (Step::Review, 1500)] {
            self.resize_both(900, height, cx).await?;
            go_to(step, cx)?;
            for language in LANGUAGES {
                set_language(language);
                self.draw(&format!("similar-{step:?}-{language}"), cx)
                    .await?;
            }
            set_language(LANGUAGES[0]);
        }
        go_to(Step::Details, cx)?;
        self.resize(900, cx).await
    }

    pub(super) async fn similar(&self, cx: &mut AsyncApp) -> Check {
        ensure(
            self.update(cx, |_, _, cx| outside::similar(cx).is_none())?,
            "the smoke test started with the real address",
        )?;
        let (port, lines) = serve()?;
        let opened = Rc::new(RefCell::new(Vec::<String>::new()));
        let list = opened.clone();
        self.update(cx, |_, _, cx| {
            let open = move |address: &str, _: &mut App| list.borrow_mut().push(address.into());
            outside::pretend(port, open, cx);
            outside::pretend_similar(port, cx);
        })?;
        self.update(cx, |workspace, window, cx| {
            workspace.update(cx, |workspace, cx| workspace.show_feedback(window, cx));
        })?;
        self.settled(cx).await?;
        self.next(cx).await?;
        self.next(cx).await?;

        self.type_fast("PDF: a?", cx)?;
        self.waits(900, cx).await?;
        ensure(asked(&lines).is_empty(), "a short title was sent")?;
        self.retitle("PDF: misses my photo & \"name\"!", cx).await?;
        self.waits(1500, cx).await?;
        ensure(
            asked(&lines)
                == ["GET /api/feedback/similar?q=PDF%20misses%20my%20photo%20name HTTP/1.1"],
            &format!("the search sent something else: {:?}", asked(&lines)),
        )?;
        ensure(self.found(cx)? == 2, "the similar issues do not show")?;
        self.draw_both("similar", cx).await?;
        // The first row. The helper counts from below the strip of the window.
        self.click(1000.0, 403.0, cx).await?;
        ensure(
            opened.borrow().as_slice() == ["https://github.com/rimzzlabs/lanjut/issues/12"],
            &format!("a click did not open the issue: {:?}", opened.borrow()),
        )?;

        // A slow answer holds nothing up, and what is there stays until then.
        let view = self.feedback_form(cx)?;
        self.update(cx, |_, window, cx| {
            view.update(cx, |view, cx| view.focus_field(Field::Title, window, cx));
        })?;
        self.retitle("A slow search for a photo", cx).await?;
        self.waits(700, cx).await?;
        self.next(cx).await?;
        self.type_fast("I did this", cx)?;
        self.still(cx).await?;
        let typed = self.update(cx, |_, _, cx| {
            let view = view.read(cx);
            view.step == Step::Details && view.form.text(Field::Steps) == "I did this"
        })?;
        ensure(
            typed && self.found(cx)? == 2,
            "the form waited for the search",
        )?;
        self.waits(3200, cx).await?;

        self.update(cx, |_, window, cx| {
            view.update(cx, |view, cx| view.focus_field(Field::Title, window, cx));
        })?;
        self.retitle("A broken search for a photo", cx).await?;
        self.waits(1500, cx).await?;
        ensure(self.found(cx)? == 0, "a failed search shows issues")?;
        self.resize(900, cx).await?;
        self.retitle("Another title with a photo", cx).await?;
        self.waits(1500, cx).await?;
        ensure(self.found(cx)? == 2, "the next search shows nothing")?;
        self.draw_both("similar-narrow", cx).await?;
        self.in_each_language(&view, cx).await?;
        self.retitle("Photo", cx).await?;
        ensure(self.found(cx)? == 0, "a short title shows issues")?;
        ensure(
            asked(&lines).len() == 4,
            &format!("the app searched too often: {:?}", asked(&lines)),
        )?;
        self.resize(WIDTH, cx).await
    }
}
