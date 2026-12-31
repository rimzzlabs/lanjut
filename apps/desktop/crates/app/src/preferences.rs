//! The Preferences sheet: how the window looks and moves.

use gpui::{
    Context, Div, FontWeight, InteractiveElement as _, IntoElement, ParentElement as _,
    StatefulInteractiveElement as _, Styled as _, div, img, prelude::FluentBuilder as _, px,
};
use gpui_component::{ActiveTheme as _, h_flex, switch::Switch, v_flex};

use crate::chosen::chosen;
use crate::copy::{language, preferences as text, size};
use crate::drawer::aside;
use crate::editor::code::{Developer, words};
use crate::motion;
use crate::scale;
use crate::theme::{self, Choice};
use crate::ui::{self, Look};
use crate::workspace::Workspace;

/// The corners and the space of a picture follow the width of its tile, so
/// the picture always fills it.
fn theme_tile(
    choice: Choice,
    active: bool,
    width: f32,
    cx: &mut Context<Workspace>,
) -> impl IntoElement + use<> {
    let shown = match choice {
        Choice::Light => "lanjut/theme-light.svg",
        Choice::Dark => "lanjut/theme-dark.svg",
        Choice::System => "lanjut/theme-system.svg",
    };
    let (corner, inside) = (width * 0.07, width * 0.026);
    let around = inside.mul_add(2.0, 2.0);
    v_flex()
        .flex_1()
        .min_w_0()
        .gap(px(8.0))
        .items_center()
        .child(chosen(
            ui::button(choice.id(), Look::Ghost, cx)
                .w_full()
                .h(px((width - around).mul_add(0.625, around)))
                .p(px(inside))
                .rounded(px(corner))
                .border_1()
                .bg(theme::card(cx))
                .border_color(if active {
                    cx.theme().primary
                } else {
                    cx.theme().border
                })
                .accessibility_label(choice.label())
                .toggled(active)
                .steady()
                .over(theme::card(cx))
                .when(!active, |this| this.edge(cx.theme().ring.opacity(0.5)))
                .child(img(shown).size_full())
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.pick_theme(choice, window, cx);
                })),
            active,
            corner,
            cx,
        ))
        .child(
            div()
                .text_size(px(14.0))
                .line_height(px(20.0))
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

/// `low` is the width of the drawer that shows it in a narrow window.
pub fn view(
    workspace: &Workspace,
    low: Option<f32>,
    cx: &mut Context<Workspace>,
) -> impl IntoElement + use<> {
    let side = if low.is_some() { 16.0 } else { 48.0 };
    let tile = (low.unwrap_or(704.0) - 2.0 * side - 24.0) / 3.0;
    let (current, moving) = (workspace.theme, workspace.motion);
    let tiles: Vec<_> = [Choice::Light, Choice::Dark, Choice::System]
        .into_iter()
        .map(|choice| theme_tile(choice, choice == current, tile, cx))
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
        .p(px(side))
        .when(low.is_some(), |this| this.pb(px(32.0)))
        .gap(px(20.0))
        .child(
            v_flex()
                .gap(px(4.0))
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
        .when(scale::CAN_RESIZE, |this| {
            this.child(
                h_flex()
                    .debug_selector(|| "preferences-size-row".into())
                    .gap(px(16.0))
                    .child(heading(size::LABEL, size::HINT, cx).flex_1().min_w_0())
                    .child(workspace.size_field(cx)),
            )
            .child(ui::separator(cx))
        })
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
        .children(low.is_none().then(|| {
            div().absolute().top(px(17.0)).right(px(aside(17.0))).child(
                ui::icon_button("close-sheet", "x", text::CLOSE, 30.0, cx)
                    .on_click(cx.listener(|this, _, window, cx| this.close_sheet(window, cx))),
            )
        }))
}
