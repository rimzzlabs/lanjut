//! The avatar in the bar and the menu that it opens.

use super::*;

impl Workspace {
    pub(super) fn profile(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let name = self.library.read(cx).profile_name();
        let (view, toggled) = (cx.entity(), cx.entity());
        let trigger = Button::new("profile")
            .ghost()
            .size(px(36.0))
            .p_0()
            .rounded(px(18.0))
            .accessibility_label(text::profile_menu(&name))
            .child(ui::avatar(&name, 36.0, cx));
        let menu = Popover::new("profile-menu")
            .appearance(false)
            .anchor(Anchor::TopRight)
            .offset(px(8.0))
            .open(self.profile_open)
            .on_open_change(move |open, _, cx| {
                toggled.update(cx, |this, cx| {
                    this.profile_open = *open;
                    cx.notify();
                });
            })
            .trigger(trigger)
            .content(move |_, _, cx| view.update(cx, |this, cx| this.profile_menu(cx)));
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

    pub(super) fn profile_menu(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let library = self.library.read(cx);
        let name = library.profile_name();
        let active = library.active().cloned();
        let others: Vec<Profile> = library
            .library()
            .profiles
            .iter()
            .filter(|profile| Some(&profile.id) != active.as_ref().map(|active| &active.id))
            .cloned()
            .collect();
        let count = copy::shell::resumes(library.resumes().len());
        let counts: Vec<String> = others
            .iter()
            .map(|profile| copy::shell::resumes(library.count_of(profile)))
            .collect();
        let busy = library.busy();
        let field = |key: &str| -> String {
            active.as_ref().map_or_else(String::new, |profile| {
                profile.header.fields.plain(key).trim().to_owned()
            })
        };
        let place = [field("city"), field("province"), field("country")]
            .into_iter()
            .filter(|part| !part.is_empty())
            .collect::<Vec<_>>()
            .join(", ");
        let faint = cx.theme().muted_foreground.opacity(0.6);
        let muted = cx.theme().muted_foreground;
        let shown = |value: String, missing: &'static str| {
            let empty = value.is_empty();
            div()
                .truncate()
                .text_size(px(14.0))
                .line_height(px(20.0))
                .text_color(if empty { faint } else { muted })
                .child(if empty { missing.to_owned() } else { value })
        };
        let detail = |icon: &str, value: String, missing: &'static str| {
            h_flex()
                .gap(px(8.0))
                .min_w_0()
                .child(icons::icon(icon).text_color(muted))
                .child(shown(value, missing))
        };
        ui::popover(cx)
            .w(px(320.0))
            .child(
                v_flex()
                    .p(px(16.0))
                    .gap(px(16.0))
                    .child(
                        h_flex()
                            .gap(px(12.0))
                            .child(ui::avatar(&name, 40.0, cx))
                            .child(
                                v_flex()
                                    .flex_1()
                                    .min_w_0()
                                    .child(
                                        div()
                                            .truncate()
                                            .text_size(px(14.0))
                                            .line_height(px(20.0))
                                            .font_weight(FontWeight::MEDIUM)
                                            .child(name),
                                    )
                                    .child(shown(field("jobTitle"), text::NO_JOB)),
                            ),
                    )
                    .child(
                        v_flex()
                            .gap(px(6.0))
                            .child(detail("envelope-simple", field("email"), text::NO_EMAIL))
                            .child(detail("map-pin", place, text::NO_PLACE))
                            .child(detail("file-text", count, "")),
                    ),
            )
            .when(!others.is_empty(), |this| {
                this.child(ui::separator(cx)).child(
                    v_flex()
                        .p(px(6.0))
                        .child(
                            ui::muted(text::SWITCH, 12.0, cx)
                                .px(px(10.0))
                                .py(px(6.0))
                                .font_weight(FontWeight::MEDIUM),
                        )
                        .children(
                            others
                                .into_iter()
                                .zip(counts)
                                .map(|(profile, count)| self.switch_row(&profile, count, cx)),
                        ),
                )
            })
            .child(ui::separator(cx))
            .child(
                v_flex().p(px(6.0)).child(
                    ui::menu_row(
                        "restore",
                        ui::plain_icon("tray-arrow-up", cx),
                        text::RESTORE,
                        cx,
                    )
                    .disabled(busy)
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.profile_open = false;
                        this.library
                            .update(cx, |library, cx| library.ask_import(window, cx));
                        cx.notify();
                    })),
                ),
            )
    }

    pub(super) fn switch_row(
        &self,
        profile: &Profile,
        count: String,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let name = profile.display_name();
        let id = profile.id.clone();
        ui::button(SharedString::from(format!("switch-{id}")), Look::Ghost, cx)
            .h(px(48.0))
            .w_full()
            .gap(px(12.0))
            .justify_start()
            .accessibility_label(name.clone())
            .child(
                ui::content()
                    .w_full()
                    .gap(px(12.0))
                    .child(ui::avatar(&name, 32.0, cx))
                    .child(
                        v_flex()
                            .min_w_0()
                            .items_start()
                            .font_weight(FontWeight::NORMAL)
                            .child(div().truncate().child(name))
                            .child(ui::muted(count, 12.0, cx)),
                    ),
            )
            .on_click(cx.listener(move |this, _, window, cx| {
                this.profile_open = false;
                this.library
                    .update(cx, |library, cx| library.switch_to(&id, window, cx));
                this.close(window, cx);
            }))
    }
}
