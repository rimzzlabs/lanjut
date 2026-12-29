//! Picks the profiles that go into one backup file.

use gpui::{
    App, AppContext as _, Context, Entity, IntoElement, ParentElement as _, Render, Styled as _,
    Window, prelude::FluentBuilder as _, px,
};
use gpui_component::{WindowExt as _, h_flex, v_flex};

use super::pick::{self, Pick};
use crate::copy::{self, profiles as text};
use crate::library::LibraryView;
use crate::theme;
use crate::ui::{self, Look};

struct ExportForm {
    library: Entity<LibraryView>,
    picked: Vec<String>,
}

/// Lists every profile, with those in `picked` on.
pub fn ask_export(
    library: &Entity<LibraryView>,
    picked: Vec<String>,
    window: &mut Window,
    cx: &mut App,
) {
    let library = library.clone();
    let form = cx.new(|_| ExportForm { library, picked });
    window.open_dialog(cx, move |dialog, _, cx| {
        dialog
            .w(px(512.0))
            .bg(theme::card(cx))
            .title(text::EXPORT_TITLE)
            .child(form.clone())
    });
}

impl Render for ExportForm {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let library = self.library.read(cx);
        let picks: Vec<_> = library
            .library()
            .profiles
            .iter()
            .map(|profile| Pick {
                profile: profile.clone(),
                detail: copy::shell::resumes(library.count_of(profile)),
                on: self.picked.contains(&profile.id),
                fixed: false,
            })
            .collect();
        let all: Vec<_> = picks.iter().map(|pick| pick.profile.id.clone()).collect();
        let several = all.len() > 1;
        let count = picks.iter().filter(|pick| pick.on).count();
        let every = count == all.len();
        let view = cx.entity();
        let mut rows = Vec::new();
        for item in &picks {
            let view = view.clone();
            rows.push(pick::row(
                item,
                move |id, on, _, cx| {
                    view.update(cx, |this, cx| {
                        this.picked.retain(|picked| picked != id);
                        if on {
                            this.picked.push(id.to_owned());
                        }
                        cx.notify();
                    });
                },
                cx,
            ));
        }
        v_flex()
            .gap(px(16.0))
            .child(ui::muted(text::EXPORT_HINT, 14.0, cx))
            .child(
                v_flex()
                    .gap(px(8.0))
                    .when(several, |this| {
                        this.child(
                            h_flex()
                                .justify_between()
                                .child(ui::muted(text::selected(count), 12.0, cx))
                                .child(
                                    ui::small(ui::plain(
                                        "pick-all",
                                        Look::Ghost,
                                        if every { text::NONE } else { text::ALL },
                                        cx,
                                    ))
                                    .on_click(cx.listener(
                                        move |this, _, _, cx| {
                                            this.picked =
                                                if every { Vec::new() } else { all.clone() };
                                            cx.notify();
                                        },
                                    )),
                                ),
                        )
                    })
                    .child(pick::boxed("export-list", rows, cx)),
            )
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
                            ui::labeled(
                                "export",
                                Look::Primary,
                                "download-simple",
                                text::download(count),
                                cx,
                            ),
                            count > 0,
                        )
                        .on_click(cx.listener(|this, _, window, cx| {
                            let picked = this.picked.clone();
                            this.library
                                .update(cx, |library, cx| library.back_up(&picked, window, cx));
                        })),
                    ),
            )
    }
}
