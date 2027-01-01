//! The paper on its desk, under the floating bar: the readiness, the undo and
//! redo, and the order of the sections.

use gpui::{
    Anchor, Context, InteractiveElement as _, IntoElement, ParentElement as _, Styled as _, Window,
    div, px, relative,
};
use gpui_component::{ActiveTheme as _, h_flex, v_flex};
use lanjut_core::sections::Order;
use lanjut_core::session::StepKind;

use super::Editor;
use crate::copy::{self, editor as text};
use crate::menu::{self, Menu, Row};
use crate::passage::opacity_of;
use crate::popup::Popup;
use crate::toast;
use crate::tours::{self, steps::Spot};
use crate::ui::{self, Look};
use crate::{icons, theme};

/// While a page flies to the desk, it is over all of the editor but this bar.
/// What is drawn that late does not fade with the page around it.
fn over_the_page(bar: gpui::Div, flying: Option<f32>) -> gpui::AnyElement {
    match flying {
        Some(opacity) => div()
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .child(gpui::deferred(
                div().relative().size_full().opacity(opacity).child(bar),
            ))
            .into_any_element(),
        None => bar.into_any_element(),
    }
}

impl Editor {
    pub fn show_readiness(&mut self, open: bool, cx: &mut Context<Self>) {
        self.readiness_open = open;
        cx.notify();
    }

