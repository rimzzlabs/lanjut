//! What the code mode shows: the Form and Code switch in the strip of the
//! tabs, the bar with the view and the format, the code with its line of
//! status, and the page beside it.

use gpui::{
    Anchor, AnyElement, App, Context, Hsla, InteractiveElement as _, IntoElement,
    ParentElement as _, Role, SharedString, StatefulInteractiveElement as _, Styled as _, Window,
    div, prelude::FluentBuilder as _, px, relative,
};
use gpui_component::{
    ActiveTheme as _, h_flex,
    input::{IndentInline, OutdentInline, Textarea},
    kbd::Kbd,
    resizable::{ResizableState, h_resizable, resizable_panel},
    tooltip::Tooltip,
    v_flex,
};

use super::colors::Kind;
use super::{Developer, FORMATS, View, format_name, words};
use crate::bar;
use crate::editor::Editor;
use crate::menu::{self, Menu};
use crate::shell::edge;
use crate::ui::{self, Look};
use crate::word::Word;
use crate::{icons, theme};

/// The narrowest window with room for the code beside the page (`xl`).
const SPLIT_FROM: f32 = 1280.0;
/// The narrowest window with room for the words about the keys (`lg`).
const KEYS_FROM: f32 = 1024.0;
const NARROWEST: f32 = 280.0;
/// The room that a status with a long text keeps beside the words of the keys.
const LONG_STATUS: f32 = 200.0;

/// The syntax colors of the web app (`--syntax-*`).
pub(super) fn ink(kind: Kind, dark: bool) -> Hsla {
    let (light, deep) = match kind {
        Kind::Key => ((0.47, 0.12, 250.0), (0.8, 0.09, 245.0)),
        Kind::Text => ((0.5, 0.12, 150.0), (0.8, 0.12, 155.0)),
        Kind::Number => ((0.55, 0.14, 55.0), (0.82, 0.12, 70.0)),
        Kind::Literal | Kind::Quiet => ((0.52, 0.17, 330.0), (0.8, 0.12, 330.0)),
    };
    let (lightness, chroma, hue) = if dark { deep } else { light };
    theme::oklch(lightness, chroma, hue)
}

/// The view that has room: a narrow window shows a split as the code alone.
fn shown_view(view: View, room: f32) -> View {
    match view {
        View::Split if room < SPLIT_FROM => View::Code,
        view => view,
    }
}

struct Choice<T> {
    value: T,
    label: Word,
    icon: Option<&'static str>,
}

/// A row of choices of which one is on, as text or as icons.
fn switch<T: Copy + PartialEq + 'static>(
    id: &'static str,
    label: Word,
    height: f32,
    choices: Vec<Choice<T>>,
    current: T,
    pick: impl Fn(&mut Editor, T, &mut Window, &mut Context<Editor>) + Copy + 'static,
    cx: &mut Context<Editor>,
) -> AnyElement {
    let dark = theme::extra(cx).dark;
    let raised = if dark {
        theme::extra(cx).field
    } else {
        cx.theme().background
    };
    let quiet = cx.theme().foreground.opacity(0.6);
    let border = cx.theme().input;
    let items: Vec<_> = choices
        .into_iter()
        .enumerate()
        .map(|(index, choice)| {
            let on = choice.value == current;
            let value = choice.value;
            let says = bar::Text::new(choice.label, 20.0).size(12.0);
            let shown = match choice.icon {
                Some(name) => ui::InkIcon(name).into_any_element(),
                None => says.clone().into_any_element(),
            };
            // Only the text answers to the pointer.
            ui::button((id, index), Look::Bare, cx)
                .says(says)
                .takes_focus()
                .when(choice.icon.is_some(), |this| this.tooltip(choice.label))
                .child(ui::content().text_size(px(12.0)).child(shown))
                .min_w(px(36.0))
                .h(px(height - 6.0))
                .px(px(10.0))
                .rounded(px(ui::RADIUS_SM))
                .toggled(on)
                .when(!on, |this| this.quiet_in(quiet))
                .when(on, |this| this.bg(raised))
                .when(on && !dark, |this| this.shadow(ui::shadow_xs()))
                .when(on && dark, |this| this.border_1().border_color(border))
                .on_click(cx.listener(move |this, _, window, cx| {
                    if !on {
                        pick(this, value, window, cx);
                    }
                }))
        })
        .collect();
    h_flex()
        .id(id)
        .role(Role::Group)
        .aria_label(label)
        .flex_none()
        .h(px(height))
        .p(px(3.0))
        .rounded(px(ui::RADIUS_MD))
        .bg(cx.theme().muted)
        .children(items)
        .into_any_element()
}

