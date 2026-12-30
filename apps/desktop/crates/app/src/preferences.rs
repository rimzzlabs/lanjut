//! The Preferences sheet: how the window looks and moves.

use gpui::{
    Context, Div, FontWeight, Hsla, InteractiveElement as _, IntoElement, ParentElement as _,
    StatefulInteractiveElement as _, Styled as _, div, prelude::FluentBuilder as _, px, relative,
};
use gpui_component::{ActiveTheme as _, h_flex, switch::Switch, v_flex};

use crate::copy::{language, preferences as text, size};
use crate::editor::code::{Developer, words};
use crate::motion;
use crate::theme::{self, Choice};
use crate::ui::{self, Look};
use crate::workspace::Workspace;

/// A small picture of the window in one theme.
fn picture(dark: bool) -> Div {
    let gray = |light: f32, deep: f32| -> Hsla {
        gpui::hsla(0.0, 0.0, if dark { deep } else { light }, 1.0)
    };
    let line = |width: f32, color: Hsla| div().h(px(3.0)).w(px(width)).rounded_full().bg(color);
    let sheet = || {
        v_flex()
            .flex_1()
            .h_full()
            .p(px(4.0))
            .gap(px(3.0))
            .bg(gpui::white())
            .border_1()
            .border_color(gray(0.88, 0.2))
            .child(line(24.0, gpui::hsla(0.0, 0.0, 0.6, 1.0)))
            .child(line(40.0, gpui::hsla(0.0, 0.0, 0.88, 1.0)))
    };
    h_flex()
        .size_full()
        .items_start()
        .gap(px(8.0))
        .p(px(4.0))
        .bg(gray(0.97, 0.07))
        .child(
            v_flex()
                .w(px(44.0))
                .pt(px(4.0))
                .pl(px(2.0))
                .gap(px(5.0))
                .child(div().size(px(7.0)).rounded_full().bg(theme::accent()))
                .child(line(34.0, gray(0.88, 0.2)))
                .child(line(26.0, gray(0.78, 0.3)))
                .child(line(28.0, gray(0.78, 0.3))),
        )
        .child(
            v_flex()
                .flex_1()
                .h_full()
                .p(px(4.0))
                .gap(px(4.0))
                .border_1()
                .border_color(gray(0.85, 0.22))
                .child(line(38.0, gray(0.72, 0.35)))
                .child(
                    h_flex()
                        .flex_1()
                        .w_full()
                        .gap(px(4.0))
                        .child(sheet())
                        .child(sheet()),
                )
                .child(
                    div()
                        .h(px(5.0))
                        .w(px(28.0))
                        .rounded_full()
                        .bg(theme::accent()),
                ),
        )
}

fn theme_tile(
    choice: Choice,
    active: bool,
    cx: &mut Context<Workspace>,
) -> impl IntoElement + use<> {
    let shown = match choice {
        Choice::Light => picture(false),
        Choice::Dark => picture(true),
        Choice::System => h_flex()
            .size_full()
            .child(
                div()
                    .w(relative(0.5))
                    .h_full()
                    .overflow_hidden()
                    .child(picture(false)),
            )
            .child(
                div()
                    .w(relative(0.5))
                    .h_full()
                    .overflow_hidden()
                    .child(picture(true)),
            ),
    };
    v_flex()
        .flex_1()
        .min_w_0()
        .gap(px(8.0))
        .items_center()
        .child(
            ui::button(choice.id(), Look::Ghost, cx)
                .w_full()
                .h(px(126.0))
                .p(px(5.0))
                .rounded(px(ui::RADIUS_LG))
                .border_1()
                .bg(theme::card(cx))
                .border_color(if active {
                    cx.theme().primary
                } else {
                    cx.theme().border
                })
                .when(active, |this| {
                    this.shadow(vec![ui::ring(cx.theme().primary)])
                })
                .accessibility_label(choice.label())
                .toggled(active)
                .steady()
                .over(theme::card(cx))
                .when(!active, |this| this.edge(cx.theme().ring.opacity(0.5)))
                .child(
                    div()
                        .size_full()
                        .rounded(px(10.0))
                        .overflow_hidden()
                        .child(shown),
                )
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.pick_theme(choice, window, cx);
                })),
        )
        .child(
            div()
                .text_size(px(14.0))
                .text_color(if active {
                    cx.theme().foreground
                } else {
                    cx.theme().muted_foreground
                })
                .when(active, |this| this.font_weight(FontWeight::MEDIUM))
                .child(choice.label()),
        )
}

