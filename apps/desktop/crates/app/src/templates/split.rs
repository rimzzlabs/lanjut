//! One preset at full size, the others of its field beside it, and the bar
//! that says what the pages show and what to do with the look.

use gpui::{
    Context, FontWeight, InteractiveElement as _, IntoElement, KeyDownEvent, ParentElement as _,
    SharedString, StatefulInteractiveElement as _, Styled as _, Window, div,
    prelude::FluentBuilder as _, px,
};
use gpui_component::{
    ActiveTheme as _, h_flex,
    menu::{DropdownMenu as _, PopupMenuItem},
    scroll::{ScrollableElement as _, ScrollbarAxis},
    v_flex,
};
use lanjut_core::presets::{self, Field, Preset};

use super::{TemplatesEvent, TemplatesView};
use crate::copy::templates as text;
use crate::library::shown_title;
use crate::ui::{self, Look};
use crate::{icons, preview, tile};

impl TemplatesView {
    fn field_select(&self, field: Field, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let view = cx.entity();
        ui::select("field", text::FIELD, text::field(field).0, cx)
            .w_full()
            .dropdown_menu(move |menu, _, _| {
                Field::ALL.into_iter().fold(menu, |menu, choice| {
                    let view = view.clone();
                    menu.item(
                        PopupMenuItem::new(text::field(choice).0)
                            .checked(choice == field)
                            .on_click(move |_, _, cx| {
                                view.update(cx, |this, cx| {
                                    this.pick(presets::of_field(choice).next(), cx);
                                });
                            }),
                    )
                })
            })
    }

    /// The arrow keys move the choice, as in a group of radio buttons.
    fn step(&mut self, event: &KeyDownEvent, cx: &mut Context<Self>) {
        let Some(open) = self.open else {
            return;
        };
        let all: Vec<_> = presets::of_field(open.field).collect();
        let at = all.iter().position(|preset| *preset == open).unwrap_or(0);
        let next = match event.keystroke.key.as_str() {
            "down" | "right" => (at + 1) % all.len(),
            "up" | "left" => (at + all.len() - 1) % all.len(),
            _ => return,
        };
        cx.stop_propagation();
        self.list_scroll.scroll_to_item(next / 2);
        self.pick(Some(all[next]), cx);
    }