impl Editor {
    /// Form or Code, before the first tab in both modes.
    pub(in crate::editor) fn mode_switch(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        if !Developer::of(cx).enabled {
            return None;
        }
        let choices = [(false, words::FORM), (true, words::CODE)].map(|(value, label)| Choice {
            value,
            label,
            icon: None,
        });
        let switch = switch(
            "editor-mode",
            words::MODE,
            30.0,
            choices.into(),
            self.is_coding(cx),
            |this, code, window, cx| {
                if this.is_frozen() || this.shows_letter() {
                    return;
                }
                if code {
                    this.show_code(window, cx);
                } else {
                    this.show_form(window, cx);
                }
            },
            cx,
        );
        let switch =
            div()
                .relative()
                .child(switch)
                .when(self.is_frozen() || self.shows_letter(), |this| {
                    let over = div().absolute().inset_0().occlude();
                    this.opacity(0.5).child(over)
                });
        let switch = div().flex_none().pl(px(12.0)).mb(px(3.0)).child(switch);
        Some(switch.into_any_element())
    }

    fn view_switch(&self, view: View, room: f32, cx: &mut Context<Self>) -> AnyElement {
        let choices = [
            (View::Code, words::CODE, "code"),
            (View::Split, words::SPLIT, "square-split-horizontal"),
            (View::Preview, words::PREVIEW, "eye"),
        ];
        let choices = choices
            .into_iter()
            .filter(|(view, ..)| room >= SPLIT_FROM || *view != View::Split)
            .map(|(value, label, icon)| Choice {
                value,
                label,
                icon: Some(icon),
            });
        switch(
            "code-view",
            words::VIEW,
            36.0,
            choices.collect(),
            view,
            Self::set_code_view,
            cx,
        )
    }

    fn format_menu(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let current = Developer::of(cx).format;
        let editor = cx.entity();
        let name = format_name(current);
        let label = SharedString::from(format!("{}: {name}", words::FORMAT));
        let button = ui::select("code-format", label, name, cx)
            .w(px(112.0))
            .h(px(32.0));
        Menu::new("code-formats", button, move |_| {
            let rows = FORMATS.map(|format| {
                let editor = editor.clone();
                menu::item(format_name(format), move |window, cx| {
                    editor.update(cx, |this, cx| this.set_code_format(format, window, cx));
                })
                .checked(format == current)
                .into()
            });
            rows.into()
        })
        .anchor(Anchor::TopRight, 4.0)
    }

    fn code_status(&self, cx: &App) -> gpui::Div {
        let row = h_flex()
            .flex_auto()
            .min_w_0()
            .gap(px(6.0))
            .overflow_hidden();
        let icon = |name: &str, color| icons::icon(name).size(px(14.0)).text_color(color);
        let read = match &self.code.draft {
            None => Some(&Ok(None)),
            Some(draft) => draft.read.as_ref(),
        };
        // A long text is cut, but not to less than this.
        let is_long = matches!(read, Some(Err(_) | Ok(Some(_))));
        let row = row.when(is_long, |row| row.flex_basis(px(LONG_STATUS)));
        match read {
            None => row.child(words::PENDING),
            Some(Ok(None)) => row
                .child(icon("check-circle-fill", cx.theme().link))
                .child(words::VALID),
            Some(Ok(Some(note))) => row.child(icon("info", cx.theme().muted_foreground)).child(
                div()
                    .id("code-left-out")
                    .min_w_0()
                    .truncate()
                    .tooltip({
                        let words = note.clone();
                        move |window, cx| Tooltip::new(words.clone()).build(window, cx)
                    })
                    .child(note.clone()),
            ),
            Some(Err(failure)) => {
                let danger = cx.theme().danger;
                row.child(icon("warning-circle", danger))
                    .child(
                        div()
                            .flex_none()
                            .font_weight(gpui::FontWeight::MEDIUM)
                            .text_color(danger)
                            .child(words::INVALID),
                    )
                    .child(
                        div()
                            .id("code-error")
                            .min_w_0()
                            .truncate()
                            .font_family(super::MONO)
                            .tooltip({
                                let why = failure.why.clone();
                                move |window, cx| Tooltip::new(why.clone()).build(window, cx)
                            })
                            .child(failure.why.clone()),
                    )
                    .when(failure.more > 0, |this| {
                        this.child(div().flex_none().child(words::more(failure.more)))
                    })
            }
        }
    }

