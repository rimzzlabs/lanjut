//! Sub-points in the long texts of the forms, by the keys: a level deeper,
//! back, out of the list, and out of the field.

use lanjut_core::feedback::{Answers, Delivery, Field, issue};
use lanjut_core::rich_edit::{Kind, RichText};

use super::*;

const LISTS: &str = "<p>Led the team</p><ol start=\"4\"><li>Four<ul><li>A point<ol><li>Deep\
    </li><li>Deeper</li></ol></li></ul></li><li>Five</li></ol><ul><li>Beside it</li></ul>";

/// The lines of a text with their signs, a sub-point two spaces further in.
pub(super) fn shape(text: &RichText) -> String {
    let lines = text.lines().map(|(range, line)| {
        let sign = match line.kind {
            Kind::Paragraph => "",
            Kind::Bullet => "- ",
            Kind::Number => "1. ",
        };
        let indent = "  ".repeat(line.level.saturating_sub(1));
        format!("{indent}{sign}{}", &text.text()[range])
    });
    lines.collect::<Vec<_>>().join("\n")
}

impl Smoke {
    pub(super) async fn sub_points(&self, cx: &mut AsyncApp) -> Check {
        self.open_sample(cx).await?;
        let field = self.summary_field(cx).await?;
        let printed = |cx: &mut AsyncApp| self.update(cx, |_, _, cx| shape(&field.read(cx).text));
        let is = |want: &str, after: &str, cx: &mut AsyncApp| {
            let now = printed(cx)?;
            ensure(now == want, &format!("{after} gave {now:?}"))
        };

        self.write("- one", cx).await?;
        self.key("enter", cx).await?;
        self.key("tab", cx).await?;
        self.write("two", cx).await?;
        is("- one\n  - two", "Tab", cx)?;
        self.key("enter", cx).await?;
        self.write("three", cx).await?;
        // What comes without a pause is one step.
        cx.background_executor()
            .timer(Duration::from_millis(600))
            .await;
        self.key("shift-tab", cx).await?;
        is("- one\n  - two\n- three", "Shift+Tab", cx)?;
        self.key("ctrl-z", cx).await?;
        is("- one\n  - two\n  - three", "Ctrl+Z", cx)?;

        // Both selected sub-points move, and the words stay selected.
        self.key("shift-up", cx).await?;
        self.key("shift-tab", cx).await?;
        is("- one\n- two\n- three", "Shift+Tab over two", cx)?;
        self.key("tab", cx).await?;
        is("- one\n  - two\n  - three", "Tab over two", cx)?;

        // Enter in an empty sub-point goes a level up, and Backspace takes
        // the sign away.
        self.key("ctrl-end", cx).await?;
        self.key("enter", cx).await?;
        self.key("enter", cx).await?;
        self.write("four", cx).await?;
        is("- one\n  - two\n  - three\n- four", "Enter twice", cx)?;
        self.key("ctrl-a", cx).await?;
        self.key("backspace", cx).await?;
        is("", "Backspace over all", cx)?;

        self.write("- one", cx).await?;
        self.key("enter", cx).await?;
        self.key("tab", cx).await?;
        self.key("escape", cx).await?;
        self.key("tab", cx).await?;
        let inside = self.update(cx, |_, window, cx| field.read(cx).focus.is_focused(window))?;
        ensure(!inside, "Escape and Tab did not leave the field")?;

        let field = self.summary_field(cx).await?;
        self.update(cx, |_, window, cx| {
            field.update(cx, |field, cx| {
                field.paste_text(RichText::from_html(LISTS), "", window, cx);
            });
        })?;
        self.draw_both("points-field", cx).await?;
        self.points_in_an_answer(cx).await
    }

    async fn points_in_an_answer(&self, cx: &mut AsyncApp) -> Check {
        self.update(cx, |workspace, window, cx| {
            workspace.update(cx, |workspace, cx| workspace.show_feedback(window, cx));
        })?;
        self.settled(cx).await?;
        self.next(cx).await?;
        self.next(cx).await?;
        self.type_fast("The list loses a level", cx)?;
        self.next(cx).await?;
        self.type_fast("1. Open", cx)?;
        self.key("enter", cx).await?;
        self.key("tab", cx).await?;
        self.type_fast("With ", cx)?;
        self.key("ctrl-u", cx).await?;
        self.type_fast("care", cx)?;
        self.key("ctrl-u", cx).await?;
        self.still(cx).await?;
        self.draw_both("points-answer", cx).await?;
        let view = self.feedback_form(cx)?;
        let steps = self.update(cx, |_, _, cx| {
            view.read(cx).form.text(Field::Steps).to_owned()
        })?;
        ensure(
            steps == "1. Open\n   1. With <ins>care</ins>",
            &format!("the sub-point of the answer gave {steps:?}"),
        )?;
        for words in ["The levels stay", "They go"] {
            self.next(cx).await?;
            self.type_fast(words, cx)?;
        }
        self.next(cx).await?;
        self.draw_both("points-review", cx).await?;
        let report = self.update(cx, |_, _, cx| view.read(cx).form.report().ok())?;
        let report = report.ok_or("the report is not whole")?;
        let body = issue(&report, None, Delivery::Relay, Answers::Marked).body;
        ensure(
            body.contains("1. Open\n   1. With <ins>care</ins>"),
            &format!("the issue lost the sub-point: {body}"),
        )
    }
}
