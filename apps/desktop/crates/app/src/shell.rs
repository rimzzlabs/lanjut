//! The frame around every page, as in the web app: the sidebar that folds to
//! icons, the bar at the top, and the two menus in them.

use gpui::{
    Anchor, App, ClickEvent, Context, CursorStyle, FontWeight, InteractiveElement as _,
    IntoElement, MouseButton, ParentElement as _, SharedString, StatefulInteractiveElement as _,
    Styled as _, Window, div, img, prelude::FluentBuilder as _, px,
};
use gpui_component::{
    ActiveTheme as _, Disableable as _, FocusTrapElement as _,
    button::{Button, ButtonVariants as _},
    h_flex,
    popover::Popover,
    switch::Switch,
    v_flex,
};
use lanjut_core::backup::Profile;

use crate::copy::{self, shell as text};
use crate::theme::{self, Choice};
use crate::ui::{self, Look};
use crate::workspace::{Page, Sheet, Workspace};
use crate::{icons, links};

const RAIL: f32 = 48.0;
pub const BAR: f32 = 52.0;

/// The narrowest sidebar in a window of this width.
fn narrowest(window: f32) -> f32 {
    window.mul_add(0.0575, 142.0).clamp(208.0, 288.0)
}

/// The width that a person picked, kept inside what the window has room for.
/// Below the narrowest width the sidebar folds.
pub fn sidebar_width(picked: Option<f32>, window: f32) -> f32 {
    let least = narrowest(window);
    let most = (window * 0.25).clamp(least, 480.0_f32.max(least));
    picked.unwrap_or(least).clamp(least, most)
}

impl Workspace {
    /// The width that the sidebar takes now.
    pub fn sidebar_space(&self, window: &Window) -> f32 {
        if self.folded {
            RAIL
        } else {
            sidebar_width(self.sidebar, window.viewport_size().width.into())
        }
    }

    pub fn drag_sidebar(&mut self, x: f32, window: &Window, cx: &mut Context<Self>) {
        let least = narrowest(window.viewport_size().width.into());
        self.folded = x < least * 0.75;
        if !self.folded {
            self.sidebar = Some(x.max(least));
        }
        cx.notify();
    }

    fn nav_item(
        &self,
        id: &'static str,
        icon: &str,
        label: &'static str,
        active: bool,
        act: impl Fn(&mut Self, &ClickEvent, &mut Window, &mut Context<Self>) + 'static,
        cx: &mut Context<Self>,
    ) -> Button {
        let colors = theme::extra(cx);
        let ink = if active {
            cx.theme().link
        } else {
            cx.theme().foreground
        };
        ui::button(id, Look::Ghost, cx)
            .h(px(32.0))
            .w_full()
            .px(px(8.0))
            .gap(px(8.0))
            .justify_start()
            .font_weight(if active {
                FontWeight::MEDIUM
            } else {
                FontWeight::NORMAL
            })
            .accessibility_label(label)
            .toggled(active)
            .when(self.folded, |this| this.tooltip(label))
            .bg(if active {
                colors.sidebar_mark
            } else {
                gpui::transparent_black()
            })
            .when(active, |this| this.shadow(ui::shadow_xs()))
            .child(
                ui::content()
                    .w_full()
                    .gap(px(8.0))
                    .child(icons::icon(icon).text_color(ink))
                    .when(!self.folded, |this| this.child(label)),
            )
            .on_click(cx.listener(act))
    }

    fn nav_group(&self, label: &'static str, cx: &App) -> gpui::Div {
        v_flex().p(px(8.0)).gap(px(4.0)).when(!self.folded, |this| {
            this.child(
                ui::muted(label, 12.0, cx)
                    .h(px(32.0))
                    .px(px(8.0))
                    .py(px(8.0))
                    .mb(px(-4.0))
                    .font_weight(FontWeight::MEDIUM),
            )
        })
    }