    fn checklist(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let ready = self.readiness.percent == 100;
        let (title, hint) = if ready {
            (text::readiness::READY, text::readiness::READY_HINT)
        } else {
            (text::readiness::TITLE, text::readiness::HINT)
        };
        let theme = cx.theme();
        let (blue, quiet, ink) = (theme.link, theme.muted_foreground, theme.foreground);
        let rows = self.readiness.checks.iter().map(|(check, done)| {
            let (check, done) = (*check, *done);
            let label = text::readiness::check(check);
            let state = if done {
                text::readiness::COMPLETE
            } else {
                text::readiness::NEEDS_WORK
            };
            let icon = if done {
                icons::icon("check-circle-fill").text_color(blue)
            } else {
                icons::icon("circle-dashed").text_color(quiet)
            };
            ui::button(check.id(), Look::Ghost, cx)
                .w_full()
                .h_auto()
                .px(px(8.0))
                .py(px(7.0))
                .accessibility_label(format!("{label}. {state}"))
                .child(
                    ui::content()
                        .w_full()
                        .gap(px(10.0))
                        .font_weight(gpui::FontWeight::NORMAL)
                        .child(icon)
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .whitespace_normal()
                                .text_color(if done { quiet } else { ink })
                                .child(ui::email::whole(label)),
                        ),
                )
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.jump_to_form(check.target(), window, cx);
                }))
        });
        ui::popover(cx)
            .w(px(320.0))
            .p(px(16.0))
            .gap(px(16.0))
            .child(
                v_flex()
                    .gap(px(4.0))
                    .child(ui::label(title))
                    .child(ui::muted(hint, 14.0, cx)),
            )
            .child(v_flex().mx(px(-8.0)).children(rows))
    }

    fn readiness_button(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let percent = self.readiness.percent;
        let label = if percent == 100 {
            h_flex()
                .gap(px(6.0))
                .child(icons::icon("seal-check-fill").text_color(cx.theme().link))
                .child(text::readiness::READY)
        } else {
            div().child(copy::library::ready(percent))
        };
        let (editor, content) = (cx.entity(), cx.entity());
        Popup::new("readiness")
            .anchor(Anchor::BottomLeft)
            .gap(10.0)
            .open(self.readiness_open && !self.shows_letter())
            .on_open_change(move |open, _, cx| {
                editor.update(cx, |this, cx| this.show_readiness(open, cx));
            })
            .trigger(
                ui::button("readiness-button", Look::Ghost, cx)
                    .h(px(32.0))
                    .rounded_full()
                    .accessibility_label(copy::library::ready(percent))
                    .child(
                        ui::content()
                            .child(label)
                            .child(ui::quiet_icon("caret-up", cx)),
                    ),
            )
            .content(move |_, cx| content.update(cx, |this, cx| this.checklist(cx)))
    }

    fn order_menu(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let editor = cx.entity();
        let button = ui::icon_button("order", "list-numbers", text::ORDER, 32.0, cx).rounded_full();
        let button = ui::enabled(button, !self.shows_letter());
        Menu::new("order-menu", button, move |cx| {
            let current = Order::of(editor.read(cx).resume());
            let choices = Order::ALL.into_iter().map(|order| {
                let editor = editor.clone();
                let label = match order {
                    Order::ExperienceFirst => text::EXPERIENCE_FIRST,
                    Order::SkillsFirst => text::SKILLS_FIRST,
                };
                menu::item(label, move |window, cx| {
                    editor.update(cx, |this, cx| {
                        this.change(window, cx, |resume| order.apply(resume));
                    });
                })
                .checked(current == Some(order))
                .stays()
                .into()
            });
            std::iter::once(Row::Label(text::ORDER.into()))
                .chain(choices)
                .collect()
        })
        .anchor(Anchor::BottomRight, 10.0)
        .least(176.0)
    }

    /// The readiness of the résumé. Over a letter it keeps its room, out of
    /// sight, and the length of the letter stands there.
    fn bar_status(&self, share: f32, cx: &mut Context<Self>) -> gpui::Div {
        let of_letter = self.shows_letter();
        let readiness = h_flex().child(self.readiness_button(cx)).child(
            div()
                .w(px(80.0))
                .h(px(6.0))
                .mr(px(8.0))
                .rounded_full()
                .bg(cx.theme().muted)
                .child(
                    div()
                        .h_full()
                        .w(relative(share))
                        .rounded_full()
                        .bg(cx.theme().primary),
                ),
        );
        if !of_letter {
            return readiness;
        }
        let over = h_flex().absolute().inset_0().occlude();
        let over = over.child(self.letter_length(cx));
        let readiness = readiness.invisible();
        div().relative().child(readiness).child(over)
    }

    fn bar(&self, cx: &mut Context<Self>) -> gpui::Div {
        let share = self.readiness.percent as f32 / 100.0;
        h_flex()
            .h(px(40.0))
            .p(px(4.0))
            .rounded_full()
            .bg(theme::card(cx))
            .shadow(vec![
                ui::ring(cx.theme().foreground.opacity(0.1)),
                ui::shadow(10.0, 15.0, -3.0, 0.1),
                ui::shadow(4.0, 6.0, -4.0, 0.1),
            ])
            .occlude()
            .child(self.bar_status(share, cx))
            .child(
                h_flex()
                    .gap(px(4.0))
                    .child(
                        ui::enabled(
                            ui::icon_button("undo", "arrow-u-up-left", text::UNDO, 32.0, cx),
                            self.can_step(StepKind::Undo),
                        )
                        .rounded_full()
                        .on_click(cx.listener(|this, _, window, cx| this.undo(window, cx))),
                    )
                    .child(
                        ui::enabled(
                            ui::icon_button("redo", "arrow-u-up-right", text::REDO, 32.0, cx),
                            self.can_step(StepKind::Redo),
                        )
                        .rounded_full()
                        .on_click(cx.listener(|this, _, window, cx| this.redo(window, cx))),
                    )
                    .child(
                        div()
                            .w(px(1.0))
                            .h(px(16.0))
                            .mx(px(4.0))
                            .bg(cx.theme().border),
                    )
                    .child(self.order_menu(cx)),
            )
    }

    pub(super) fn desk(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let edit = self.edit_button(window, cx);
        let busy = crate::flight::is_busy(cx);
        let redraws = busy || crate::theme::is_turning(cx);
        div()
            .relative()
            .flex_1()
            .min_h_0()
            .w_full()
            .pt(px(8.0))
            .bg(cx.theme().muted)
            .child(tours::mark(Spot::Preview))
            .child(if redraws {
                self.preview.clone().into_any_element()
            } else {
                self.preview
                    .clone()
                    .cached(gpui::StyleRefinement::default().size_full())
                    .into_any_element()
            })
            .child(over_the_page(
                h_flex()
                    .absolute()
                    .bottom(px(16.0) - self.off(24.0, cx))
                    .left(px(16.0))
                    .right(px(16.0))
                    .gap(px(8.0))
                    .child(div().flex_1())
                    .child(
                        tours::marked(Spot::Readiness, self.bar(cx))
                            .flex_none()
                            .child(toast::keep_clear()),
                    )
                    .child(h_flex().flex_1().justify_end().children(edit.map(|button| {
                        tours::marked(Spot::Edit, button).child(toast::keep_clear())
                    }))),
                busy.then(|| opacity_of(self.arrival)),
            ))
    }
}
