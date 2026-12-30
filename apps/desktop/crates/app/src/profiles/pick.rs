//! The boxed list of profiles to pick for a backup or a restore.

use std::rc::Rc;

use gpui::{
    App, Div, InteractiveElement as _, IntoElement, ParentElement as _, SharedString,
    StatefulInteractiveElement as _, Styled as _, Window, div, prelude::FluentBuilder as _, px,
};
use gpui_component::{ActiveTheme as _, Disableable as _, checkbox::Checkbox, h_flex, v_flex};
use lanjut_core::backup::Profile;

use crate::avatar;
use crate::ui;

/// Rows that show before the list scrolls.
const SHOWN: f32 = 4.0;
const ROW: f32 = 56.0;

pub struct Pick {
    pub profile: Profile,
    pub detail: String,
    pub on: bool,
    /// Nothing to pick: this device has it as it is.
    pub fixed: bool,
}

/// The name of a profile over one quiet line.
pub fn named(profile: &Profile, detail: String, cx: &App) -> Div {
    v_flex()
        .flex_1()
        .min_w_0()
        .items_start()
        .child(
            ui::label(avatar::label(profile))
                .max_w_full()
                .truncate()
                .line_height(px(20.0)),
        )
        .when(!detail.is_empty(), |this| {
            this.child(ui::muted(detail, 12.0, cx).max_w_full().truncate())
        })
}

/// A list in a box that scrolls past four rows.
pub fn boxed<E: IntoElement>(
    id: &'static str,
    rows: Vec<E>,
    cx: &App,
) -> impl IntoElement + use<E> {
    let border = cx.theme().border;
    div()
        .id(id)
        .w_full()
        .max_h(px(ROW * SHOWN + 16.0))
        .overflow_y_scroll()
        .rounded(px(ui::RADIUS_MD))
        .border_1()
        .border_color(border)
        .children(rows.into_iter().enumerate().map(|(index, row)| {
            div()
                .when(index > 0, |this| this.border_t_1().border_color(border))
                .child(row)
                .into_any_element()
        }))
}

/// The whole row toggles.
pub fn row<F: Fn(&str, bool, &mut Window, &mut App) + 'static>(
    pick: &Pick,
    toggle: F,
    cx: &mut App,
) -> impl IntoElement + use<F> {
    let id = pick.profile.id.clone();
    let (on, fixed) = (pick.on && !pick.fixed, pick.fixed);
    let toggle = Rc::new(move |window: &mut Window, cx: &mut App| toggle(&id, !on, window, cx));
    let boxed = toggle.clone();
    let name = avatar::label(&pick.profile);
    h_flex()
        .id(SharedString::from(format!("pick-{}", pick.profile.id)))
        .h(px(ROW))
        .px(px(12.0))
        .gap(px(12.0))
        .when(fixed, |this| this.opacity(0.6).cursor_not_allowed())
        .when(!fixed, |this| {
            this.cursor_pointer()
                .relative()
                .child(crate::glow::glow("glow", cx.theme().muted.opacity(0.6)))
                .on_click(move |_, window, cx| toggle(window, cx))
        })
        .child(
            Checkbox::new("on")
                .accessibility_label(name)
                .checked(on)
                .disabled(fixed)
                .on_click(move |_, window, cx| {
                    cx.stop_propagation();
                    boxed(window, cx);
                }),
        )
        .child(avatar::avatar(&pick.profile, 32.0, cx))
        .child(named(&pick.profile, pick.detail.clone(), cx))
}
