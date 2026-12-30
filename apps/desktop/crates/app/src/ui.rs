//! The controls of the web app (`packages/ui`), with its sizes, corners, and
//! shades. The views use these, so a control looks the same everywhere.

use std::rc::Rc;

use gpui::{
    App, BoxShadow, Div, ElementId, Entity, FontWeight, Hsla, IntoElement, ParentElement as _,
    SharedString, Styled, Window, div, point, prelude::FluentBuilder as _, px, relative,
};
use gpui_component::{
    ActiveTheme as _, Disableable as _, h_flex,
    input::{Input, InputState},
    v_flex,
};

use crate::balance::Balanced;
use crate::control::Control;
use crate::mark::{At, Mark, Shape};
use crate::word::Word;
use crate::{icons, limit, motion, theme};
use lanjut_core::words::Piece;

/// `rounded-md`, `rounded-lg`, and `rounded-xl` of the web app.
pub const RADIUS_SM: f32 = 9.6;
pub const RADIUS_MD: f32 = 12.8;
pub const RADIUS_LG: f32 = 16.0;
pub const RADIUS_XL: f32 = 22.4;

/// A shadow with the numbers of the web. GPUI takes the blur as the spread of
/// its Gauss curve, and CSS takes half of it, so the same number would blur
/// twice as far here.
pub fn shadow(y: f32, blur: f32, spread: f32, opacity: f32) -> BoxShadow {
    BoxShadow {
        color: gpui::black().opacity(opacity),
        offset: point(px(0.0), px(y)),
        blur_radius: px(blur / 2.0),
        spread_radius: px(spread),
        inset: false,
    }
}

pub fn ring(color: Hsla) -> BoxShadow {
    BoxShadow {
        color,
        offset: point(px(0.0), px(0.0)),
        blur_radius: px(0.0),
        spread_radius: px(1.0),
        inset: false,
    }
}

pub fn shadow_xs() -> Vec<BoxShadow> {
    vec![shadow(1.0, 2.0, 0.0, 0.05)]
}

fn shadow_sm() -> Vec<BoxShadow> {
    vec![shadow(1.0, 3.0, 0.0, 0.1), shadow(1.0, 2.0, -1.0, 0.1)]
}

/// The surface of menus and popovers: a hairline ring and a soft shadow.
pub fn popover(cx: &App) -> Div {
    let share = crate::motion::here();
    v_flex()
        .bg(theme::card(cx))
        .rounded(px(RADIUS_MD))
        .shadow(vec![
            ring(cx.theme().foreground.opacity(0.1 * share)),
            shadow(4.0, 6.0, -1.0, 0.1 * share),
            shadow(2.0, 4.0, -2.0, 0.1 * share),
        ])
        .overflow_hidden()
}

/// White paper with a paper's corners, a hairline edge, and a soft shadow.
pub fn paper(child: impl IntoElement) -> Div {
    div()
        .w_full()
        .rounded(px(3.0))
        .overflow_hidden()
        .shadow(paper_shadows())
        .child(child)
}

