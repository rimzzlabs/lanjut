//! The avatar in the bar and the menu that it opens: the active profile in
//! full, the other profiles, a new one, and the backups.

use gpui::StatefulInteractiveElement as _;

use super::*;
use crate::avatar;
use crate::copy::profiles as words;
use crate::library::LibraryView;
use crate::profiles::{ask_delete, ask_export};
use crate::word::Word;

/// Rows that show before the list of profiles scrolls.
const SHOWN: usize = 5;
const ROW: f32 = 48.0;

impl Workspace {
    pub(super) fn profile(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let active = self.library.read(cx).active().cloned();
        let name = self.library.read(cx).profile_name();
        let (view, toggled) = (cx.entity(), cx.entity());
        let picture = active.map(|profile| avatar::avatar(&profile, 36.0, cx));
        let trigger = ui::button("profile", ui::Look::Ghost, cx)
            .size(px(36.0))
            .p_0()
            .rounded(px(18.0))
            .accessibility_label(text::profile_menu(&name))
            .children(picture);
        let menu = Popup::new("profile-menu")
            .anchor(Anchor::TopRight)
            .gap(8.0)
            .open(self.profile_open)
            .on_open_change(move |open, _, cx| {
                toggled.update(cx, |this, cx| {
                    this.profile_open = open;
                    this.picked.clear();
                    cx.notify();
                });
            })
            .trigger(trigger)
            .content(move |_, cx| view.update(cx, |this, cx| this.profile_menu(cx)));
        // Beside the button, because the button cuts off what leaves its edge.
        div().relative().child(menu).child(
            h_flex()
                .absolute()
                .right(px(-2.0))
                .bottom(px(-2.0))
                .size(px(16.0))
                .justify_center()
                .rounded_full()
                .border_1()
                .border_color(cx.theme().border)
                .bg(cx.theme().background)
                .child(
                    icons::icon("arrows-left-right-bold")
                        .size(px(10.0))
                        .text_color(cx.theme().foreground),
                ),
        )
    }

    /// Closes the menu and then runs `act`, after the menu gave the focus back.
    /// The edits of the open résumé are on disk by then.
    fn after_menu(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
        act: impl FnOnce(&mut Self, &mut Window, &mut Context<Self>) + 'static,
    ) {
        self.profile_open = false;
        self.picked.clear();
        if let Some(editor) = self.editor.clone() {
            editor.update(cx, |editor, cx| editor.save(cx));
        }
        self.library.update(cx, LibraryView::reload);
        cx.notify();
        let this = cx.entity();
        crate::after::draw(window, cx, move |window, cx| {
            this.update(cx, |this, cx| act(this, window, cx));
        });
    }

    fn ask_profile_delete(
        &mut self,
        ids: Vec<String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.after_menu(window, cx, move |this, window, cx| {
            ask_delete(&this.library, &ids, window, cx);
        });
    }

    fn ask_profile_export(
        &mut self,
        ids: Vec<String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.after_menu(window, cx, move |this, window, cx| {
            ask_export(&this.library, ids, window, cx);
        });
    }

    fn details(&self, active: &Profile, cx: &Context<Self>) -> gpui::Div {
        let field = |key: &str| active.header.fields.plain(key).trim().to_owned();
        let place = [field("city"), field("province"), field("country")];
        let place = lanjut_core::text::join_present(&place.each_ref().map(String::as_str), ", ");
        let count = text::resumes(self.library.read(cx).resumes().len());
        let detail = |icon: &str, value: String, missing: Word| {
            h_flex()
                .gap(px(8.0))
                .min_w_0()
                .child(icons::icon(icon).text_color(cx.theme().muted_foreground))
                .child(quiet(value, missing, cx))
        };
        v_flex()
            .gap(px(6.0))
            .child(detail("envelope-simple", field("email"), text::NO_EMAIL))
            .child(detail("map-pin", place, text::NO_PLACE))
            .child(detail("file-text", count, Word::Own("")))
    }

