//! The last step: what becomes public, who sent it, and what the app sends.
//! And the page after it.

use gpui::{
    AnyElement, Context, FontWeight, IntoElement, ParentElement as _, Styled as _, div,
    prelude::FluentBuilder as _, px,
};
use gpui_component::{ActiveTheme as _, Disableable as _, h_flex, switch::Switch, v_flex};
use lanjut_core::feedback::{Account, Answers, Field, ISSUES_URL, answers, title};

use super::words::{self as own, Trouble, Way};
use super::{Closing, FeedbackView, Sent, column, outside, preview, words};
use crate::notice::Notice;
use crate::ui::{self, Look};
use crate::{icons, theme};

impl FeedbackView {
    /// A box with a title, for a part of the last step.
    fn panel(name: &'static str, cx: &Context<Self>) -> gpui::Div {
        v_flex()
            .w_full()
            .p(px(16.0))
            .gap(px(14.0))
            .rounded(px(ui::RADIUS_XL))
            .border_1()
            .border_color(cx.theme().border)
            .bg(theme::card(cx))
            .child(ui::label(name))
    }

    /// The issue as it will read, each answer under its question.
    fn preview(&self, cx: &Context<Self>) -> AnyElement {
        let panel = Self::panel(words().text("previewTitle"), cx);
        let Ok(report) = self.form.report() else {
            return panel.into_any_element();
        };
        let parts = answers(&report, Answers::Marked).into_iter().map(|answer| {
            let label = words().label(self.form.kind, answer.field);
            v_flex()
                .w_full()
                .gap(px(2.0))
                .child(ui::muted(label, 12.0, cx))
                .child(
                    div()
                        .w_full()
                        .text_size(px(14.0))
                        .line_height(px(21.0))
                        .when(answer.is_quoted, |this| {
                            this.pl(px(10.0))
                                .border_l_2()
                                .border_color(cx.theme().border)
                        })
                        .children(answer.lines.iter().map(|line| preview::line(line, cx))),
                )
        });
        panel
            .child(
                div()
                    .text_size(px(16.0))
                    .line_height(px(24.0))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(title(&report)),
            )
            .children(parts.collect::<Vec<_>>())
            .into_any_element()
    }

    fn technical(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let (words, on) = (words(), self.includes_details);
        let rows = self.details.rows().into_iter().map(|(detail, value)| {
            h_flex()
                .w_full()
                .gap(px(12.0))
                .child(
                    ui::muted(words.detail(detail), 14.0, cx)
                        .w(px(140.0))
                        .flex_none(),
                )
                .child(div().min_w_0().text_size(px(14.0)).child(value))
        });
        let rows: Vec<_> = rows.collect();
        v_flex()
            .w_full()
            .p(px(16.0))
            .gap(px(12.0))
            .rounded(px(ui::RADIUS_XL))
            .border_1()
            .border_color(cx.theme().border)
            .bg(theme::card(cx))
            .child(
                h_flex()
                    .w_full()
                    .justify_between()
                    .gap(px(12.0))
                    .child(ui::label(words.text("includeDetails")))
                    .child(
                        Switch::new("include-details")
                            .accessibility_label(words.text("includeDetails"))
                            .checked(on)
                            .disabled(self.is_sending())
                            .on_click(cx.listener(|this, on: &bool, _, cx| {
                                this.include_details(*on, cx);
                            })),
                    ),
            )
            .child(ui::hint(words.text("detailsHint"), cx))
            .when(on, |this| {
                this.child(ui::separator(cx))
                    .child(v_flex().w_full().gap(px(6.0)).children(rows))
            })
    }

    fn what_goes(&self, cx: &Context<Self>) -> impl IntoElement + use<> {
        let relayed = self.account == Account::None;
        let rest = match (self.similar.has_asked, relayed) {
            (true, _) => own::ASKED,
            (false, true) => own::RELAY_ONLY,
            (false, false) => own::GITHUB_ONLY,
        };
        Self::panel(own::SENT_HERE.text(), cx)
            .gap(px(8.0))
            .child(ui::hint(if relayed { own::RELAY } else { own::GITHUB }, cx))
            .child(ui::hint(rest, cx))
            .when(relayed && !self.includes_details, |this| {
                this.child(ui::hint(own::RELAY_NO_DETAILS, cx))
            })
    }

