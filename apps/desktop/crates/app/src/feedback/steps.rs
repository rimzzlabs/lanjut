//! The first two steps: the kind of feedback, and its questions.

use gpui::{
    AnyElement, Context, FontWeight, IntoElement, ParentElement as _, SharedString, Styled as _,
    Window, canvas, div, prelude::FluentBuilder as _, px,
};
use gpui_component::{ActiveTheme as _, h_flex, input::Textarea, v_flex};
use lanjut_core::feedback::{Account, Field, Input, Kind};

use super::{FeedbackView, words};
use crate::menu::{self, Menu};
use crate::ui::{self, Look};
use crate::{icons, theme};

/// A choice with an icon and one line about it.
struct Card {
    id: &'static str,
    icon: &'static str,
    title: &'static str,
    hint: &'static str,
    on: bool,
}

impl FeedbackView {
    fn card(
        &self,
        card: &Card,
        pick: impl Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let (theme, on) = (cx.theme(), card.on);
        let (line, fill, ink) = if on {
            (
                theme.primary.opacity(0.3),
                theme.primary.opacity(0.1),
                theme.link,
            )
        } else {
            (
                theme.border,
                theme.muted.opacity(0.6),
                theme.muted_foreground,
            )
        };
        ui::button(card.id, Look::Link, cx)
            .h_auto()
            .w_full()
            .p(px(12.0))
            .justify_start()
            .rounded(px(ui::RADIUS_XL))
            .border_1()
            .border_color(if on { theme.primary } else { theme.border })
            .when(on, |this| this.shadow(vec![ui::ring(cx.theme().primary)]))
            // The ground under it: the ring is a shadow, and would show through.
            .bg(cx.theme().background)
            .over(cx.theme().background)
            .text_color(cx.theme().foreground)
            .accessibility_label(format!("{}. {}", card.title, card.hint))
            .toggled(on)
            .steady()
            .when(!on, |this| this.edge(cx.theme().ring.opacity(0.5)))
            .child(
                ui::content()
                    .w_full()
                    .gap(px(12.0))
                    .child(
                        h_flex()
                            .size(px(40.0))
                            .flex_none()
                            .justify_center()
                            .rounded(px(ui::RADIUS_MD))
                            .border_1()
                            .border_color(line)
                            .bg(fill)
                            .child(icons::icon(card.icon).size(px(20.0)).text_color(ink)),
                    )
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w_0()
                            .items_start()
                            .gap(px(2.0))
                            .child(card.title)
                            .child(
                                ui::muted(card.hint, 12.0, cx)
                                    .font_weight(FontWeight::NORMAL)
                                    .whitespace_normal(),
                            ),
                    )
                    .when(on, |this| {
                        this.child(icons::icon("check-bold").text_color(cx.theme().link))
                    }),
            )
            .on_click(cx.listener(move |this, _, window, cx| pick(this, window, cx)))
            .into_any_element()
    }

    pub(super) fn kind_step(&self, cx: &mut Context<Self>) -> AnyElement {
        let words = words();
        let kinds = [
            (Kind::Bug, "bug"),
            (Kind::Idea, "lightbulb"),
            (Kind::Wording, "translate"),
        ]
        .map(|(kind, icon)| {
            let card = Card {
                id: kind.id(),
                icon,
                title: words.text(&format!("kinds.{}.title", kind.id())),
                hint: words.text(&format!("kinds.{}.description", kind.id())),
                on: self.form.kind == kind,
            };
            self.card(
                &card,
                move |this, window, cx| this.pick_kind(kind, window, cx),
                cx,
            )
        });
        let accounts = [
            (Account::None, "paper-plane-tilt"),
            (Account::Github, "github-mark"),
        ]
        .map(|(account, icon)| {
            let card = Card {
                id: account.id(),
                icon,
                title: words.text(&format!("accounts.{}.title", account.id())),
                hint: words.text(&format!("accounts.{}.description", account.id())),
                on: self.account == account,
            };
            self.card(&card, move |this, _, cx| this.pick_account(account, cx), cx)
                .into_any_element()
        });
        v_flex()
            .w_full()
            .gap(px(32.0))
            .child(v_flex().w_full().gap(px(12.0)).children(kinds))
            .child(
                v_flex()
                    .w_full()
                    .gap(px(12.0))
                    .child(ui::label(words.text("accountLabel")))
                    .children(accounts),
            )
            .into_any_element()
    }

    /// A list of many choices as a menu, and of a few as one row.
    fn choice(
        &self,
        field: Field,
        ids: &'static [&'static str],
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let (words, chosen) = (words(), self.form.choice(field));
        let label = words.label(self.form.kind, field);
        let view = cx.entity();
        if ids.len() <= 3 {
            let names: Vec<_> = ids.iter().map(|id| words.choice(field, id)).collect();
            let at = ids.iter().position(|id| *id == chosen).unwrap_or(0);
            let pick = move |at: usize, _: &mut Window, cx: &mut gpui::App| {
                view.update(cx, |this, cx| this.choose(field, ids[at], cx));
            };
            return h_flex()
                .child(ui::segmented(field.id(), &names, at, pick, cx))
                .into_any_element();
        }
        let button = ui::select(field.id(), label, words.choice(field, chosen), cx).w_full();
        let menu = SharedString::from(format!("{}-menu", field.id()));
        Menu::new(menu, button, move |_| {
            let rows = ids.iter().map(|id| {
                let view = view.clone();
                menu::item(words.choice(field, id), move |_, cx| {
                    view.update(cx, |this, cx| this.choose(field, id, cx));
                })
                .checked(*id == chosen)
                .into()
            });
            rows.collect()
        })
        .wide()
        .into_any_element()
    }

    /// A question with its hint, its control, and what is wrong with it.
    pub(super) fn question(
        &self,
        field: Field,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let words = words();
        let label = words.label(self.form.kind, field);
        let problem = self.form.problem(field);
        let problem = problem.filter(|_| self.checked.contains(&field));
        let sending = self.is_sending();
        let control = match field.input() {
            Input::Line => self.lines.get(&field).map(|input| {
                ui::field(input, label, cx)
                    .disabled(sending)
                    .when(problem.is_some(), |this| {
                        this.border_color(cx.theme().danger)
                    })
                    .into_any_element()
            }),
            Input::Short | Input::Long => self.areas.get(&field).map(|input| {
                let rows = if field.input() == Input::Short {
                    68.0
                } else {
                    112.0
                };
                Textarea::new(input)
                    .aria_label(label)
                    .h(px(rows))
                    .rounded(px(ui::RADIUS_MD))
                    .border_color(if problem.is_some() {
                        cx.theme().danger
                    } else {
                        cx.theme().input
                    })
                    .bg(theme::extra(cx).field)
                    .text_size(px(14.0))
                    .into_any_element()
            }),
            Input::Choice(ids) => Some(self.choice(field, ids, cx)),
        };
        let view = cx.weak_entity();
        let place = canvas(
            move |bounds, _, cx| {
                view.update(cx, |view, cx| view.placed(field, bounds, cx))
                    .ok();
            },
            |_, (), _, _| (),
        );
        let mark = field.is_required() && !matches!(field.input(), Input::Choice(_));
        v_flex()
            .relative()
            .w_full()
            .gap(px(8.0))
            .child(place.absolute().inset_0())
            .child(
                h_flex()
                    .gap(px(4.0))
                    .child(ui::label(label))
                    .when(mark, |this| {
                        this.child(div().text_color(cx.theme().danger).child("*"))
                    }),
            )
            .children(control)
            .children(words.hint(field).map(|hint| ui::hint(hint, cx)))
            .child(crate::wrong::wrong(
                SharedString::from(format!("wrong-{field:?}")),
                problem.map(|problem| words.problem(problem)),
                8.0,
            ))
    }

    pub(super) fn details_step(&self, cx: &mut Context<Self>) -> AnyElement {
        let kind = self.form.kind;
        let note = (kind == Kind::Idea).then(|| {
            h_flex()
                .w_full()
                .items_start()
                .p(px(12.0))
                .gap(px(10.0))
                .rounded(px(ui::RADIUS_LG))
                .border_1()
                .border_color(cx.theme().border)
                .bg(theme::card(cx))
                .child(ui::plain_icon("info", cx).flex_none().mt(px(2.0)))
                .child(ui::hint(words().text("scopeNote"), cx).flex_1().min_w_0())
        });
        let questions: Vec<_> = kind
            .fields()
            .iter()
            .map(|field| self.question(*field, cx))
            .collect();
        v_flex()
            .w_full()
            .gap(px(28.0))
            .children(note)
            .children(questions)
            .into_any_element()
    }
}
