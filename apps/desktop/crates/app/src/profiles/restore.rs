//! What a backup file holds, profile by profile, before anything changes.

use gpui::{
    App, AppContext as _, Context, Entity, IntoElement, ParentElement as _, Render, Styled as _,
    Window, px,
};
use gpui_component::{WindowExt as _, h_flex, v_flex};
use lanjut_core::backup_plan::{ImportPlan, ProfileAction};

use super::pick::{self, Pick};
use crate::copy::profiles as text;
use crate::library::LibraryView;
use crate::theme;
use crate::ui::{self, Look};

pub struct RestoreForm {
    library: Entity<LibraryView>,
    plans: Vec<ImportPlan>,
    /// Every profile that changes something starts picked.
    left_out: Vec<String>,
}

pub fn ask(
    library: Entity<LibraryView>,
    plans: Vec<ImportPlan>,
    window: &mut Window,
    cx: &mut App,
) -> Entity<RestoreForm> {
    let title = text::restore_title(plans.len());
    let form = cx.new(|_| RestoreForm {
        library,
        plans,
        left_out: Vec::new(),
    });
    let shown = form.clone();
    window.open_dialog(cx, move |dialog, _, cx| {
        dialog
            .w(px(512.0))
            .bg(theme::card(cx))
            .title(title.clone())
            .child(shown.clone())
    });
    form
}

fn detail(plan: &ImportPlan) -> String {
    if !plan.changes_device() {
        return text::UP_TO_DATE.into();
    }
    let status = match plan.action {
        ProfileAction::Add => text::STATUS_ADD,
        ProfileAction::Update => text::STATUS_UPDATE,
        ProfileAction::Keep | ProfileAction::Same => text::STATUS_HERE,
    };
    text::plan(&status, plan)
}

impl RestoreForm {
    fn picked(&self) -> Vec<ImportPlan> {
        let on =
            |plan: &&ImportPlan| plan.changes_device() && !self.left_out.contains(&plan.profile.id);
        self.plans.iter().filter(on).cloned().collect()
    }

    pub fn submit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let picked = self.picked();
        window.close_dialog(cx);
        self.library
            .update(cx, |library, cx| library.restore(&picked, window, cx));
    }
}

impl Render for RestoreForm {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let count = self.picked().len();
        let letters = self.plans.iter().any(|plan| !plan.letters.is_empty());
        let nothing = !self.plans.iter().any(ImportPlan::changes_device);
        let view = cx.entity();
        let mut rows = Vec::new();
        for plan in &self.plans {
            let item = Pick {
                profile: plan.profile.clone(),
                detail: detail(plan),
                on: !self.left_out.contains(&plan.profile.id),
                fixed: !plan.changes_device(),
            };
            let view = view.clone();
            rows.push(pick::row(
                &item,
                move |id, on, _, cx| {
                    view.update(cx, |this, cx| {
                        this.left_out.retain(|out| out != id);
                        if !on {
                            this.left_out.push(id.to_owned());
                        }
                        cx.notify();
                    });
                },
                cx,
            ));
        }
        let hint = if nothing {
            text::NOTHING_NEW
        } else {
            text::RESTORE_HINT
        };
        v_flex()
            .gap(px(16.0))
            .child(ui::muted(hint, 14.0, cx))
            .child(pick::boxed("restore-list", rows, cx))
            .children(letters.then(|| ui::muted(text::LETTERS_KEPT, 14.0, cx)))
            .child(
                h_flex()
                    .justify_end()
                    .gap(px(8.0))
                    .child(
                        ui::plain("cancel", Look::Outline, text::CANCEL, cx)
                            .on_click(|_, window, cx| window.close_dialog(cx)),
                    )
                    .child(
                        ui::enabled(
                            ui::plain("restore", Look::Primary, text::restore_action(count), cx),
                            count > 0,
                        )
                        .on_click(cx.listener(|this, _, window, cx| this.submit(window, cx))),
                    ),
            )
    }
}