    /// One line of a fixed height, so the code does not move with the status.
    /// Where the words about the keys do not fit beside the status, they go to
    /// a second line, which the height hides.
    fn code_footer(&self, room: f32, cx: &App) -> impl IntoElement + use<> {
        const LINE: f32 = 35.0;
        h_flex()
            .debug_selector(|| "code-footer".into())
            .h(px(LINE + 1.0))
            .flex_none()
            .flex_wrap()
            .content_start()
            .overflow_hidden()
            .px(px(24.0))
            .gap_x(px(12.0))
            .border_t_1()
            .border_color(cx.theme().border)
            .text_size(px(12.0))
            .text_color(cx.theme().muted_foreground)
            .child(
                self.code_status(cx)
                    .id("code-status")
                    .debug_selector(|| "code-status".into())
                    .h(px(LINE))
                    .role(Role::Status),
            )
            .when(room >= KEYS_FROM, |this| {
                this.child(
                    h_flex()
                        .id("code-keys")
                        .debug_selector(|| "code-keys".into())
                        .role(Role::Label)
                        .aria_label(words::keys_said())
                        .h(px(LINE))
                        .flex_none()
                        .whitespace_nowrap()
                        .children(words::keys().into_iter().map(|hint| {
                            div()
                                .flex_none()
                                .when(hint.apart, |this| this.ml(px(4.0)))
                                .map(|this| {
                                    if hint.is_key {
                                        this.child(Kbd::label(hint.text))
                                    } else {
                                        this.child(hint.text)
                                    }
                                })
                        })),
                )
            })
    }

    fn code_pane(
        &mut self,
        room: f32,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let field = self.code_field(window, cx);
        let label = words::label(format_name(Developer::of(cx).format));
        v_flex()
            .size_full()
            .bg(cx.theme().background)
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    // Before the field, which has its own idea of an indent.
                    .capture_action(cx.listener(|this, _: &IndentInline, window, cx| {
                        cx.stop_propagation();
                        this.indent_code(false, window, cx);
                    }))
                    .capture_action(cx.listener(|this, _: &OutdentInline, window, cx| {
                        cx.stop_propagation();
                        this.indent_code(true, window, cx);
                    }))
                    .child(
                        Textarea::new(&field)
                            .appearance(false)
                            .bordered(false)
                            .aria_label(label)
                            .h(relative(1.0))
                            .px(px(24.0))
                            .py(px(12.0))
                            .font_family(super::MONO)
                            .text_size(px(14.0))
                            .line_height(px(24.0)),
                    ),
            )
            .child(self.code_footer(room, cx))
    }

    /// The code mode under the strip of the tabs. No form is in it.
    pub(in crate::editor) fn code_workspace(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let room = f32::from(crate::visible::room(window).width);
        let view = shown_view(Developer::of(cx).view, room);
        let body = match view {
            View::Code => self.code_pane(room, window, cx).into_any_element(),
            View::Preview => v_flex()
                .size_full()
                .child(self.desk(window, cx))
                .into_any_element(),
            View::Split => {
                let key = "code-split-sizes";
                let split = window.use_keyed_state(key, cx, |_, _| ResizableState::default());
                let shared = f32::from(split.read(cx).container_size());
                // As on the web. Nothing is measured in the first frame.
                let least = if shared > 0.0 {
                    shared * 0.3
                } else {
                    NARROWEST
                };
                let sizes = px(least)..gpui::Pixels::MAX;
                let moves = split.clone();
                let stop = edge::stop("code-edge", window, cx).left_0().on_key_down(
                    move |event, window, cx| {
                        moves.update(cx, |split, cx| {
                            let from = split.sizes().first().map_or(0.0, |size| (*size).into());
                            let bounds = (least, shared - least);
                            if let Some(to) = edge::key(event, from, bounds, shared) {
                                cx.stop_propagation();
                                split.resize_panel(0, px(to), window, cx);
                            }
                        });
                    },
                );
                h_resizable("code-split")
                    .with_state(&split)
                    .child(
                        resizable_panel()
                            .size_range(sizes.clone())
                            .child(self.code_pane(room, window, cx)),
                    )
                    .child(
                        resizable_panel()
                            .size_range(sizes)
                            .child(stop)
                            .child(v_flex().size_full().child(self.desk(window, cx)))
                            .children(edge::ring("code-edge", window, cx)),
                    )
                    .into_any_element()
            }
        };
        v_flex()
            .flex_1()
            .min_h_0()
            .w_full()
            .child(
                h_flex()
                    .h(px(48.0))
                    .flex_none()
                    .px(px(24.0))
                    .justify_between()
                    .border_b_1()
                    .border_color(cx.theme().border)
                    .bg(theme::card(cx))
                    .child(self.view_switch(view, room, cx))
                    .child(self.format_menu(cx)),
            )
            .child(div().flex_1().min_h_0().w_full().child(body))
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_split_with_no_room_shows_the_code_alone() {
        assert_eq!(shown_view(View::Split, 1279.0), View::Code);
        assert_eq!(shown_view(View::Split, 1280.0), View::Split);
        assert_eq!(shown_view(View::Preview, 900.0), View::Preview);
    }
}