    /// The ways to go on without Send: GitHub in the browser, and the text.
    fn ways(&self, way: Way, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let cut = self.prefilled().is_some_and(|prefilled| prefilled.is_cut);
        let open = match way {
            Way::Post => ui::labeled(
                "post-yourself",
                Look::Outline,
                "github-mark",
                words().text("openGitHub"),
                cx,
            )
            .on_click(cx.listener(|this, _, _, cx| this.open_prefilled(cx))),
            Way::Look => ui::labeled("issues", Look::Outline, "github-mark", own::ISSUES, cx)
                .on_click(|_, _, cx| outside::open(ISSUES_URL, cx)),
        };
        v_flex()
            .w_full()
            .gap(px(10.0))
            .child(
                h_flex().flex_wrap().gap(px(8.0)).child(open).child(
                    ui::labeled("copy-report", Look::Outline, "copy", own::COPY, cx)
                        .on_click(cx.listener(|this, _, window, cx| this.copy_report(window, cx))),
                ),
            )
            .when(cut && way == Way::Post, |this| {
                this.child(ui::hint(own::CUT, cx))
            })
    }

    fn trouble_note(&self, trouble: &Trouble, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        v_flex()
            .w_full()
            .gap(px(12.0))
            .child(Notice::error("trouble", trouble.body()).title(trouble.title()))
            .child(self.ways(trouble.way(), cx))
    }

    pub(super) fn review_step(&self, cx: &mut Context<Self>) -> AnyElement {
        let trouble = self.trouble.clone();
        let trouble = trouble.map(|trouble| self.trouble_note(&trouble, cx));
        // An issue that the person posts has their GitHub name already.
        let name = (self.account == Account::None).then(|| self.question(Field::Name, cx));
        v_flex()
            .w_full()
            .gap(px(24.0))
            .children(trouble)
            .child(self.preview(cx))
            .children(name)
            .child(self.technical(cx))
            .child(self.what_goes(cx))
            .into_any_element()
    }

    /// After the report left: where it is, and the way to another one.
    pub(super) fn sent_page(&self, sent: &Sent, cx: &mut Context<Self>) -> AnyElement {
        let words = words();
        let (title, body) = match sent {
            Sent::Filed(_) => ("sentTitle", "sentBody"),
            Sent::Browser => ("githubTitle", "githubBody"),
        };
        let mut buttons = Vec::new();
        if let Sent::Filed(url) = sent {
            let url = url.clone();
            buttons.push(
                ui::button("view-issue", Look::Primary, cx)
                    .accessibility_label(words.text("viewIssue"))
                    .child(
                        ui::content()
                            .child(words.text("viewIssue"))
                            .child(icons::icon("arrow-up-right").text_color(gpui::white())),
                    )
                    .on_click(move |_, _, cx| outside::open(&url, cx)),
            );
        } else {
            // The browser can have failed, so the report stays at hand.
            buttons.push(
                ui::labeled(
                    "sent-back",
                    Look::Outline,
                    "caret-left",
                    words.text("back"),
                    cx,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.sent = None;
                    cx.notify();
                })),
            );
            buttons.push(
                ui::labeled("copy-report", Look::Outline, "copy", own::COPY, cx)
                    .on_click(cx.listener(|this, _, window, cx| this.copy_report(window, cx))),
            );
        }
        buttons.push(
            ui::plain("send-another", Look::Outline, words.text("sendAnother"), cx)
                .on_click(cx.listener(|this, _, window, cx| this.start_again(window, cx))),
        );
        buttons.push(
            ui::plain("close-feedback", Look::Ghost, words.text("close"), cx)
                .on_click(cx.listener(|_, _, _, cx| cx.emit(Closing))),
        );
        let cut = *sent == Sent::Browser && self.prefilled().is_some_and(|url| url.is_cut);
        let icon = h_flex()
            .size(px(40.0))
            .justify_center()
            .rounded(px(ui::RADIUS_MD))
            .bg(cx.theme().muted)
            .child(ui::plain_icon("check-circle", cx).size(px(24.0)));
        v_flex()
            .size_full()
            .justify_center()
            .child(
                column().child(
                    v_flex()
                        .w_full()
                        .items_center()
                        .text_center()
                        .gap(px(8.0))
                        .child(icon.mb(px(8.0)))
                        .child(
                            div()
                                .text_size(px(18.0))
                                .line_height(px(28.0))
                                .font_weight(gpui::FontWeight::MEDIUM)
                                .child(words.text(title)),
                        )
                        .child(ui::hint(words.text(body), cx).max_w(px(440.0)))
                        .when(cut, |this| {
                            this.child(ui::hint(own::CUT, cx).max_w(px(440.0)))
                        })
                        .child(
                            h_flex()
                                .mt(px(16.0))
                                .flex_wrap()
                                .justify_center()
                                .gap(px(8.0))
                                .children(buttons),
                        ),
                ),
            )
            .into_any_element()
    }
}
