//! What the editor says when a save fails, and the question before unsaved
//! work goes away.

use std::rc::Rc;

use gpui::{Context, IntoElement, ParentElement as _, Styled as _, Window, px};
use gpui_component::{
    ActiveTheme as _, WindowExt as _, alert::Alert, button::ButtonVariant, h_flex, v_flex,
};
use lanjut_core::store::SaveError;

use super::{Editor, SaveState};
use crate::ui::{self, Look};
use crate::{copy, problems};

impl Editor {
    pub(super) fn save_notice(&self, cx: &mut Context<Self>) -> Option<impl IntoElement + use<>> {
        let SaveState::Failed(error) = &self.state else {
            return None;
        };
        let (title, body) = match error {
            SaveError::Conflict => (
                copy::save::CONFLICT_TITLE,
                copy::save::CONFLICT_BODY.to_string(),
            ),
            SaveError::Refused(problem) => (copy::save::REFUSED_TITLE, problems::problem(problem)),
            SaveError::Io(error) => (
                copy::save::IO_TITLE,
                format!("{} ({error})", copy::save::IO_BODY),
            ),
        };
        let mut actions = h_flex().gap(px(8.0));
        if matches!(error, SaveError::Conflict) {
            actions = actions.child(
                ui::small(ui::plain(
                    "open-saved",
                    Look::Outline,
                    copy::save::LOAD_SAVED,
                    cx,
                ))
                .on_click(cx.listener(|this, _, window, cx| {
                    this.open_saved_version(window, cx);
                })),
            );
        }
        actions = if matches!(error, SaveError::Io(_)) {
            actions.child(
                ui::small(ui::plain(
                    "save-again",
                    Look::Outline,
                    copy::save::TRY_AGAIN,
                    cx,
                ))
                .on_click(cx.listener(|this, _, _, cx| {
                    this.save(cx);
                })),
            )
        } else {
            actions.child(
                ui::small(ui::plain(
                    "keep-copy",
                    Look::Outline,
                    copy::save::KEEP_COPY,
                    cx,
                ))
                .on_click(cx.listener(|this, _, window, cx| this.keep_as_copy(window, cx))),
            )
        };
        Some(
            v_flex()
                .p(px(12.0))
                .gap(px(8.0))
                .border_b_1()
                .border_color(cx.theme().border)
                .bg(cx.theme().muted)
                .child(Alert::error("save-failed", body).title(title))
                .child(actions),
        )
    }
}

/// Asks before unsaved work goes away.
pub fn ask_to_leave(
    window: &mut Window,
    cx: &mut gpui::App,
    leave: impl Fn(&mut Window, &mut gpui::App) + 'static,
) {
    let leave = Rc::new(leave);
    window.open_alert_dialog(cx, move |alert, _, _| {
        let leave = leave.clone();
        alert
            .title(copy::save::LEAVE_TITLE)
            .description(copy::save::LEAVE_BODY)
            .show_cancel(true)
            .cancel_text(copy::save::STAY)
            .ok_text(copy::save::LEAVE)
            .ok_variant(ButtonVariant::Danger)
            .on_ok(move |_, window, cx| {
                leave(window, cx);
                true
            })
    });
}
