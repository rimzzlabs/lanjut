//! What happens on Send. A report leaves the app only here, and only when the
//! person presses the button.

use gpui::{ClipboardItem, Context, Window};
use lanjut_core::feedback::{
    Account, Answers, Client, Delivery, Details, Field, Issue, Outcome, Outgoing, Prefilled,
    WINDOWS_URL_LIMIT, issue,
};

use super::words::Trouble;
use super::{FeedbackView, Sent, Step, outside, words};
use crate::toast;

impl FeedbackView {
    pub(super) fn sent_details(&self) -> Option<&Details> {
        self.includes_details.then_some(&self.details)
    }

    /// The issue as the person would post it, or nothing while a field is
    /// wrong.
    pub(super) fn own_issue(&self) -> Option<Issue> {
        let report = self.form.report().ok()?;
        let details = self.sent_details();
        Some(issue(&report, details, Delivery::Github, Answers::Marked))
    }

    pub(super) fn prefilled(&self) -> Option<Prefilled> {
        Some(self.own_issue()?.url_up_to(WINDOWS_URL_LIMIT))
    }

    pub(super) fn copy_report(&self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(issue) = self.own_issue() {
            cx.write_to_clipboard(ClipboardItem::new_string(issue.to_text()));
            toast::show(toast::success(words::COPIED), window, cx);
        }
    }

    pub(super) fn open_prefilled(&mut self, cx: &mut Context<Self>) {
        if let Some(prefilled) = self.prefilled() {
            outside::open(&prefilled.url, cx);
        }
    }

    fn fail(&mut self, trouble: Trouble, cx: &mut Context<Self>) {
        self.trouble = Some(trouble);
        // What went wrong stands at the top of the step.
        self.scroll.set_offset(gpui::Point::default());
        cx.notify();
    }

    pub(super) fn send(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.is_sending() {
            return;
        }
        let report = match self.form.report() {
            Ok(report) => report,
            Err(problems) => {
                self.checked
                    .extend(problems.iter().map(|(field, _)| *field));
                self.mark_wrong(cx);
                if let Some((field, _)) = problems.first() {
                    if *field != Field::Name {
                        self.go_to(Step::Details, window, cx);
                    }
                    self.focus_field(*field, window, cx);
                }
                return cx.notify();
            }
        };
        if self.account == Account::Github {
            self.open_prefilled(cx);
            self.sent = Some(Sent::Browser);
            return cx.notify();
        }
        let client = outside::reports(cx).and_then(|address| Client::new(address).ok());
        let Some(client) = client else {
            return self.fail(Trouble::NoAddress, cx);
        };
        let prepared = Outgoing::prepare(self.last.take(), &report, self.sent_details());
        let Ok(outgoing) = prepared else {
            return self.fail(Trouble::TooLarge, cx);
        };
        self.last = Some(outgoing.clone());
        if self.stopped.as_ref() == Some(&outgoing) {
            return self.fail(Trouble::Answer(Outcome::Unconfirmed), cx);
        }
        self.trouble = None;
        self.sending = Some(cx.spawn_in(window, async move |this, cx| {
            let outcome = cx
                .background_executor()
                .spawn(async move { client.send(&outgoing) })
                .await;
            this.update_in(cx, |this, window, cx| this.answered(outcome, window, cx))
                .ok();
        }));
        cx.notify();
    }

    fn answered(&mut self, outcome: Outcome, window: &mut Window, cx: &mut Context<Self>) {
        self.sending = None;
        match outcome {
            Outcome::Filed { url } => {
                self.sent = Some(Sent::Filed(url));
                cx.notify();
            }
            outcome => {
                match outcome {
                    Outcome::IdReused => self.last = self.last.take().map(Outgoing::with_new_id),
                    Outcome::Unconfirmed => self.stopped = self.last.clone(),
                    _ => {}
                }
                let trouble = Trouble::Answer(outcome);
                if self.left {
                    // Nobody sees the form. It says more when it opens again.
                    toast::show(toast::error(trouble.title()), window, cx);
                }
                self.fail(trouble, cx);
            }
        }
    }
}
