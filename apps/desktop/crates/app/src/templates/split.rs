//! One preset at full size, the others of its field beside it, and the bar
//! that says what the pages show and what to do with the look.

use std::sync::Arc;

use gpui::{
    Context, FontWeight, InteractiveElement as _, IntoElement, KeyDownEvent, ParentElement as _,
    SharedString, StatefulInteractiveElement as _, Styled as _, Window, div,
    prelude::FluentBuilder as _, px,
};
use gpui_component::{
    ActiveTheme as _, h_flex,
    scroll::{ScrollableElement as _, ScrollbarAxis},
    v_flex,
};
use lanjut_core::presets::{self, Field, Preset};

use super::{TemplatesEvent, TemplatesView};
use crate::bar;
use crate::copy::templates as text;
use crate::library::shown_title;
use crate::menu::{self, Menu, Row};
use crate::ui::outline::{Line, line};
use crate::ui::{self, Look};
use crate::{icons, preview, tile};

/// The gap between two tiles, and what is beside them in the list.
const GAP: f32 = 20.0;
const BESIDE: f32 = 48.0;
const TILE: f32 = 190.0;
/// A page with the padding of its pane, and free room on both sides.
const PAGE: f32 = 792.0 + 48.0 + 2.0 * 48.0;
const MOST: u16 = 4;

/// The columns of the list, and its width. On a wide window the list takes what
/// the page leaves, in tiles of one size. The web stays at two columns.
fn columns(room: f32) -> (u16, f32) {
    let wide = |count: u16| f32::from(count).mul_add(TILE + GAP, BESIDE - GAP);
    let more = (3..=MOST).rev().find(|count| wide(*count) <= room - PAGE);
    more.map_or_else(
        || (2, (room * 0.34).clamp(272.0, 448.0)),
        |count| (count, wide(count)),
    )
}

impl TemplatesView {
    fn field_select(&self, field: Field, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let view = cx.entity();
        let button = ui::select("field", text::FIELD, text::field(field).0, cx).w_full();
        Menu::new("fields", button, move |_| {
            let choices = Field::ALL.into_iter().map(|choice| {
                let view = view.clone();
                menu::item(text::field(choice).0, move |_, cx| {
                    view.update(cx, |this, cx| {
                        this.pick(presets::of_field(choice).next(), cx);
                    });
                })
                .checked(choice == field)
                .into()
            });
            choices.collect()
        })
        .wide()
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
        self.list_scroll
            .scroll_to_item(next / usize::from(columns(self.room).0));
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
                    text::preset_name(&preset),
                    scene,
                    Some(on),
                    cx,
                )
                .when(on && focused, |this| {
                    this.relative().child(line(Line::Paper, cx))
                })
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
            .grid_cols(columns(self.room).0)
            .gap_x(px(GAP))
            .gap_y(px(24.0))
            .children(tiles)
    }

    fn source_select(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let view = cx.entity();
        let resumes = self.library.read(cx).resumes();
        let current = self.source.as_ref().map(|resume| resume.id.clone());
        let shown = self
            .source
            .as_ref()
            .map_or(text::SAMPLE.text(), |resume| shown_title(resume));
        let shown = div()
            .min_w_0()
            .truncate()
            .child(shown.to_owned())
            .when(self.source.is_none(), |this| {
                this.text_color(cx.theme().muted_foreground)
            });
        let button = ui::select("source", text::WITH, shown, cx).max_w(px(224.0));
        Menu::new("sources", button, move |_| {
            let item = |label: &str, resume: Option<Arc<lanjut_core::model::Resume>>| {
                let view = view.clone();
                let on = current == resume.as_ref().map(|resume| resume.id.clone());
                menu::item(label.to_owned(), move |_, cx| {
                    view.update(cx, |this, cx| this.show(resume.clone(), cx));
                })
                .checked(on)
                .into()
            };
            let line = (!resumes.is_empty()).then_some(Row::Line);
            let saved = resumes
                .iter()
                .map(|resume| item(shown_title(resume), Some(resume.clone())));
            std::iter::once(item(&text::SAMPLE, None))
                .chain(line)
                .chain(saved)
                .collect()
        })
    }

    fn actions(&self, open: Preset, worn: bool, cx: &mut Context<Self>) -> impl IntoElement {
        // The names in the words can be long, so they end somewhere.
        let arrow = |label: bar::Text, ink| {
            ui::content()
                .child(div().max_w(px(192.0)).truncate().child(label))
                .child(icons::icon("arrow-right").text_color(ink))
        };
        let use_it = text::use_it(&text::preset_name(&open));
        let start = cx.listener(move |_, _: &gpui::ClickEvent, _, cx| {
            cx.emit(TemplatesEvent::Use(open));
        });
        let Some(target) = &self.source else {
            let use_it = bar::Text::new(use_it, bar::ICON);
            return h_flex().child(
                ui::button("use", Look::Primary, cx)
                    .takes_focus()
                    .says(use_it.clone())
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
        let label = bar::Text::new(label, bar::ICON);
        h_flex()
            .gap(px(8.0))
            .child(
                bar::plain("use", Look::Outline, use_it, cx)
                    .takes_focus()
                    .on_click(start),
            )
            .child(
                ui::button("target", Look::Primary, cx)
                    .takes_focus()
                    .says(label.clone())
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

    pub(super) fn controls(&self, open: Preset, cx: &mut Context<Self>) -> impl IntoElement {
        let worn = self
            .source
            .as_ref()
            .is_some_and(|resume| open.is_worn_by(resume));
        h_flex()
            .flex_none()
            .w_full()
            .px(px(if self.narrow { 16.0 } else { 32.0 }))
            .py(px(12.0))
            .bg(cx.theme().background)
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
        let back = bar::labeled("all", Look::Outline, "arrow-left", text::BACK, cx)
            .accessibility_label(text::ALL)
            .font_weight(FontWeight::MEDIUM)
            .on_click(cx.listener(|this, _, _, cx| this.pick(None, cx)));
        let list = div()
            .relative()
            .h_full()
            .flex_none()
            .w(px(columns(self.room).1))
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_list_is_as_on_the_web_until_a_third_column_fits() {
        assert_eq!(columns(700.0), (2, 272.0));
        assert_eq!(columns(1000.0), (2, 340.0));
        // A window of 1440 points with its sidebar.
        assert_eq!(columns(1214.0).0, 2);
        assert_eq!(columns(1593.0), (2, 448.0));
        assert_eq!(columns(1594.0), (3, 658.0));
        assert_eq!(columns(1804.0), (4, 868.0));
        assert_eq!(columns(5000.0), (4, 868.0));
    }

    #[test]
    fn a_wider_window_never_has_fewer_columns() {
        let counts: Vec<_> = (600..3000).map(|room| columns(room as f32)).collect();
        assert!(counts.is_sorted_by(|one, next| one.0 <= next.0 && one.1 <= next.1));
    }
}