    fn list(&self, open: Preset, window: &Window, cx: &mut Context<Self>) -> impl IntoElement {
        let focused = self.list_focus.is_focused(window) && window.last_input_was_keyboard();
        let tiles: Vec<_> = presets::of_field(open.field)
            .map(|preset| {
                let scene = self.tiles.get(&self.key(preset)).cloned();
                let on = preset == open;
                tile::tile(
                    SharedString::from(preset.id()),
                    preset.name(),
                    scene,
                    Some(on),
                    cx,
                )
                .when(on && focused, |this| this.shadow(ui::focus_ring(cx)))
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.list_focus.focus(window, cx);
                    this.pick(Some(preset), cx);
                }))
            })
            .collect();
        div()
            .id("presets")
            .role(gpui::Role::RadioGroup)
            .aria_label(text::LIST)
            .track_focus(&self.list_focus)
            .tab_index(0)
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, _, cx| this.step(event, cx)))
            .grid()
            .grid_cols(2)
            .gap_x(px(20.0))
            .gap_y(px(24.0))
            .children(tiles)
    }

    fn source_select(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let view = cx.entity();
        let resumes = self.library.read(cx).resumes();
        let current = self.source.as_ref().map(|resume| resume.id.clone());
        let shown = self.source.as_ref().map_or(text::SAMPLE, shown_title);
        let shown = div()
            .min_w_0()
            .truncate()
            .child(shown.to_owned())
            .when(self.source.is_none(), |this| {
                this.text_color(cx.theme().muted_foreground)
            });
        ui::select("source", text::WITH, shown, cx)
            .max_w(px(224.0))
            .dropdown_menu(move |menu, _, _| {
                let item = |label: &str, resume: Option<lanjut_core::model::Resume>| {
                    let view = view.clone();
                    let on = current == resume.as_ref().map(|resume| resume.id.clone());
                    PopupMenuItem::new(label.to_owned())
                        .checked(on)
                        .on_click(move |_, _, cx| {
                            view.update(cx, |this, cx| this.show(resume.clone(), cx));
                        })
                };
                let menu = menu
                    .max_h(px(320.0))
                    .scrollable(true)
                    .item(item(text::SAMPLE, None));
                let menu = if resumes.is_empty() {
                    menu
                } else {
                    menu.separator()
                };
                resumes.iter().fold(menu, |menu, resume| {
                    menu.item(item(shown_title(resume), Some(resume.clone())))
                })
            })
    }

    fn actions(&self, open: Preset, worn: bool, cx: &mut Context<Self>) -> impl IntoElement {
        let arrow = |label: String, ink| {
            ui::content()
                .child(div().max_w(px(192.0)).truncate().child(label))
                .child(icons::icon("arrow-right").text_color(ink))
        };
        let use_it = text::use_it(&open.name());
        let start = cx.listener(move |_, _: &gpui::ClickEvent, _, cx| {
            cx.emit(TemplatesEvent::Use(open));
        });
        let Some(target) = &self.source else {
            return h_flex().child(
                ui::button("use", Look::Primary, cx)
                    .accessibility_label(use_it.clone())
                    .child(arrow(use_it, gpui::white()))
                    .on_click(start),
            );
        };
        let (title, id) = (shown_title(target), target.id.clone());
        let label = if worn {
            text::open(title)
        } else {
            text::apply_to(title)
        };
        h_flex()
            .gap(px(8.0))
            .child(ui::plain("use", Look::Outline, use_it, cx).on_click(start))
            .child(
                ui::button("target", Look::Primary, cx)
                    .accessibility_label(label.clone())
                    .child(arrow(label, gpui::white()))
                    .on_click(cx.listener(move |_, _, _, cx| {
                        cx.emit(if worn {
                            TemplatesEvent::Open(id.clone())
                        } else {
                            TemplatesEvent::Apply(id.clone(), open)
                        });
                    })),
            )
    }

    fn controls(&self, open: Preset, cx: &mut Context<Self>) -> impl IntoElement {
        let worn = self
            .source
            .as_ref()
            .is_some_and(|resume| open.is_worn_by(resume));
        h_flex()
            .flex_none()
            .w_full()
            .px(px(32.0))
            .py(px(12.0))
            .gap(px(16.0))
            .border_t_1()
            .border_color(cx.theme().border)
            .child(
                h_flex()
                    .flex_1()
                    .min_w_0()
                    .gap(px(12.0))
                    .child(
                        h_flex()
                            .min_w_0()
                            .gap(px(8.0))
                            .child(ui::muted(text::WITH, 14.0, cx).flex_none())
                            .child(self.source_select(cx)),
                    )
                    .when(worn, |this| {
                        this.child(
                            h_flex()
                                .flex_none()
                                .gap(px(4.0))
                                .child(
                                    icons::icon("check-bold")
                                        .size(px(14.0))
                                        .text_color(cx.theme().link),
                                )
                                .child(ui::muted(text::IN_USE, 14.0, cx)),
                        )
                    }),
            )
            .child(self.actions(open, worn, cx))
    }

    pub(super) fn split(
        &self,
        open: Preset,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let back = ui::labeled("all", Look::Outline, "arrow-left", text::BACK, cx)
            .accessibility_label(text::ALL)
            .font_weight(FontWeight::MEDIUM)
            .on_click(cx.listener(|this, _, _, cx| this.pick(None, cx)));
        let list = div()
            .relative()
            .h_full()
            .flex_none()
            .w(px((self.room * 0.34).clamp(272.0, 448.0)))
            .child(
                div()
                    .id("preset-list")
                    .size_full()
                    .overflow_y_scroll()
                    .track_scroll(&self.list_scroll)
                    .child(
                        v_flex()
                            .p(px(32.0))
                            .pr(px(16.0))
                            .gap(px(20.0))
                            .child(
                                h_flex().gap(px(8.0)).child(back).child(
                                    div()
                                        .flex_1()
                                        .min_w_0()
                                        .child(self.field_select(open.field, cx)),
                                ),
                            )
                            .child(self.list(open, window, cx)),
                    ),
            )
            .scrollbar(&self.list_scroll, ScrollbarAxis::Vertical);
        let sheets = div()
            .relative()
            .flex_1()
            .min_w_0()
            .h_full()
            .child(
                div()
                    .id("preset-pages")
                    .size_full()
                    .overflow_y_scroll()
                    .track_scroll(&self.page_scroll)
                    .child(
                        div()
                            .p(px(32.0))
                            .pl(px(16.0))
                            .child(preview::sheets(&self.pages, cx)),
                    ),
            )
            .scrollbar(&self.page_scroll, ScrollbarAxis::Vertical);
        v_flex()
            .size_full()
            .child(
                h_flex()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .items_start()
                    .child(list)
                    .child(sheets),
            )
            .child(self.controls(open, cx))
    }
}
