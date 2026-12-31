//! Asks before profiles go away, and where their résumés go.

use gpui::{
    App, AppContext as _, Context, Entity, IntoElement, ParentElement as _, Render, Styled as _,
    Window, px,
};
use gpui_component::{WindowExt as _, h_flex, v_flex};
use lanjut_core::backup::Profile;
use lanjut_core::profiles::next_active;

use super::pick;
use crate::asks;
use crate::avatar;
use crate::bar::{self, Says};
use crate::copy::{self, profiles as text};
use crate::library::LibraryView;
use crate::menu::{self, Menu};
use crate::ui::{self, Look};

pub struct DeleteForm {
    library: Entity<LibraryView>,
    gone: Vec<Profile>,
    kept: Vec<Profile>,
    counts: Vec<usize>,
    pub target: String,
}

pub fn ask_delete(
    library: &Entity<LibraryView>,
    ids: &[String],
    window: &mut Window,
    cx: &mut App,
) -> Option<Entity<DeleteForm>> {
    let view = library.read(cx);
    let all = view.library().profiles.clone();
    let active = view.active().map(|profile| profile.id.clone())?;
    let target = next_active(&all, ids, &active)?.to_owned();
    let (gone, kept): (Vec<_>, Vec<_>) = all
        .into_iter()
        .partition(|profile| ids.contains(&profile.id));
    if gone.is_empty() {
        return None;
    }
    let counts = gone.iter().map(|profile| view.count_of(profile)).collect();
    let names: Vec<_> = gone.iter().map(avatar::label).collect();
    let title = text::delete_title(&names);
    let library = library.clone();
    let form = cx.new(|_| DeleteForm {
        library,
        gone,
        kept,
        counts,
        target,
    });
    let shown = form.clone();
    let count = form.read(cx).gone.len();
    window.open_dialog(cx, move |dialog, window, cx| {
        asks::question(dialog, title.clone())
            .hint(text::delete_lost(count))
            .whole(shown.clone())
            .show(window, cx)
    });
    Some(form)
}

impl DeleteForm {
    pub fn submit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let ids: Vec<_> = self.gone.iter().map(|item| item.id.clone()).collect();
        let target = self.target.clone();
        window.close_dialog(cx);
        self.library.update(cx, |library, cx| {
            library.remove_profiles(&ids, &target, window, cx);
        });
    }

    fn target_field(&self, resumes: usize, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let options: Vec<_> = self
            .kept
            .iter()
            .map(|profile| (profile.id.clone(), avatar::label(profile)))
            .collect();
        let shown = options
            .iter()
            .find(|(id, _)| *id == self.target)
            .map(|(_, name)| name.clone())
            .unwrap_or_default();
        let (view, target) = (cx.entity(), self.target.clone());
        let button = ui::select("move-to", text::MOVE_TO, shown, cx).w_full();
        ui::form_field(
            text::MOVE_TO,
            v_flex()
                .gap(px(12.0))
                .child(
                    Menu::new("move-to-menu", button, move |_| {
                        options
                            .iter()
                            .map(|(id, name)| {
                                let (view, id) = (view.clone(), id.clone());
                                menu::item(name.clone(), {
                                    let id = id.clone();
                                    move |_, cx| {
                                        view.update(cx, |this, cx| {
                                            this.target.clone_from(&id);
                                            cx.notify();
                                        });
                                    }
                                })
                                .checked(id == target)
                                .into()
                            })
                            .collect()
                    })
                    .wide()
                    .least(462.0),
                )
                .child(ui::muted(text::delete_move(resumes), 14.0, cx)),
        )
    }
}

impl Render for DeleteForm {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let count = self.gone.len();
        let resumes: usize = self.counts.iter().sum();
        let mut rows = Vec::new();
        for (profile, held) in self.gone.iter().zip(&self.counts) {
            rows.push(
                h_flex()
                    .px(px(12.0))
                    .py(px(8.0))
                    .gap(px(12.0))
                    .child(avatar::avatar(profile, 24.0, cx))
                    .child(pick::named(profile, copy::shell::resumes(*held), cx)),
            );
        }
        let target = (resumes > 0).then(|| self.target_field(resumes, cx));
        let body = v_flex()
            .gap(px(24.0))
            .child(pick::boxed("delete-list", rows, cx))
            .children(target);
        let cancel = bar::plain(
            "cancel",
            Look::Outline,
            Says::from(text::CANCEL).whole(),
            cx,
        )
        .on_click(|_, window, cx| window.close_dialog(cx));
        let go = bar::plain("delete", Look::Danger, text::delete_action(count), cx)
            .on_click(cx.listener(|this, _, window, cx| this.submit(window, cx)));
        v_flex()
            .size_full()
            .min_h_0()
            .child(asks::panel(0.0, [body.into_any_element()]))
            .child(asks::foot(
                [cancel.into_any_element(), go.into_any_element()],
                cx,
            ))
    }
}