    /// The active profile: its picture edits it, and its buttons delete it and
    /// write a backup.
    fn current(&self, active: &Profile, several: bool, cx: &mut Context<Self>) -> gpui::Div {
        let id = active.id.clone();
        let picture = avatar::avatar(active, 40.0, cx);
        let pen = h_flex()
            .absolute()
            .right(px(-2.0))
            .bottom(px(-2.0))
            .size(px(20.0))
            .justify_center()
            .rounded_full()
            .border_1()
            .border_color(cx.theme().border)
            .bg(cx.theme().background)
            .child(
                icons::icon("pencil-simple-bold")
                    .size(px(12.0))
                    .text_color(cx.theme().foreground),
            );
        let edit = div().relative().flex_none().child(
            ui::button("edit-profile", ui::Look::Ghost, cx)
                .size(px(40.0))
                .p_0()
                .rounded(px(20.0))
                .accessibility_label(words::EDIT)
                .tooltip(words::EDIT)
                .child(picture)
                .on_click(cx.listener(|this, _, window, cx| {
                    this.after_menu(window, cx, |this, window, cx| {
                        this.show_profile(Mode::Active, window, cx);
                    });
                })),
        );
        let export = {
            let id = id.clone();
            ui::labeled(
                "export-profile",
                Look::Outline,
                "download-simple",
                words::EXPORT,
                cx,
            )
            .w_full()
            .on_click(cx.listener(move |this, _, window, cx| {
                this.ask_profile_export(vec![id.clone()], window, cx);
            }))
        };
        v_flex()
            .p(px(16.0))
            .gap(px(16.0))
            .child(
                h_flex()
                    .gap(px(12.0))
                    .child(edit.child(pen))
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w_0()
                            .child(
                                ui::label(avatar::label(active))
                                    .truncate()
                                    .line_height(px(20.0)),
                            )
                            .child(quiet(
                                active.header.fields.plain("jobTitle").trim().into(),
                                text::NO_JOB,
                                cx,
                            )),
                    )
                    .when(several, |this| {
                        this.child(
                            ui::icon_button("delete-profile", "trash", words::DELETE, 36.0, cx)
                                .quiet()
                                .inked(cx.theme().danger)
                                .over(cx.theme().danger.opacity(0.1))
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    this.ask_profile_delete(vec![id.clone()], window, cx);
                                })),
                        )
                    }),
            )
            .child(self.details(active, cx))
            .child(export)
    }

    fn selection_bar(&self, cx: &mut Context<Self>) -> gpui::Div {
        h_flex()
            .h(px(32.0))
            .gap(px(4.0))
            .pl(px(4.0))
            .child(
                ui::icon_button("clear-selection", "x", words::CLEAR, 32.0, cx).on_click(
                    cx.listener(|this, _, _, cx| {
                        this.picked.clear();
                        cx.notify();
                    }),
                ),
            )
            .child(
                ui::label(words::selected(self.picked.len()))
                    .flex_1()
                    .text_size(px(12.0)),
            )
            .child(
                ui::small(ui::labeled(
                    "export-selected",
                    Look::Ghost,
                    "download-simple",
                    words::SELECT_EXPORT,
                    cx,
                ))
                .on_click(cx.listener(|this, _, window, cx| {
                    this.ask_profile_export(this.picked.clone(), window, cx);
                })),
            )
            .child(
                ui::small(
                    ui::button("delete-selected", Look::Ghost, cx)
                        .accessibility_label(words::SELECT_DELETE)
                        .over(cx.theme().danger.opacity(0.1))
                        .child(
                            ui::content()
                                .text_color(cx.theme().danger)
                                .child(icons::icon("trash").text_color(cx.theme().danger))
                                .child(words::SELECT_DELETE),
                        ),
                )
                .on_click(cx.listener(|this, _, window, cx| {
                    this.ask_profile_delete(this.picked.clone(), window, cx);
                })),
            )
    }

    pub(super) fn profile_menu(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let library = self.library.read(cx);
        let busy = library.busy();
        let all: Vec<String> = library
            .library()
            .profiles
            .iter()
            .map(|profile| profile.id.clone())
            .collect();
        let active = library.active().cloned();
        let others: Vec<(Profile, String)> = library
            .library()
            .profiles
            .iter()
            .filter(|profile| Some(&profile.id) != active.as_ref().map(|active| &active.id))
            .map(|profile| (profile.clone(), text::resumes(library.count_of(profile))))
            .collect();
        let several = all.len() > 1;
        let scrolls = others.len() > SHOWN;
        let mut rows = Vec::new();
        for (profile, count) in &others {
            rows.push(
                self.switch_row(profile, count.clone(), cx)
                    .into_any_element(),
            );
        }
        let head = if self.picked.is_empty() {
            ui::muted(text::SWITCH, 12.0, cx)
                .h(px(32.0))
                .px(px(10.0))
                .py(px(6.0))
                .font_weight(FontWeight::MEDIUM)
        } else {
            self.selection_bar(cx)
        };
        let row = |id: &'static str, icon: &str, label: Word, cx: &App| {
            ui::menu_row(id, ui::plain_icon(icon, cx), label, cx)
        };
        ui::popover(cx)
            .w(px(320.0))
            .children(active.map(|active| self.current(&active, several, cx)))
            .when(!rows.is_empty(), |this| {
                this.child(ui::separator(cx)).child(
                    v_flex().p(px(6.0)).gap(px(4.0)).child(head).child(
                        div()
                            .id("switch-list")
                            .when(scrolls, |this| {
                                this.h(px(ROW * SHOWN as f32)).overflow_y_scroll()
                            })
                            .children(rows),
                    ),
                )
            })
            .child(ui::separator(cx))
            .child(
                v_flex()
                    .p(px(6.0))
                    .child(
                        row("add", "user-plus", words::ADD, cx).on_click(cx.listener(
                            |this, _, window, cx| {
                                this.after_menu(window, cx, |this, window, cx| {
                                    this.show_profile(Mode::New, window, cx);
                                });
                            },
                        )),
                    )
                    .when(several, |this| {
                        this.child(
                            row("backup-all", "tray-arrow-down", words::BACKUP_ALL, cx).on_click(
                                cx.listener(move |this, _, window, cx| {
                                    this.ask_profile_export(all.clone(), window, cx);
                                }),
                            ),
                        )
                    })
                    .child(
                        row("restore", "tray-arrow-up", text::RESTORE, cx)
                            .disabled(busy)
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.after_menu(window, cx, |this, window, cx| {
                                    this.library.update(cx, |library, cx| {
                                        library.ask_import(window, cx);
                                    });
                                });
                            })),
                    ),
            )
    }

    fn pick_profile(&mut self, id: &str, cx: &mut Context<Self>) {
        if self.picked.iter().any(|picked| picked == id) {
            self.picked.retain(|picked| picked != id);
        } else {
            self.picked.push(id.to_owned());
        }
        cx.notify();
    }

    /// One profile to switch to. Its picture selects it instead, and while any
    /// is selected, so does the row.
    fn switch_row(
        &self,
        profile: &Profile,
        count: String,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let name = avatar::label(profile);
        let picked = self.picked.contains(&profile.id);
        let (id, box_id) = (profile.id.clone(), profile.id.clone());
        let mark = if picked {
            h_flex()
                .size(px(32.0))
                .justify_center()
                .rounded_full()
                .bg(cx.theme().primary)
                .child(icons::icon("check-bold").text_color(gpui::white()))
                .into_any_element()
        } else {
            avatar::avatar(profile, 32.0, cx)
        };
        h_flex()
            .h(px(ROW))
            .w_full()
            .pl(px(10.0))
            .rounded(px(ui::RADIUS_MD))
            .relative()
            .when(picked, |this| this.bg(cx.theme().primary.opacity(0.08)))
            .child(
                crate::glow::glow(
                    SharedString::from(format!("over-{}", profile.id)),
                    if picked {
                        cx.theme().primary.opacity(0.04)
                    } else {
                        cx.theme().muted
                    },
                )
                .radius(ui::RADIUS_MD),
            )
            .child(
                ui::button(
                    SharedString::from(format!("select-{}", profile.id)),
                    ui::Look::Bare,
                    cx,
                )
                .size(px(32.0))
                .p_0()
                .flex_none()
                .rounded(px(16.0))
                .accessibility_label(words::select(&name))
                .toggled(picked)
                .steady()
                .child(mark)
                .on_click(cx.listener(move |this, _, _, cx| this.pick_profile(&box_id, cx))),
            )
            .child(
                ui::button(
                    SharedString::from(format!("switch-{}", profile.id)),
                    Look::Bare,
                    cx,
                )
                .h_full()
                .flex_1()
                .min_w_0()
                .px(px(12.0))
                .accessibility_label(name.clone())
                .child(
                    ui::content().w_full().child(
                        v_flex()
                            .w_full()
                            .min_w_0()
                            .items_start()
                            .font_weight(FontWeight::NORMAL)
                            .child(div().max_w_full().truncate().child(name))
                            .child(ui::muted(count, 12.0, cx)),
                    ),
                )
                .on_click(cx.listener(move |this, _, window, cx| {
                    if !this.picked.is_empty() {
                        return this.pick_profile(&id, cx);
                    }
                    this.profile_open = false;
                    this.library
                        .update(cx, |library, cx| library.switch_to(&id, window, cx));
                    cx.notify();
                })),
            )
    }
}

/// A fact, or a faint line where the profile does not hold it.
fn quiet(value: String, missing: Word, cx: &App) -> gpui::Div {
    let empty = value.is_empty();
    let muted = cx.theme().muted_foreground;
    div()
        .truncate()
        .text_size(px(14.0))
        .line_height(px(20.0))
        .text_color(if empty { muted.opacity(0.6) } else { muted })
        .child(if empty { missing.into() } else { value })
}
