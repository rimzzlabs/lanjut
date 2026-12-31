//! The frame around every page, as in the web app: the sidebar that folds to
//! icons, the bar at the top, and the two menus in them.

mod edge;
mod profile;

use gpui::{
    Anchor, App, ClickEvent, Context, CursorStyle, FontWeight, InteractiveElement as _,
    IntoElement, MouseButton, MouseDownEvent, ParentElement as _, SharedString, Styled as _,
    Window, WindowControlArea, div, img, point, prelude::FluentBuilder as _, px,
};
use gpui_component::{ActiveTheme as _, Disableable as _, h_flex, switch::Switch, v_flex};
use lanjut_core::backup::Profile;

use crate::bar;
use crate::control::Control;
use crate::copy::{self, shell as text};
use crate::grab::{self, End, Start};
use crate::mark::{At, Mark, Shape};
use crate::motion::Side;
use crate::popup::Popup;
use crate::profiles::Mode;
use crate::splash::{self, Part};
use crate::theme::{self, Choice};
use crate::titlebar;
use crate::tours::{self, steps::Spot};
use crate::ui::{self, Look};
use crate::word::Word;
use crate::workspace::{Page, Sheet, Workspace};
use crate::{icons, links};

/// The sizes of the name and the tagline beside the mark.
pub const NAME: f32 = 14.0;
pub const TAGLINE: f32 = 12.0;

const RAIL: f32 = 48.0;
/// The head of the sidebar, as high as the bar of the web.
const HEAD: f32 = 52.0;
/// The bar of the page. It is lower than on the web, because the strip of the
/// window lies over it on the same ground.
pub const BAR: f32 = 44.0;

/// The narrowest sidebar in a window of this width.
fn narrowest(window: f32) -> f32 {
    window.mul_add(0.0575, 142.0).clamp(208.0, 288.0)
}

/// The narrowest and the widest sidebar in a window of this width.
fn bounds(window: f32) -> (f32, f32) {
    let least = narrowest(window);
    (least, (window * 0.25).clamp(least, 480.0_f32.max(least)))
}

/// The width that a person picked, kept inside what the window has room for.
/// Below the narrowest width the sidebar folds.
pub fn sidebar_width(picked: Option<f32>, window: f32) -> f32 {
    let (least, most) = bounds(window);
    picked.unwrap_or(least).clamp(least, most)
}

/// The room beside the last control of the bar, as the web app gives it.
pub fn bar_padding(window: f32) -> f32 {
    window.mul_add(0.0054, 10.4).clamp(16.0, 24.0)
}

impl Workspace {
    /// The width that the sidebar takes in this frame, also while it folds.
    pub fn sidebar_space(&self, window: &Window) -> f32 {
        let full = sidebar_width(self.sidebar, window.viewport_size().width.into());
        (full - RAIL).mul_add(self.unfolded.value(), RAIL).round()
    }

    /// Call it once in each frame, before anything asks for the space.
    pub(crate) fn step_sidebar(&mut self, window: &Window, cx: &gpui::App) {
        self.unfolded.to(if self.folded { 0.0 } else { 1.0 });
        if cx.reduce_motion() {
            self.unfolded.finish();
        }
        self.unfolded.frame(window, cx);
    }

    /// How visible the names in the sidebar are, or nothing when it is folded.
    fn names(&self) -> Option<f32> {
        let share = self.unfolded.value();
        (share > 0.0).then_some((share * 2.0 - 1.0).clamp(0.0, 1.0))
    }

    /// The edge stays under the pointer where the pointer took it. A double
    /// click brings the default width back.
    fn take_sidebar_edge(
        &mut self,
        event: &MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if event.click_count == 2 {
            self.folded = false;
            self.sidebar = None;
            self.remember_sidebar(window, cx);
            return cx.notify();
        }
        let before = (self.folded, self.sidebar);
        let off = f32::from(event.position.x) - self.sidebar_space(window);
        let (moves, ends) = (cx.entity(), cx.entity());
        grab::start(
            CursorStyle::ResizeLeftRight,
            Start::AtOnce,
            move |at, window, cx| {
                moves.update(cx, |this, cx| {
                    this.drag_sidebar(f32::from(at.x) - off, window, cx);
                });
            },
            move |how, window, cx| {
                ends.update(cx, |this, cx| {
                    if how == End::Cancelled {
                        (this.folded, this.sidebar) = before;
                    }
                    this.remember_sidebar(window, cx);
                    cx.notify();
                });
            },
            window,
            cx,
        );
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
        label: Word,
        active: (&At, bool),
        act: impl Fn(&mut Self, &ClickEvent, &mut Window, &mut Context<Self>) + 'static,
        cx: &mut Context<Self>,
    ) -> gpui::Div {
        let (at, on) = active;
        let row = self.nav_row(id, icon, label, on, act, cx);
        at.around(on.then_some(self.page as usize), row)
    }