    pub fn sidebar(&self, window: &Window, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let colors = theme::extra(cx);
        let library = matches!(self.page, Page::Library | Page::Editor);
        let brand = h_flex()
            .h(px(BAR))
            .flex_none()
            .px(px(if self.folded { 10.0 } else { 8.0 }))
            .gap(px(8.0))
            .child(img(self.logo.clone()).size(px(28.0)).flex_none())
            .when(!self.folded, |this| {
                this.child(
                    v_flex()
                        .min_w_0()
                        .child(ui::brand(copy::APP, 14.0).line_height(px(17.5)))
                        .child(
                            ui::muted(text::TAGLINE, 12.0, cx)
                                .line_height(px(15.0))
                                .truncate(),
                        ),
                )
            });
        let pages = self.nav_group(text::PAGES, cx).child(self.nav_item(
            "nav-workspace",
            "layout",
            text::WORKSPACE,
            library,
            |this, _, window, cx| this.close(window, cx),
            cx,
        ));
        let other = self
            .nav_group(text::OTHER, cx)
            .child(self.nav_item(
                "nav-guide",
                "question",
                text::GUIDE,
                false,
                |_, _, _, cx| cx.open_url(links::GUIDE),
                cx,
            ))
            .child(self.nav_item(
                "nav-feedback",
                "chat-circle-text",
                text::FEEDBACK,
                false,
                |_, _, _, cx| cx.open_url(links::FEEDBACK),
                cx,
            ));
        v_flex()
            .h_full()
            .w(px(self.sidebar_space(window)))
            .flex_none()
            .bg(colors.sidebar)
            .child(brand)
            .child(
                v_flex()
                    .flex_1()
                    .min_h_0()
                    .pt(px(8.0))
                    .gap(px(8.0))
                    .child(pages)
                    .child(other),
            )
            .child(div().p(px(8.0)).child(self.settings(cx)))
    }

