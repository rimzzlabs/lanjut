//! The page of a résumé that another program edits. This program is the first
//! one, and it starts the second one, hidden too. Both work with the mouse and
//! the keys on their page, and wait for each other as in `locks.rs`.

use std::process::Command;

use lanjut_core::page_text::{Address, read_line};
use lanjut_core::registry::SectionKind;

use super::*;

/// The name of the second program's part. It never runs by itself.
pub const SECOND: &str = "page-second";
/// The parts of the edit on the page.
pub const PARTS: [&str; 8] = [
    "page",
    "page-templates",
    "page-values",
    "page-contacts",
    "page-gone",
    "page-points",
    "page-rest",
    "page-locks",
];

impl Smoke {
    pub(super) async fn page_part(&self, part: &str, cx: &mut AsyncApp) -> Check {
        match part {
            "page" => self.page_text(cx).await,
            "page-values" => self.page_values(cx).await,
            "page-contacts" => self.page_contact_forms(cx).await,
            "page-gone" => self.page_gone(cx).await,
            "page-points" => self.page_points(cx).await,
            "page-rest" => self.page_rest(cx).await,
            "page-locks" => self.page_locks(cx).await,
            _ => {
                self.settled(cx).await?;
                self.page_templates(cx).await
            }
        }
    }

    fn job_on_disk(&self, id: &str, job: &Address) -> Check<String> {
        let stored = self.on_disk(id)?.ok_or("the résumé is not on disk")?;
        read_line(&stored, job).ok_or_else(|| "the job is not on disk".into())
    }

    /// Nothing on the page is open, and no click and no key opens or changes
    /// anything.
    async fn page_rests(&self, job: &Address, cx: &mut AsyncApp) -> Check {
        self.settled(cx).await?;
        let before = self.now(cx)?;
        let places = std::fs::read_to_string(self.folder.join("signal-places"));
        let places = places.map_err(text)?;
        ensure(
            self.is_frozen(cx)?
                && self.field(cx)?.is_none()
                && !self.act(cx, |editor, _, _| {
                    editor.edits_page() || editor.has_open_value()
                })?,
            "a frozen page has something open",
        )?;
        ensure(
            self.printed(job, cx)?.is_empty(),
            "a frozen page still tells where its texts are",
        )?;
        for place in places.lines() {
            let (x, y) = place.split_once(' ').ok_or("no place")?;
            let (x, y) = (x.parse().map_err(text)?, y.parse().map_err(text)?);
            self.click(x, y, cx).await?;
            for key in ["enter", "x", "down", "backspace", "ctrl-z"] {
                self.key(key, cx).await?;
            }
            ensure(
                self.field(cx)?.is_none()
                    && !self.act(cx, |editor, _, _| editor.has_open_value())?,
                &format!("a frozen page opened something at {place}"),
            )?;
        }
        let after = self.now(cx)?;
        ensure(after.id == before.id, "the keys went to another résumé")?;
        ensure(after == before, "a frozen page changed")
    }

    async fn page_comes_back(&self, cx: &mut AsyncApp) -> Check {
        self.edit_here(cx)?;
        self.until("the résumé did not come over", cx, |this, cx| {
            Ok(!this.is_frozen(cx)?)
        })
        .await?;
        self.settled(cx).await?;
        ensure(
            self.act(cx, |editor, _, _| editor.edits_page())?,
            "the page takes no edits after the résumé came over",
        )
    }