    fn nav_row(
        &self,
        id: &'static str,
        icon: &str,
        label: Word,
        active: bool,
        act: impl Fn(&mut Self, &ClickEvent, &mut Window, &mut Context<Self>) + 'static,
        cx: &mut Context<Self>,
    ) -> Control {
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
            .bg(gpui::transparent_black())
            .steady()
            .over(if active {
                theme::extra(cx).sidebar_hover.opacity(0.6)
            } else {
                theme::extra(cx).sidebar_hover
            })
            .child(
                ui::content()
                    .w_full()
                    .gap(px(8.0))
                    .child(icons::icon(icon).text_color(ink))
                    .when_some(self.names(), |this, shown| {
                        this.child(div().opacity(shown).child(label))
                    }),
            )
            .on_click(cx.listener(act))
    }

    /// Starts the tour of the page, as on the web.
    fn guide_item(&self, window: &Window, cx: &mut Context<Self>) -> Control {
        let item = self.nav_row(
            "nav-guide",
            "question",
            text::GUIDE,
            false,
            |this, _, window, cx| this.replay_tour(window, cx),
            cx,
        );
        ui::enabled(item, self.has_tour(window, cx))
    }

    fn nav_group(&self, label: Word, cx: &App) -> gpui::Div {
        let share = self.unfolded.value();
        v_flex()
            .p(px(8.0))
            .gap(px(4.0))
            .when_some(self.names(), |this, shown| {
                this.child(
                    ui::muted(label, 12.0, cx)
                        .text_color(cx.theme().foreground.opacity(0.7))
                        .h(px((32.0 * share).round()))
                        .opacity(shown)
                        .overflow_hidden()
                        .px(px(8.0))
                        .pt(px((8.0 * share).round()))
                        .mb(px(-4.0))
                        .font_weight(FontWeight::MEDIUM),
                )
            })
    }

    pub fn sidebar(&self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let colors = theme::extra(cx);
        let library = matches!(self.page, Page::Library | Page::Editor);
        let at = At::default();
        let on = |is_on: bool| (&at, is_on);
        let mark = Shape {
            color: colors.sidebar_mark,
            radius: ui::RADIUS_MD,
            // Its ring and its shadow never show on the web, where the button
            // cuts them off.
            ..Shape::default()
        };
        let brand = h_flex()
            .id("brand")
            .window_control_area(WindowControlArea::Drag)
            .h(px(HEAD))
            .flex_none()
            .overflow_hidden()
            .px(px(2.0f32.mul_add(-self.unfolded.value(), 10.0)))
            .gap(px(8.0))
            .child(splash::home(Part::Mark, img(self.logo.clone()).size(px(28.0)), cx).flex_none())
            .when_some(self.names(), |this, shown| {
                this.child(
                    v_flex()
                        .min_w_0()
                        .opacity(shown)
                        .child(splash::home(
                            Part::Name,
                            ui::brand(copy::APP, NAME).line_height(px(20.0)),
                            cx,
                        ))
                        .child(splash::home(
                            Part::Tagline,
                            ui::muted(text::TAGLINE, TAGLINE, cx)
                                .line_height(px(16.0))
                                .truncate(),
                            cx,
                        )),
                )
            });
        let pages = self.nav_group(text::PAGES, cx).child(self.nav_item(
            "nav-workspace",
            "layout",
            text::WORKSPACE,
            on(library),
            |this, _, window, cx| this.close(window, cx),
            cx,
        ));
        let pages = pages.child(self.nav_item(
            "nav-templates",
            "squares-four",
            text::BROWSE,
            on(self.page == Page::Templates),
            |this, _, window, cx| this.show_templates(window, cx),
            cx,
        ));
        let pages = pages.child(self.nav_item(
            "nav-tracker",
            "kanban",
            text::TRACKER,
            on(self.page == Page::Tracker),
            |this, _, window, cx| this.show_tracker(window, cx),
            cx,
        ));
        let other = self
            .nav_group(text::OTHER, cx)
            .child(tours::marked(Spot::Replay, self.guide_item(window, cx)))
            .child(
                self.nav_row(
                    "nav-feedback",
                    "chat-circle-text",
                    text::FEEDBACK,
                    false,
                    |this, _, window, cx| this.show_feedback(window, cx),
                    cx,
                )
                .track_focus(&self.feedback_sheet.button),
            );
        v_flex()
            .h_full()
            .w(px(self.sidebar_space(window)))
            .flex_none()
            .bg(colors.sidebar)
            .child(brand)
            .child(
                v_flex()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .pt(px(8.0))
                    .child(
                        splash::rise(div(), 4, cx)
                            .absolute()
                            .top_0()
                            .left_0()
                            .size_full()
                            .child(Mark::new("page-mark", &at, mark)),
                    )
                    .gap(px(8.0))
                    .child(tours::marked(Spot::Nav, splash::rise(pages, 4, cx)))
                    .child(splash::rise(other, 5, cx)),
            )
            .child(splash::rise(div().p(px(8.0)), 6, cx).child(self.settings(cx)))
            .child(self.edge_stop(window, cx))
    }

