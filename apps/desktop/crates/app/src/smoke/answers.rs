//! The long answers of the feedback form: their marks and lists, by the
//! keyboard and by the buttons, and what the last step shows of them.

use lanjut_core::feedback::{Answers, Delivery, Field, issue};
use lanjut_core::rich_edit::Mark;

use super::*;
use crate::feedback::{FeedbackView, Step};

const STEPS: &str = "1. Added a **photo**\n2. Pressed <ins>Download</ins>";

impl Smoke {
    pub(super) fn feedback_form(&self, cx: &mut AsyncApp) -> Check<Entity<FeedbackView>> {
        self.update(cx, |workspace, _, cx| workspace.read(cx).feedback.clone())?
            .ok_or_else(|| "no form is open".into())
    }

    fn answer(&self, field: Field, cx: &mut AsyncApp) -> Check<String> {
        let view = self.feedback_form(cx)?;
        self.update(cx, |_, _, cx| view.read(cx).form.text(field).to_owned())
    }

    pub(super) async fn next(&self, cx: &mut AsyncApp) -> Check {
        let view = self.feedback_form(cx)?;
        self.update(cx, |_, window, cx| {
            view.update(cx, |view, cx| view.go_on(window, cx));
        })?;
        self.still(cx).await
    }

    /// Ctrl+U underlines in this form only. In a résumé it does nothing and
    /// types no letter.
    async fn no_underline_in_a_resume(&self, cx: &mut AsyncApp) -> Check {
        self.open_sample(cx).await?;
        let field = self.summary_field(cx).await?;
        self.update(cx, |_, window, cx| {
            field.read(cx).focus().clone().focus(window, cx);
        })?;
        self.type_fast("Some words", cx)?;
        self.still(cx).await?;
        let before = self.now(cx)?;
        for key in ["ctrl-a", "ctrl-u"] {
            self.key(key, cx).await?;
        }
        let on = self.update(cx, |_, _, cx| field.read(cx).is_on(Mark::Underline))?;
        ensure(
            !on && self.now(cx)? == before,
            "Ctrl+U changed the text of a résumé",
        )
    }

    pub(super) async fn formatted_answers(&self, cx: &mut AsyncApp) -> Check {
        self.no_underline_in_a_resume(cx).await?;
        self.update(cx, |workspace, window, cx| {
            workspace.update(cx, |workspace, cx| workspace.show_feedback(window, cx));
        })?;
        self.settled(cx).await?;
        self.next(cx).await?;
        self.next(cx).await?;
        self.type_fast("The PDF misses my photo", cx)?;
        self.next(cx).await?;
        self.draw_both("answers-empty", cx).await?;

        // A list by its sign, bold and underline by their keys.
        self.type_fast("1. Added a ", cx)?;
        self.key("ctrl-b", cx).await?;
        self.type_fast("photo", cx)?;
        self.key("ctrl-b", cx).await?;
        self.key("enter", cx).await?;
        self.type_fast("Pressed ", cx)?;
        self.key("ctrl-u", cx).await?;
        self.type_fast("Download", cx)?;
        self.key("ctrl-u", cx).await?;
        self.still(cx).await?;
        let steps = self.answer(Field::Steps, cx)?;
        ensure(
            steps == STEPS,
            &format!("the marks were not written: {steps}"),
        )?;
        self.key("ctrl-a", cx).await?;
        self.draw_both("answers-bubble", cx).await?;
        // The marks go off and on again as one step each.
        self.key("ctrl-u", cx).await?;
        ensure(
            self.answer(Field::Steps, cx)?
                .contains("<ins>Added a </ins>"),
            "Ctrl+U did not underline the selection",
        )?;
        self.key("ctrl-z", cx).await?;
        ensure(
            self.answer(Field::Steps, cx)? == STEPS,
            "Ctrl+Z did not take the underline away",
        )?;
        self.key("ctrl-shift-z", cx).await?;
        ensure(
            self.answer(Field::Steps, cx)?
                .contains("<ins>Added a </ins>"),
            "Ctrl+Shift+Z did not underline again",
        )?;
        self.key("ctrl-z", cx).await?;

        self.next(cx).await?;
        self.type_fast("It shows in _the file_ ", cx)?;
        self.next(cx).await?;
        self.type_fast("It is gone @someone", cx)?;
        self.key("shift-home", cx).await?;
        self.key("ctrl-i", cx).await?;
        self.draw_both("answers-full", cx).await?;
        self.next(cx).await?;
        self.draw_both("answers-review", cx).await?;
        let view = self.feedback_form(cx)?;
        let (step, body) = self.update(cx, |_, _, cx| {
            let view = view.read(cx);
            let report = view.form.report().ok();
            let body =
                report.map(|report| issue(&report, None, Delivery::Relay, Answers::Marked).body);
            (view.step, body.unwrap_or_default())
        })?;
        ensure(step == Step::Review, "the full form did not go on")?;
        for part in [
            "1. Added a <strong>photo</strong>\n2. Pressed <ins>Download</ins>",
            "It shows in <em>the file</em>",
            "<em>It is gone `@someone`</em>",
        ] {
            ensure(body.contains(part), &format!("{part} is not in {body}"))?;
        }
        self.resize(900, cx).await?;
        self.draw_both("answers-review-narrow", cx).await?;
        self.update(cx, |_, window, cx| {
            view.update(cx, |view, cx| view.start_again(window, cx));
        })?;
        self.next(cx).await?;
        self.next(cx).await?;
        self.next(cx).await?;
        self.draw_both("answers-wrong-narrow", cx).await?;
        ensure(
            self.answer(Field::Steps, cx)?.is_empty(),
            "another report starts with the last answer",
        )?;
        self.resize(WIDTH, cx).await
    }
}