    /// The line between the sidebar and the page. A drag changes the width.
    pub fn sidebar_edge(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        div()
            .id("sidebar-edge")
            .relative()
            .h_full()
            .w(px(1.0))
            .flex_none()
            .bg(cx.theme().border)
            .child(
                div()
                    .id("sidebar-handle")
                    .absolute()
                    .top_0()
                    .bottom_0()
                    .left(px(-3.0))
                    .w(px(7.0))
                    .cursor(CursorStyle::ResizeLeftRight)
                    .occlude()
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, _, _, cx| {
                            this.dragging = true;
                            cx.notify();
                        }),
                    ),
            )
    }

    fn settings_tile(&self, named: bool, cx: &App) -> gpui::Div {
        h_flex()
            .flex_1()
            .min_w_0()
            .gap(px(8.0))
            .child(
                h_flex()
                    .size(px(32.0))
                    .flex_none()
                    .justify_center()
                    .rounded(px(ui::RADIUS_MD))
                    .bg(cx.theme().primary)
                    .child(icons::icon("gear-six-bold").text_color(gpui::white())),
            )
            .when(named, |this| {
                this.child(
                    v_flex()
                        .min_w_0()
                        .items_start()
                        .child(
                            div()
                                .text_size(px(14.0))
                                .line_height(px(17.5))
                                .font_weight(FontWeight::MEDIUM)
                                .child(text::SETTINGS),
                        )
                        .child(
                            ui::muted(text::version(), 12.0, cx)
                                .line_height(px(15.0))
                                .font_weight(FontWeight::NORMAL),
                        ),
                )
            })
    }

    fn settings(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let folded = self.folded;
        ui::button("settings", Look::Ghost, cx)
            .h(px(48.0))
            .w_full()
            .px(px(if folded { 0.0 } else { 8.0 }))
            .accessibility_label(text::SETTINGS)
            .aria_expanded(self.settings_open)
            .when(folded, |this| this.tooltip(text::SETTINGS))
            .when(self.settings_open, |this| {
                this.bg(theme::extra(cx).sidebar_hover)
            })
            .child(self.settings_tile(!folded, cx))
            .when(!folded, |this| {
                this.child(ui::plain_icon("dots-three-vertical-bold", cx))
            })
            .on_click(cx.listener(|this, _, window, cx| this.show_settings(window, cx)))
    }

    /// The settings menu, beside its button at the foot of the window.
    pub fn settings_layer(
        &self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<impl IntoElement + use<>> {
        if !self.settings_open {
            return None;
        }
        let close = cx.listener(|this, _: &ClickEvent, window, cx| this.close_settings(window, cx));
        let menu = self
            .settings_menu(cx)
            .on_key_down(cx.listener(|this, event: &gpui::KeyDownEvent, window, cx| {
                if event.keystroke.key == "escape" {
                    this.close_settings(window, cx);
                }
            }))
            .focus_trap("settings-menu", &self.layer_focus);
        Some(
            div()
                .absolute()
                .inset_0()
                .occlude()
                .child(
                    div()
                        .id("settings-backdrop")
                        .absolute()
                        .inset_0()
                        .on_click(close),
                )
                .child(
                    div()
                        .absolute()
                        .left(px(self.sidebar_space(window)))
                        .bottom(px(8.0))
                        .child(menu),
                ),
        )
    }

    fn settings_menu(&self, cx: &mut Context<Self>) -> gpui::Div {
        let dark = theme::extra(cx).dark;
        let row = |icon: &str, label: &'static str| {
            h_flex()
                .h(px(36.0))
                .px(px(10.0))
                .gap(px(8.0))
                .text_size(px(14.0))
                .child(icons::icon(icon).text_color(cx.theme().muted_foreground))
                .child(div().flex_1().child(label))
        };
        let support = [
            ("Saweria", links::SAWERIA, "lanjut/saweria.png"),
            ("SociaBuzz", links::SOCIABUZZ, "lanjut/sociabuzz.png"),
        ];
        ui::popover(cx)
            .w(px(320.0))
            .child(div().p(px(12.0)).child(self.settings_tile(true, cx)))
            .child(ui::separator(cx))
            .child(
                v_flex()
                    .p(px(6.0))
                    .child(
                        row("moon", text::DARK).child(
                            Switch::new("dark-theme")
                                .accessibility_label(text::DARK)
                                .checked(dark)
                                .on_click(cx.listener(|this, dark: &bool, window, cx| {
                                    let choice = if *dark { Choice::Dark } else { Choice::Light };
                                    this.pick_theme(choice, window, cx);
                                })),
                        ),
                    )
                    .child(
                        ui::menu_row(
                            "more-settings",
                            ui::plain_icon("sliders-horizontal", cx),
                            text::MORE,
                            cx,
                        )
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.close_settings(window, cx);
                            this.show_sheet(Sheet::Preferences, window, cx);
                        })),
                    )
                    .child(
                        ui::button("changelog", Look::Ghost, cx)
                            .w_full()
                            .accessibility_label(text::CHANGELOG)
                            .child(
                                ui::content()
                                    .w_full()
                                    .child(ui::plain_icon("newspaper", cx))
                                    .child(div().flex_1().child(text::CHANGELOG))
                                    .child(ui::quiet_icon("arrow-up-right", cx)),
                            )
                            .on_click(|_, _, cx| cx.open_url(links::CHANGELOG)),
                    ),
            )
            .child(ui::separator(cx))
            .child(
                v_flex()
                    .p(px(6.0))
                    .child(
                        ui::muted(text::SUPPORT, 12.0, cx)
                            .px(px(10.0))
                            .py(px(6.0))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .children(support.into_iter().map(|(name, address, logo)| {
                        ui::menu_row(name, img(logo).size(px(16.0)), name, cx)
                            .on_click(move |_, _, cx| cx.open_url(address))
                    })),
            )
    }

    pub fn navbar(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let editing = self.page == Page::Editor;
        let crumb = |label: SharedString| div().text_size(px(14.0)).child(label);
        let trail = h_flex()
            .gap(px(10.0))
            .when(editing, |this| {
                this.child(
                    ui::plain("crumb-workspace", Look::Ghost, text::WORKSPACE, cx)
                        .h(px(28.0))
                        .px(px(0.0))
                        .font_weight(FontWeight::NORMAL)
                        .text_color(cx.theme().muted_foreground)
                        .on_click(cx.listener(|this, _, window, cx| this.close(window, cx))),
                )
                .child(
                    icons::icon("caret-right")
                        .size(px(14.0))
                        .text_color(cx.theme().muted_foreground),
                )
            })
            .child(crumb(self.page.name().into()));
        h_flex()
            .h(px(BAR + 1.0))
            .flex_none()
            .pl(px(20.0))
            .pr(px(18.0))
            .gap(px(10.0))
            .border_b_1()
            .border_color(cx.theme().border)
            .child(
                ui::icon_button("fold", "sidebar-simple", text::FOLD, 28.0, cx).on_click(
                    cx.listener(|this, _, window, cx| {
                        this.folded = !this.folded;
                        this.remember_sidebar(window, cx);
                        cx.notify();
                    }),
                ),
            )
            .child(trail)
            .child(div().flex_1())
            .child(
                ui::button("star", Look::Ghost, cx)
                    .text_color(cx.theme().muted_foreground)
                    .accessibility_label(text::STAR)
                    .child(
                        ui::content()
                            .child(ui::quiet_icon("github-mark", cx))
                            .child(text::STAR),
                    )
                    .on_click(|_, _, cx| cx.open_url(links::REPOSITORY)),
            )
            .child(self.profile(cx))
    }

    fn profile(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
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

    fn profile_menu(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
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

    fn switch_row(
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sidebar_has_the_width_that_the_web_app_gives_it() {
        assert_eq!(sidebar_width(None, 1440.0).round(), 225.0);
        assert_eq!(sidebar_width(None, 900.0), 208.0);
        assert_eq!(sidebar_width(Some(900.0), 1440.0), 360.0);
        assert_eq!(sidebar_width(Some(100.0), 1440.0).round(), 225.0);
    }
}