    /// The line between the sidebar and the page. A drag changes the width.
    pub fn sidebar_edge(cx: &App) -> gpui::Div {
        div().h_full().w(px(1.0)).flex_none().bg(cx.theme().border)
    }

    /// What the pointer takes of the edge. It comes after the page, which would
    /// lie over the half of it.
    pub fn sidebar_handle(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let by_key = edge::focus(window, cx).is_focused(window) && window.last_input_was_keyboard();
        div()
            .id("sidebar-handle")
            .absolute()
            .top_0()
            .bottom_0()
            .left(px(self.sidebar_space(window) - 3.0))
            .w(px(7.0))
            .cursor(CursorStyle::ResizeLeftRight)
            .occlude()
            .when(by_key, |this| {
                let line = div().ml(px(3.0)).w(px(1.0)).h_full();
                this.child(line.bg(cx.theme().foreground.opacity(0.25)))
            })
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, event: &MouseDownEvent, window, cx| {
                    this.take_sidebar_edge(event, window, cx);
                }),
            )
    }

    fn settings_tile(&self, names: Option<f32>, cx: &App) -> gpui::Div {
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
            .when_some(names, |this, shown| {
                this.child(
                    v_flex()
                        .min_w_0()
                        .opacity(shown)
                        .items_start()
                        .child(
                            div()
                                .text_size(px(14.0))
                                .line_height(px(20.0))
                                .font_weight(FontWeight::MEDIUM)
                                .child(text::SETTINGS),
                        )
                        .child(
                            ui::muted(text::version(), 12.0, cx)
                                .line_height(px(16.0))
                                .font_weight(FontWeight::NORMAL),
                        ),
                )
            })
    }

    fn settings(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let (folded, names) = (self.folded, self.names());
        ui::button("settings", Look::Ghost, cx)
            .track_focus(&self.settings_focus)
            .h(px(48.0))
            .w_full()
            .px(px(8.0 * self.unfolded.value()))
            .accessibility_label(text::SETTINGS)
            .opens(self.settings_open)
            .over(theme::extra(cx).sidebar_hover)
            .when(folded, |this| this.tooltip(text::SETTINGS))
            .when(self.settings_open, |this| {
                this.bg(theme::extra(cx).sidebar_hover)
            })
            .child(self.settings_tile(names, cx))
            .when_some(names, |this, shown| {
                this.child(ui::quiet_icon("dots-three-vertical-bold", cx).opacity(shown))
            })
            .on_click(cx.listener(|this, _, window, cx| {
                this.show_settings(!this.settings_open, window, cx);
            }))
    }

    /// The settings menu, beside its button at the foot of the window.
    pub fn settings_layer(
        &self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let (view, content) = (cx.entity(), cx.entity());
        let foot = window.viewport_size().height - px(8.0);
        Popup::new("settings-menu")
            .at(point(px(self.sidebar_space(window)), foot))
            .anchor(Anchor::BottomLeft)
            .button_on(Side::Left)
            .back_to(&self.settings_focus)
            .open(self.settings_open)
            .on_open_change(move |open, window, cx| {
                view.update(cx, |this, cx| {
                    // The lists of the languages and the sizes open over the settings.
                    if open || !(this.language_open.get() || this.size_open.get()) {
                        this.show_settings(open, window, cx);
                    }
                });
            })
            .content(move |_, cx| content.update(cx, |this, cx| this.settings_menu(cx)))
    }

    fn settings_menu(&self, cx: &mut Context<Self>) -> gpui::Div {
        let dark = theme::extra(cx).dark;
        let language = self.language_select(
            "settings-language",
            Some(self.language_open.clone()),
            28.0,
            cx,
        );
        let size = self.size_select("settings-size", Some(self.size_open.clone()), 28.0, cx);
        let row = |icon: &str, label: Word| {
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
            .child(div().p(px(12.0)).child(self.settings_tile(Some(1.0), cx)))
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
                    .child(row("translate", crate::copy::language::LABEL).child(language))
                    .child(row("text-aa", crate::copy::size::LABEL).child(size))
                    .child(
                        ui::menu_row(
                            "more-settings",
                            ui::plain_icon("sliders-horizontal", cx),
                            text::MORE,
                            cx,
                        )
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.show_settings(false, window, cx);
                            // After the menu gave the focus back, which the sheet
                            // then keeps for its own end.
                            let this = cx.entity();
                            crate::after::draw(window, cx, move |window, cx| {
                                this.update(cx, |this, cx| {
                                    this.show_sheet(Sheet::Preferences, window, cx);
                                });
                            });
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

    pub fn navbar(&self, window: &Window, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let inner = self.page != Page::Library;
        let star = bar::Text::new(text::STAR, bar::ICON);
        let home = bar::Text::new(text::WORKSPACE, 0.0);
        let crumb = |label: SharedString| div().text_size(px(14.0)).child(label);
        let trail = h_flex()
            .gap(px(10.0))
            .when(inner, |this| {
                this.child(titlebar::solid(
                    ui::button("crumb-workspace", Look::Bare, cx)
                        .says(home.clone())
                        .child(ui::content().child(home))
                        .quiet()
                        .steady()
                        .h(px(28.0))
                        .px(px(0.0))
                        .font_weight(FontWeight::NORMAL)
                        .on_click(cx.listener(|this, _, window, cx| this.close(window, cx))),
                ))
                .child(
                    icons::icon("caret-right")
                        .size(px(14.0))
                        .text_color(cx.theme().muted_foreground),
                )
            })
            .child(crumb(self.page.name().into()));
        h_flex()
            .id("navbar")
            .window_control_area(WindowControlArea::Drag)
            .h(px(titlebar::STRIP + BAR + 1.0))
            .pt(px(titlebar::STRIP))
            .flex_none()
            .pl(px(20.0))
            .pr(px(bar_padding(window.viewport_size().width.into())))
            .gap(px(10.0))
            .border_b_1()
            .border_color(cx.theme().border)
            .child(titlebar::solid(
                ui::icon_button("fold", "sidebar-simple", text::FOLD, 28.0, cx).on_click(
                    cx.listener(|this, _, window, cx| {
                        this.folded = !this.folded;
                        this.remember_sidebar(window, cx);
                        cx.notify();
                    }),
                ),
            ))
            .child(trail)
            .child(div().flex_1())
            .children(self.unsaved_button(cx).map(titlebar::solid))
            .child(titlebar::solid(
                ui::button("star", Look::Ghost, cx)
                    .quiet()
                    .says(star.clone())
                    .child(ui::content().child(ui::InkIcon("github-mark")).child(star))
                    .on_click(|_, _, cx| cx.open_url(links::REPOSITORY)),
            ))
            .child(titlebar::solid(self.profile(cx)))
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