pub fn paper_shadows() -> Vec<BoxShadow> {
    vec![
        ring(gpui::black().opacity(0.06)),
        shadow(1.0, 2.0, 0.0, 0.06),
        shadow(6.0, 16.0, -8.0, 0.18),
    ]
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Look {
    Primary,
    Outline,
    Ghost,
    /// Text with no ground, also under the pointer.
    Bare,
    Link,
    Danger,
}

/// A button 36px high, with the content that the caller puts in it.
pub fn button(id: impl Into<ElementId>, look: Look, cx: &App) -> Control {
    Control::new(id, look)
        .rounded(px(RADIUS_MD))
        .h(px(36.0))
        .px(px(10.0))
        .gap(px(6.0))
        .text_size(px(14.0))
        .font_weight(FontWeight::MEDIUM)
        .when(look == Look::Primary, |this| {
            let drop = if theme::extra(cx).dark { 0.3 } else { 0.05 };
            let mut shadows = vec![shadow(1.0, 2.0, 0.0, drop)];
            shadows.push(BoxShadow {
                color: theme::mixed(theme::extra(cx).primary_top, gpui::white(), 0.02),
                offset: point(px(0.0), px(1.0)),
                blur_radius: px(0.0),
                spread_radius: px(0.0),
                inset: true,
            });
            this.shadow(shadows)
        })
        .when(look == Look::Outline, |this| {
            this.border_1()
                .border_color(theme::extra(cx).outline_border)
                .shadow(shadow_xs())
        })
}

/// The content of a button. The button centers it, so a row that starts at the
/// left takes the full width.
pub fn content() -> Div {
    h_flex()
        .min_w_0()
        .gap(px(6.0))
        .text_size(px(14.0))
        .line_height(px(20.0))
}

fn ink(look: Look, cx: &App) -> Hsla {
    match look {
        Look::Primary => gpui::white(),
        Look::Outline | Look::Ghost | Look::Bare => cx.theme().foreground,
        Look::Link => cx.theme().link,
        Look::Danger => cx.theme().danger,
    }
}

/// A button with an icon before its label.
pub fn labeled(
    id: impl Into<ElementId>,
    look: Look,
    icon: &str,
    label: impl Into<SharedString>,
    cx: &App,
) -> Control {
    let label = label.into();
    button(id, look, cx)
        .pl(px(8.0))
        .accessibility_label(label.clone())
        .child(
            content()
                .child(icons::icon(icon).text_color(ink(look, cx)))
                .child(label),
        )
}

/// A button without an icon.
pub fn plain(
    id: impl Into<ElementId>,
    look: Look,
    label: impl Into<SharedString>,
    cx: &App,
) -> Control {
    let label = label.into();
    button(id, look, cx)
        .accessibility_label(label.clone())
        .child(content().child(label))
}

/// A square ghost button that holds one icon. Its name is its tooltip too.
pub fn icon_button(
    id: impl Into<ElementId>,
    icon: &'static str,
    label: impl Into<SharedString>,
    size: f32,
    cx: &App,
) -> Control {
    let label = label.into();
    let radius = if size < 28.0 {
        8.0
    } else if size < 36.0 {
        10.0
    } else {
        RADIUS_MD
    };
    button(id, Look::Ghost, cx)
        .size(px(size))
        .px(px(0.0))
        .rounded(px(radius))
        .accessibility_label(label.clone())
        .tooltip(label)
        .child(InkIcon(icon))
}

/// A row of a menu that this app draws itself.
pub fn menu_row(
    id: impl Into<ElementId>,
    icon: impl IntoElement,
    label: impl Into<SharedString>,
    cx: &App,
) -> Control {
    let label = label.into();
    button(id, Look::Ghost, cx)
        .w_full()
        .accessibility_label(label.clone())
        .child(content().w_full().child(icon).child(label))
}

/// The name of the app and a number, in the brand face.
pub fn brand(text: impl Into<SharedString>, size: f32) -> Div {
    div()
        .font_family(theme::BRAND)
        .font_weight(FontWeight::BOLD)
        .text_size(px(size))
        .line_height(relative(1.33))
        .child(text.into())
}

/// A title in the brand face, as tight as on the web. The heading of a list of
/// templates is `EXTRA_BOLD`.
pub fn title(text: impl Into<SharedString>, size: f32) -> Div {
    brand(text, size).font_family(theme::TITLE)
}

pub fn muted(text: impl Into<SharedString>, size: f32, cx: &App) -> Div {
    div()
        .text_size(px(size))
        .line_height(px(if size < 13.0 { 16.0 } else { 20.0 }))
        .text_color(cx.theme().muted_foreground)
        .child(text.into())
}

pub fn separator(cx: &App) -> Div {
    div().w_full().h(px(1.0)).flex_none().bg(cx.theme().border)
}

/// An icon in the text color, or in the quiet one.
pub fn quiet_icon(name: &str, cx: &App) -> gpui::Svg {
    icons::icon(name).text_color(cx.theme().muted_foreground)
}

/// An icon in the color of the text around it, also while that changes.
#[derive(gpui::IntoElement)]
pub struct InkIcon(pub &'static str);

impl gpui::RenderOnce for InkIcon {
    fn render(self, window: &mut Window, _: &mut App) -> impl IntoElement {
        icons::icon(self.0).text_color(window.text_style().color)
    }
}

pub fn plain_icon(name: &str, cx: &App) -> gpui::Svg {
    icons::icon(name).text_color(cx.theme().foreground)
}

/// The first letter of a name in a tinted circle.
pub fn avatar(name: &str, size: f32, cx: &App) -> Div {
    let letter: String = name
        .split_whitespace()
        .filter_map(|word| word.chars().next())
        .take(2)
        .flat_map(char::to_uppercase)
        .collect();
    h_flex()
        .size(px(size))
        .flex_none()
        .justify_center()
        .rounded_full()
        .border_1()
        .border_color(cx.theme().primary.opacity(0.15))
        .bg(cx.theme().primary.opacity(0.12))
        .text_size(px(size * 0.36))
        .line_height(relative(1.0))
        .font_weight(FontWeight::MEDIUM)
        .text_color(cx.theme().link)
        .child(letter)
}

/// How much of something is done, as a ring.
pub fn progress_ring(percent: u32, size: f32, cx: &App) -> impl IntoElement {
    use std::f32::consts::{FRAC_PI_2, TAU};
    let (track, ink) = (cx.theme().muted, cx.theme().primary);
    gpui::canvas(
        |_, _, _| (),
        move |bounds, (), window, _| {
            let center = bounds.center();
            let stroke = size / 8.0;
            let radius = (size - stroke) / 2.0;
            let mut arc = |share: f32, color: Hsla| {
                let steps = (share * 48.0).ceil().max(1.0) as usize;
                let at = |step: usize| {
                    let angle = share * TAU * step as f32 / steps as f32 - FRAC_PI_2;
                    center + point(px(angle.cos() * radius), px(angle.sin() * radius))
                };
                let mut path = gpui::PathBuilder::stroke(px(stroke));
                path.move_to(at(0));
                for step in 1..=steps {
                    path.line_to(at(step));
                }
                if let Ok(path) = path.build() {
                    window.paint_path(path, color);
                }
            };
            arc(1.0, track);
            if percent > 0 {
                arc(percent as f32 / 100.0, ink);
            }
        },
    )
    .size(px(size))
    .flex_none()
}

/// A row of choices of which one is on.
pub fn segmented(
    id: &'static str,
    labels: &[impl Copy + Into<SharedString>],
    selected: usize,
    pick: impl Fn(usize, &mut Window, &mut App) + 'static,
    cx: &App,
) -> Div {
    let pick = Rc::new(pick);
    let dark = theme::extra(cx).dark;
    let raised = if dark {
        theme::extra(cx).field
    } else {
        cx.theme().background
    };
    let at = At::default();
    let pill = Shape {
        color: raised,
        radius: 9.6,
        border: dark.then(|| cx.theme().input),
        // It would show through the clear pill of the dark theme.
        shadows: if dark { Vec::new() } else { shadow_sm() },
        ..Shape::default()
    };
    h_flex()
        .relative()
        .flex_none()
        .h(px(36.0))
        .p(px(3.0))
        .rounded(px(RADIUS_MD))
        .bg(cx.theme().muted)
        .child(Mark::new((id, labels.len()), &at, pill).spring(motion::PILL))
        .children(labels.iter().enumerate().map(|(index, label)| {
            let label: SharedString = (*label).into();
            let (on, pick) = (index == selected, pick.clone());
            let item = button((id, index), Look::Ghost, cx)
                .accessibility_label(label.clone())
                .child(
                    content()
                        .text_size(px(12.0))
                        .when(!on, |this| {
                            this.text_color(cx.theme().foreground.opacity(0.6))
                        })
                        .child(label),
                )
                .w_full()
                .min_w(px(36.0))
                .h(px(30.0))
                .rounded(px(9.6))
                .toggled(on)
                .bg(gpui::transparent_black())
                .on_click(move |_, window, cx| pick(index, window, cx));
            at.around(on.then_some(index), item)
                .flex_grow(1.0)
                .flex_shrink_0()
        }))
}

/// A text field of the web app: 36px high, with the corners of a button.
pub fn field(state: &Entity<InputState>, label: impl Into<SharedString>, cx: &App) -> Input {
    let pasted = state.clone();
    let input = Input::new(state)
        .on_paste(move |text, window, cx| limit::paste(&pasted, text, window, cx))
        .aria_label(label)
        .rounded(px(RADIUS_MD))
        .border_color(cx.theme().input)
        .bg(theme::extra(cx).field)
        .text_size(px(14.0));
    // `Input::h` is for a field with more than one line.
    Styled::h(input, px(36.0))
}

/// A message whose marked parts stand out.
pub fn with_bold(pieces: &[Piece], cx: &App) -> gpui::StyledText {
    marked(pieces, Some(cx.theme().foreground), FontWeight::MEDIUM)
}

/// A message whose marked parts are bold in the color of the rest.
pub fn with_strong(pieces: &[Piece]) -> gpui::StyledText {
    marked(pieces, None, FontWeight::BOLD)
}

fn marked(pieces: &[Piece], color: Option<Hsla>, weight: FontWeight) -> gpui::StyledText {
    let bold = gpui::HighlightStyle {
        color,
        font_weight: Some(weight),
        ..gpui::HighlightStyle::default()
    };
    let mut text = String::new();
    let mut marked = Vec::new();
    for piece in pieces {
        let start = text.len();
        text.push_str(&piece.text);
        if piece.tag.is_some() {
            marked.push((start..text.len(), bold));
        }
    }
    gpui::StyledText::new(text).with_highlights(marked)
}

/// The 3px ring around a control that has the focus.
pub fn focus_ring(cx: &App) -> Vec<BoxShadow> {
    vec![BoxShadow {
        color: cx.theme().ring.opacity(0.5),
        offset: point(px(0.0), px(0.0)),
        blur_radius: px(0.0),
        spread_radius: px(3.0),
        inset: false,
    }]
}

/// The 2px ring inside a tab that has the focus.
pub fn inner_ring(cx: &App) -> Vec<BoxShadow> {
    vec![BoxShadow {
        color: cx.theme().ring,
        offset: point(px(0.0), px(0.0)),
        blur_radius: px(0.0),
        spread_radius: px(2.0),
        inset: true,
    }]
}

/// The line under a row of tabs. A border would lie over the mark of the
/// active tab.
pub fn hairline(cx: &App) -> Div {
    div()
        .absolute()
        .left_0()
        .right_0()
        .bottom_0()
        .h(px(1.0))
        .bg(cx.theme().border)
}

/// The 32px size of a button.
pub fn small(button: Control) -> Control {
    button.h(px(32.0)).rounded(px(10.0))
}

/// A square 24px button that is on or off.
pub fn toggle(id: impl Into<ElementId>, icon: &str, label: Word, on: bool, cx: &App) -> Control {
    button(id, Look::Ghost, cx)
        .size(px(24.0))
        .px(px(0.0))
        .rounded(px(8.0))
        .accessibility_label(label)
        .tooltip(label)
        .toggled(on)
        .when(on, |this| this.bg(cx.theme().muted))
        .child(
            icons::icon(icon)
                .size(px(14.0))
                .text_color(cx.theme().foreground),
        )
}

/// The square button that takes an entry away.
pub fn trash(id: impl Into<ElementId>, label: Word, cx: &App) -> Control {
    small(button(id, Look::Outline, cx))
        .size(px(32.0))
        .px(px(0.0))
        .flex_none()
        .accessibility_label(label)
        .tooltip(label)
        .child(
            icons::icon("trash")
                .size(px(14.0))
                .text_color(cx.theme().danger),
        )
}

/// The button of a list of choices, as wide as its container.
pub fn select(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    shown: impl IntoElement,
    cx: &App,
) -> Control {
    button(id, Look::Ghost, cx)
        .border_1()
        .border_color(cx.theme().input)
        .bg(theme::extra(cx).field)
        .accessibility_label(label)
        .child(
            content()
                .w_full()
                .justify_between()
                .font_weight(FontWeight::NORMAL)
                .child(shown)
                .child(quiet_icon("caret-down", cx)),
        )
}

/// The value of a select, in the small letters of the settings.
pub fn small_text(text: impl Into<SharedString>) -> Div {
    div()
        .text_size(px(12.0))
        .line_height(px(16.0))
        .child(text.into())
}

/// A button that does something only when `on`.
pub fn enabled(button: Control, on: bool) -> Control {
    button.disabled(!on)
}

/// A longer hint under a control, with room between its lines.
pub fn hint(text: impl Into<SharedString>, cx: &App) -> Div {
    muted(text, 14.0, cx).line_height(px(21.0))
}

/// Muted text whose lines are about the same length.
pub fn balanced(text: impl Into<SharedString>, size: f32, cx: &App) -> Div {
    div()
        .text_size(px(size))
        .line_height(px(if size < 13.0 { 16.0 } else { 20.0 }))
        .text_color(cx.theme().muted_foreground)
        .child(Balanced(text.into()))
}

pub fn balanced_hint(text: impl Into<SharedString>, cx: &App) -> Div {
    balanced(text, 14.0, cx).line_height(px(21.0))
}

/// The icon of a page that is empty, on its gray ground.
pub fn empty_mark(icon: &str, cx: &App) -> Div {
    div()
        .size(px(40.0))
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(RADIUS_LG))
        .bg(cx.theme().muted)
        .child(plain_icon(icon, cx).size(px(24.0)))
}

/// What to do on a page that is empty, under its title.
pub fn empty_body(text: impl Into<SharedString>, cx: &App) -> Div {
    balanced(text, 14.0, cx)
        .w_full()
        .line_height(px(22.75))
        .text_center()
}

/// The start of an address that a person does not type, flush with the rest.
pub fn prefixed(input: Input, prefix: impl Into<SharedString>, cx: &App) -> Input {
    Styled::gap(input, px(0.0))
        .pl(px(8.0))
        .prefix(muted(prefix, 14.0, cx).font_weight(FontWeight::MEDIUM))
}

pub fn label(text: impl Into<SharedString>) -> Div {
    div()
        .text_size(px(14.0))
        .line_height(px(19.25))
        .font_weight(FontWeight::MEDIUM)
        .child(text.into())
}

/// The title and the one-line purpose at the top of a sheet.
pub fn heading(title: impl IntoElement, hint: impl Into<SharedString>, cx: &App) -> Div {
    v_flex()
        .gap(px(4.0))
        .child(
            div()
                .text_size(px(18.0))
                .line_height(px(28.0))
                .font_weight(FontWeight::SEMIBOLD)
                .child(title),
        )
        .child(muted(hint, 14.0, cx))
}

/// A control of an editor form under its label.
pub fn form_field(text: impl Into<SharedString>, control: impl IntoElement) -> Div {
    v_flex()
        .w_full()
        .min_w_0()
        .gap(px(12.0))
        .child(label(text))
        .child(control)
}

/// A setting: its quiet name at the left, and its control at the right.
pub fn setting(text: Word, control: impl IntoElement, cx: &App) -> Div {
    h_flex()
        .w_full()
        .justify_between()
        .gap(px(12.0))
        .child(muted(text, 14.0, cx).min_w_0())
        .child(control)
}

/// What is wrong with a field, under it.
pub fn error(text: impl Into<SharedString>, cx: &App) -> Div {
    div()
        .text_size(px(14.0))
        .line_height(px(20.0))
        .text_color(cx.theme().danger)
        .child(text.into())
}
