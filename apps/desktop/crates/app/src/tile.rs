//! A template's first page as a small sheet with its name under it. The
//! template page and the create sheet show the same tile.

use std::sync::Arc;

use gpui::{
    App, Div, ElementId, InteractiveElement as _, ParentElement as _, SharedString, Stateful,
    StatefulInteractiveElement as _, Styled as _, div, prelude::FluentBuilder as _, px,
};
use gpui_component::{ActiveTheme as _, h_flex, v_flex};
use lanjut_core::scene::Scene;

use crate::flight::{self, Place, Skin};
use crate::over::Over;
use crate::sheet::sheet;
use crate::{icons, theme, ui};

/// The corner of the paper.
pub const CORNER: f32 = 9.6;
/// The name of a tile and the room over it.
pub const UNDER_PAPER: f32 = 30.0;

/// The sheet while its page is not drawn yet: white paper with faint lines.
fn waiting(cx: &App) -> Div {
    let line = |width: f32| {
        div()
            .h(px(4.0))
            .w(gpui::relative(width))
            .rounded_full()
            .bg(gpui::black().opacity(0.06))
    };
    sheet(None, px(CORNER).into(), cx).child(
        v_flex()
            .absolute()
            .inset_0()
            .p(gpui::relative(0.09))
            .gap(px(8.0))
            .children([0.4, 0.25, 0.9, 0.85, 0.6, 0.3, 0.9, 0.8].map(line)),
    )
}

/// A tile. It is one choice of a list when `chosen` says whether it is on, and
/// a button when not.
pub fn tile(
    id: impl Into<ElementId>,
    name: impl Into<SharedString>,
    scene: Option<Arc<Scene>>,
    chosen: Option<bool>,
    cx: &App,
) -> Stateful<Div> {
    tile_at(None, id, name, scene, chosen, cx)
}

/// The same, with a sheet that can fly from its `place`.
pub fn tile_at(
    place: Option<Place>,
    id: impl Into<ElementId>,
    name: impl Into<SharedString>,
    scene: Option<Arc<Scene>>,
    chosen: Option<bool>,
    cx: &App,
) -> Stateful<Div> {
    let on = chosen == Some(true);
    let dark = theme::extra(cx).dark;
    let edge = if dark { gpui::white() } else { gpui::black() };
    let sheet = scene.map_or_else(
        || waiting(cx).relative(),
        |scene| sheet(Some(scene), px(CORNER).into(), cx),
    );
    let edge = ui::ring(edge.opacity(if dark { 0.1 } else { 0.05 }));
    let shadows = vec![
        edge.clone(),
        ui::shadow(1.0, 2.0, 0.0, 0.06),
        ui::shadow(8.0, 20.0, -10.0, 0.25),
    ];
    let away = place
        .as_ref()
        .is_some_and(|place| flight::is_away(place, cx));
    let spot = place.map(|place| {
        let skin = Skin {
            radius: CORNER,
            border: None,
            shadows,
        };
        flight::spot(place, skin)
    });
    let name = name.into();
    let label = name.clone();
    let face = Over::new(move |share, cx| {
        let between = |rest: f32, over: f32| (over - rest).mul_add(share, rest);
        let theme = cx.theme();
        let lift = if cx.reduce_motion() { 0.0 } else { share };
        let ring = div()
            .absolute()
            .top(px(-6.0))
            .bottom(px(-6.0))
            .left(px(-6.0))
            .right(px(-6.0))
            .rounded(px(CORNER + 5.0))
            .border_2()
            .border_color(theme.primary);
        let paper = div()
            .relative()
            .top(px(-2.0 * lift))
            .w_full()
            .rounded(px(CORNER))
            .shadow(vec![
                edge,
                ui::shadow(between(1.0, 2.0), between(2.0, 4.0), 0.0, 0.06),
                ui::shadow(
                    between(8.0, 14.0),
                    between(20.0, 28.0),
                    between(-10.0, -12.0),
                    between(0.25, 0.32),
                ),
            ])
            .child(sheet.rounded(px(CORNER)))
            .when(on, |this| this.child(ring))
            .when(away, |this| this.opacity(0.0));
        let ink = if on { 1.0 } else { share };
        let ink = theme::mixed(theme.muted_foreground, theme.foreground, ink);
        v_flex()
            .w_full()
            .gap(px(10.0))
            .child(div().relative().w_full().child(paper).children(spot))
            .child(
                h_flex()
                    .px(px(2.0))
                    .gap(px(6.0))
                    .text_size(px(14.0))
                    .line_height(px(20.0))
                    .font_weight(gpui::FontWeight::MEDIUM)
                    .text_color(ink)
                    .child(div().min_w_0().truncate().child(label))
                    .when(on, |this| {
                        this.child(icons::icon("check-circle-fill").text_color(theme.link))
                    }),
            )
    });
    v_flex()
        .id(id)
        .role(if chosen.is_some() {
            gpui::Role::RadioButton
        } else {
            gpui::Role::Button
        })
        .aria_label(name)
        .when_some(chosen, |this, on| this.aria_selected(on))
        .w_full()
        .rounded(px(ui::RADIUS_MD))
        .cursor_pointer()
        .child(face)
}
