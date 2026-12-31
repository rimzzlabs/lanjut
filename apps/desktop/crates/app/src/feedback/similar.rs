//! Issues that look like the title that the person writes, under it, so that
//! they can add to one instead of filing it again. The words of the title go
//! out when the typing pauses. A search that fails shows nothing, and the form
//! never waits for one.

use std::time::Duration;

use gpui::{
    AnyElement, Context, FontWeight, InteractiveElement as _, IntoElement, ParentElement as _,
    Styled as _, Task, div, prelude::FluentBuilder as _, px,
};
use gpui_component::{ActiveTheme as _, v_flex};
use lanjut_core::feedback::{
    Client, Field, SIMILAR_MIN, SIMILAR_TIMEOUT, SimilarIssue, similar_query,
};

use super::{FeedbackView, outside, words};
use crate::editor::code::MONO;
use crate::icons;
use crate::ui::{self, Look};

const PAUSE: Duration = Duration::from_millis(500);

#[derive(Default)]
pub struct Similar {
    query: String,
    found: Vec<SimilarIssue>,
    asking: Option<Task<()>>,
    /// Whether words of a title left the app since the form was empty.
    pub(super) has_asked: bool,
}

impl Similar {
    fn is_long_enough(&self) -> bool {
        self.query.encode_utf16().count() >= SIMILAR_MIN
    }
}

impl FeedbackView {
    /// The issues on screen now.
    pub fn similar(&self) -> &[SimilarIssue] {
        if self.similar.is_long_enough() {
            &self.similar.found
        } else {
            &[]
        }
    }

    pub(super) fn look_for_similar(&mut self, cx: &mut Context<Self>) {
        let query = similar_query(self.form.text(Field::Title));
        if query == self.similar.query {
            return;
        }
        self.similar.query.clone_from(&query);
        // A newer title ends the older search.
        self.similar.asking = None;
        let address = outside::similar(cx).map(str::to_owned);
        let Some(address) = address.filter(|_| self.similar.is_long_enough()) else {
            return;
        };
        self.similar.asking = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(PAUSE).await;
            this.update(cx, |this, _| this.similar.has_asked = true)
                .ok();
            let search = cx.background_executor().spawn(async move {
                let client = Client::with_timeout(&address, SIMILAR_TIMEOUT).ok()?;
                client.similar(&query)
            });
            if let Some(found) = search.await {
                this.update(cx, |this, cx| {
                    this.similar.found = found;
                    cx.notify();
                })
                .ok();
            }
        }));
    }

    pub(super) fn similar_issues(&self, cx: &Context<Self>) -> Option<AnyElement> {
        let issues = self.similar();
        if issues.is_empty() {
            return None;
        }
        let words = words();
        let rows = issues.iter().map(|issue| {
            let state = words.text(if issue.is_open {
                "similarOpen"
            } else {
                "similarClosed"
            });
            let badge = div()
                .flex_none()
                .h(px(20.0))
                .px(px(8.0))
                .rounded_full()
                .border_1()
                .text_size(px(12.0))
                .line_height(px(18.0))
                .font_weight(FontWeight::MEDIUM)
                .map(|this| {
                    if issue.is_open {
                        this.bg(cx.theme().secondary)
                            .border_color(gpui::transparent_black())
                    } else {
                        this.border_color(cx.theme().border)
                    }
                })
                .child(state);
            let url = issue.url.clone();
            ui::button(("similar", issue.number), Look::Bare, cx)
                .w_full()
                .h(px(32.0))
                .px(px(0.0))
                .justify_start()
                .rounded(px(ui::RADIUS_SM))
                .steady()
                .font_weight(FontWeight::NORMAL)
                .group("similar")
                .accessibility_label(format!("#{} {}. {state}", issue.number, issue.title))
                .child(
                    ui::content()
                        .w_full()
                        .gap(px(8.0))
                        .child(
                            ui::muted(format!("#{}", issue.number), 12.0, cx)
                                .flex_none()
                                .font_family(MONO),
                        )
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .truncate()
                                .group_hover("similar", |this| this.underline())
                                .child(issue.title.clone()),
                        )
                        .child(badge)
                        .child(
                            icons::icon("arrow-up-right")
                                .size(px(14.0))
                                .flex_none()
                                .text_color(cx.theme().foreground),
                        ),
                )
                .on_click(move |_, _, cx| outside::open(&url, cx))
        });
        let rows: Vec<_> = rows.collect();
        let heading = v_flex()
            .gap(px(2.0))
            .child(ui::label(words.text("similarTitle")))
            .child(ui::muted(words.text("similarHint"), 12.0, cx));
        Some(
            v_flex()
                .w_full()
                .mt(px(8.0))
                .p(px(12.0))
                .gap(px(8.0))
                .rounded(px(ui::RADIUS_LG))
                .border_1()
                .border_color(cx.theme().border)
                .bg(cx.theme().muted.opacity(0.4))
                .child(heading)
                .child(v_flex().w_full().children(rows))
                .into_any_element(),
        )
    }
}