    pub(super) async fn page_locks(&self, cx: &mut AsyncApp) -> Check {
        self.watch(cx)?;
        self.settled(cx).await?;
        let id = self.open_id(cx)?;
        let job = self.entry(SectionKind::Experience, "title", cx)?;
        let date = self.entry(SectionKind::Experience, "startDate", cx)?;
        // A frozen page does not know where its texts are, so both programs
        // click at the places that this one sees now. Their windows are equal.
        let mut places = String::new();
        for address in [&job, &date] {
            let lines = self.printed(address, cx)?;
            let spot = &lines.first().ok_or("a text is not on the page")?;
            let (x, y) = (spot.spot.x + 4.0, spot.spot.y + spot.spot.height / 2.0);
            let place = self.on_window(spot.page, x, y, cx)?;
            places += &format!("{} {}\n", f32::from(place.x), super::speed::down(place));
        }
        std::fs::write(self.folder.join("signal-places"), places).map_err(text)?;
        std::fs::write(self.folder.join("signal-id"), &id).map_err(text)?;
        let mut program = Command::new(std::env::current_exe().map_err(text)?);
        program.arg(format!("{SMOKE}={SECOND}"));
        program.arg(format!("{}{}", locks::FOLDER, self.folder.display()));
        program.args(std::env::args().filter(|argument| argument.starts_with(PICTURES)));
        let mut second = locks::Second(program.spawn().map_err(text)?);

        // The other window takes the résumé with the caret in a job title, and
        // right after the last key.
        self.hear("frozen", cx).await?;
        self.click_text(&job, 0, cx).await?;
        ensure(self.field(cx)?.is_some(), "the job title did not open")?;
        self.type_fast("One ", cx)?;
        self.say("typed")?;
        self.hear("took", cx).await?;
        self.draw("page-lock-lost", cx).await?;
        self.page_rests(&job, cx).await?;
        ensure(
            self.job_on_disk(&id, &job)?.starts_with("Two One "),
            "the first window wrote over the second",
        )?;

        // It comes back with the text of the other window, and goes again
        // while a list is open.
        self.page_comes_back(cx).await?;
        ensure(
            self.line_value(&job, cx)?.starts_with("Two One "),
            "the résumé came back without the text of the other window",
        )?;
        self.open_page_value(&date, cx).await?;
        self.say("list")?;
        self.hear("took-again", cx).await?;
        self.page_rests(&job, cx).await?;

        // The last visit types here again.
        self.page_comes_back(cx).await?;
        self.click_text(&job, 0, cx).await?;
        self.type_fast("Three ", cx)?;
        self.settle_here(cx)?;
        ensure(
            self.job_on_disk(&id, &job)?.starts_with("Three Two One "),
            "the first window cannot save its page again",
        )?;
        self.say("end")?;
        for _ in 0..500 {
            if let Some(done) = second.0.try_wait().map_err(text)? {
                return ensure(done.success(), "the second program failed");
            }
            cx.background_executor()
                .timer(Duration::from_millis(20))
                .await;
        }
        Err("the second program did not end".into())
    }

    /// What the second program does.
    pub(super) async fn page_second(&self, cx: &mut AsyncApp) -> Check {
        let done = self.page_second_steps(cx).await;
        if done.is_err() {
            self.say("failed")?;
        }
        done
    }

    async fn page_second_steps(&self, cx: &mut AsyncApp) -> Check {
        self.watch(cx)?;
        let id = std::fs::read_to_string(self.folder.join("signal-id")).map_err(text)?;
        self.go_to(&id, cx)?;
        self.settled(cx).await?;
        let job = self.entry(SectionKind::Experience, "title", cx)?;
        self.draw("page-lock-frozen", cx).await?;
        self.page_rests(&job, cx).await?;
        self.say("frozen")?;

        self.hear("typed", cx).await?;
        self.page_comes_back(cx).await?;
        ensure(
            self.line_value(&job, cx)?.starts_with("One "),
            "the handover lost what the page of the first window took last",
        )?;
        self.click_text(&job, 0, cx).await?;
        self.type_fast("Two ", cx)?;
        self.settle_here(cx)?;
        self.say("took")?;

        self.hear("list", cx).await?;
        self.page_comes_back(cx).await?;
        self.say("took-again")?;
        self.hear("end", cx).await?;
        self.page_rests(&job, cx).await
    }
}