fn heading(title: impl IntoElement, hint: impl Into<gpui::SharedString>, cx: &gpui::App) -> Div {
    v_flex()
        .gap(px(2.0))
        .child(
            div()
                .text_size(px(14.0))
                .line_height(px(20.0))
                .font_weight(FontWeight::MEDIUM)
                .child(title),
        )
        .child(ui::muted(hint, 14.0, cx))
}

pub fn view(workspace: &Workspace, cx: &mut Context<Workspace>) -> impl IntoElement + use<> {
    let (current, moving) = (workspace.theme, workspace.motion);
    let tiles: Vec<_> = [Choice::Light, Choice::Dark, Choice::System]
        .into_iter()
        .map(|choice| theme_tile(choice, choice == current, cx))
        .collect();
    let picked = motion::Choice::ALL
        .iter()
        .position(|choice| *choice == moving)
        .unwrap_or(0);
    let view = cx.entity();
    v_flex()
        .id("preferences")
        .relative()
        .size_full()
        .overflow_y_scroll()
        .p(px(48.0))
        .gap(px(24.0))
        .child(
            v_flex()
                .gap(px(6.0))
                .mb(px(16.0))
                .child(
                    div()
                        .text_size(px(18.0))
                        .line_height(px(28.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(text::TITLE),
                )
                .child(ui::muted(text::HINT, 14.0, cx)),
        )
        .child(
            v_flex()
                .gap(px(12.0))
                .child(heading(text::THEME, text::THEME_HINT, cx))
                .child(h_flex().items_start().gap(px(12.0)).children(tiles)),
        )
        .child(ui::separator(cx))
        .child(
            h_flex()
                .gap(px(16.0))
                .child(
                    heading(language::LABEL, language::HINT, cx)
                        .flex_1()
                        .min_w_0(),
                )
                .child(workspace.language_select("preferences-language", None, 36.0, cx)),
        )
        .child(ui::separator(cx))
        .child(
            h_flex()
                .gap(px(16.0))
                .child(heading(size::LABEL, size::HINT, cx).flex_1().min_w_0())
                .child(workspace.size_field(cx)),
        )
        .child(ui::separator(cx))
        .child(
            h_flex()
                .gap(px(16.0))
                .child(
                    heading(text::ANIMATION, text::ANIMATION_HINT, cx)
                        .flex_1()
                        .min_w_0(),
                )
                .child(ui::segmented(
                    "animation",
                    &motion::Choice::ALL.map(motion::Choice::label),
                    picked,
                    move |index, window, cx| {
                        view.update(cx, |this, cx| {
                            this.motion = motion::Choice::ALL[index];
                            motion::apply(this.motion, cx);
                            this.remember(motion::SETTING, this.motion.id().into(), window, cx);
                            cx.notify();
                        });
                    },
                    cx,
                )),
        )
        .child(ui::separator(cx))
        .child(
            h_flex()
                .gap(px(16.0))
                .child(
                    heading(words::DEVELOPER, words::DEVELOPER_HINT, cx)
                        .flex_1()
                        .min_w_0(),
                )
                .child(
                    Switch::new("developer-mode")
                        .accessibility_label(words::DEVELOPER)
                        .checked(Developer::of(cx).enabled)
                        .on_click(cx.listener(|this, on: &bool, window, cx| {
                            this.set_developer_mode(*on, window, cx);
                        })),
                ),
        )
        .child(
            div().absolute().top(px(17.0)).right(px(17.0)).child(
                ui::icon_button("close-sheet", "x", text::CLOSE, 30.0, cx)
                    .on_click(cx.listener(|this, _, window, cx| this.close_sheet(window, cx))),
            ),
        )
}
