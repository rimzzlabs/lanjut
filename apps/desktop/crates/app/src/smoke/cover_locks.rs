//! A letter that two programs have open. The lock is the one of its résumé.
//! This program is the first one, and it starts the second one, hidden too.
//! They wait for each other as in `locks.rs`.

use std::process::Command;

use super::*;
use crate::editor::letter::LetterAct;

/// The name of the second program's part. It never runs by itself.
pub const SECOND: &str = "cover-second";

impl Smoke {
    fn letter_company(&self, cx: &mut AsyncApp) -> Check<String> {
        Ok(self.letter_now(cx)?.recipient.company)
    }

    async fn letter_is_free(&self, cx: &mut AsyncApp) -> Check {
        self.edit_here(cx)?;
        self.until("the letter did not come over", cx, |this, cx| {
            Ok(!this.is_frozen(cx)?)
        })
        .await?;
        self.settled(cx).await
    }

    /// Nothing that a person can do changes a frozen letter, or makes one.
    async fn letter_rests(&self, company: &str, cx: &mut AsyncApp) -> Check {
        self.set_company("Never", cx)?;
        self.act(cx, |editor, window, cx| editor.undo(window, cx))?;
        for act in [LetterAct::New, LetterAct::Duplicate] {
            self.ask_letter(act, cx).await?;
        }
        let id = self.letter_now(cx)?.id;
        self.ask_letter(LetterAct::Delete(id), cx).await?;
        let edits = self.act(cx, |editor, _, _| editor.edits_page())?;
        ensure(
            self.is_frozen(cx)? && !edits && !self.asks(cx)? && self.letter_company(cx)? == company,
            "a frozen letter changed",
        )?;
        ensure(
            self.letters_now()?.len() == 1,
            "a frozen résumé got another letter",
        )
    }

    pub(super) async fn cover_locks(&self, cx: &mut AsyncApp) -> Check {
        self.watch(cx)?;
        let resume = self.open_id(cx)?;
        self.ask_letter(LetterAct::New, cx).await?;
        self.set_company("First", cx)?;
        self.settle_here(cx)?;
        let letter = self.letter_now(cx)?.id;
        std::fs::write(self.folder.join("signal-id"), &resume).map_err(text)?;
        std::fs::write(self.folder.join("signal-letter"), &letter).map_err(text)?;
        let mut program = Command::new(std::env::current_exe().map_err(text)?);
        program.arg(format!("{SMOKE}={SECOND}"));
        program.arg(format!("{}{}", locks::FOLDER, self.folder.display()));
        program.args(std::env::args().filter(|argument| argument.starts_with(PICTURES)));
        let mut second = locks::Second(program.spawn().map_err(text)?);

        // The other window takes it right after the last key.
        self.hear("frozen", cx).await?;
        self.set_company("Typed", cx)?;
        self.say("typed")?;
        self.hear("took", cx).await?;
        self.draw("cover-lock-lost", cx).await?;
        self.letter_rests("Typed", cx).await?;
        // The way back to the letter shows what the other window saved.
        self.ask_letter(LetterAct::Resume, cx).await?;
        self.ask_letter(LetterAct::Show(letter.clone()), cx).await?;
        ensure(
            self.letter_company(cx)? == "Theirs",
            "a frozen letter is not its stored copy",
        )?;
        self.letter_is_free(cx).await?;
        self.set_company("Back", cx)?;
        self.settle_here(cx)?;
        ensure(
            self.stored_company(&letter)? == "Back" && !self.asks(cx)?,
            "the first window cannot save again",
        )?;
        self.say("back")?;

        // The other window deletes the letter that shows here.
        self.hear("deleted", cx).await?;
        self.until("nobody asked about the deleted letter", cx, |this, cx| {
            this.asks(cx)
        })
        .await?;
        self.draw("cover-lock-deleted", cx).await?;
        self.press(0, cx).await?;
        ensure(
            self.letters_now()?.is_empty()
                && self.act(cx, |editor, _, _| !editor.shows_letter())?,
            "the deleted letter stayed",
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
    pub(super) async fn cover_second(&self, cx: &mut AsyncApp) -> Check {
        let done = self.cover_second_steps(cx).await;
        if done.is_err() {
            self.say("failed")?;
        }
        done
    }

    async fn cover_second_steps(&self, cx: &mut AsyncApp) -> Check {
        self.watch(cx)?;
        let read = |name: &str| std::fs::read_to_string(self.folder.join(name)).map_err(text);
        let (resume, letter) = (read("signal-id")?, read("signal-letter")?);
        self.go_to(&resume, cx)?;
        self.ask_letter(LetterAct::Show(letter.clone()), cx).await?;
        self.draw("cover-lock-frozen", cx).await?;
        self.letter_rests("First", cx).await?;
        self.say("frozen")?;
        self.hear("typed", cx).await?;
        self.letter_is_free(cx).await?;
        ensure(
            self.letter_company(cx)? == "Typed" && !self.asks(cx)?,
            "the handover lost what the first window typed last",
        )?;
        self.set_company("Theirs", cx)?;
        self.settle_here(cx)?;
        self.say("took")?;
        self.hear("back", cx).await?;
        let shown = self.is_frozen(cx)?;
        ensure(shown, "the second window kept the letter")?;
        self.letter_is_free(cx).await?;
        ensure(
            self.letter_company(cx)? == "Back",
            "the letter came back without the text of the first window",
        )?;
        self.update(cx, |workspace, window, cx| {
            workspace.update(cx, |workspace, cx| {
                workspace.delete_letter(&letter, "Back", window, cx);
            });
        })?;
        ensure(self.letters_now()?.is_empty(), "the letter did not go")?;
        self.say("deleted")?;
        self.hear("end", cx).await
    }
}
