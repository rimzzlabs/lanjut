//! The color that comes over a row, a tab, or a card while the pointer is on
//! it. It fades in and out, as the color of a button does.

use gpui::{
    App, Bounds, DispatchPhase, Edges, ElementId, Entity, HitboxBehavior, Hsla, IntoElement,
    MouseExitEvent, MouseMoveEvent, Pixels, RenderOnce, Styled as _, Window, canvas, point, px,
    quad,
};

use crate::motion;

/// The first child of what it shines on, which must be `relative`.
#[derive(IntoElement)]
pub struct Glow {
    id: ElementId,
    ground: Hsla,
    edge: Option<Hsla>,
    radius: f32,
    inset: [f32; 2],
    shown: Edges<f32>,
}

pub fn glow(id: impl Into<ElementId>, ground: Hsla) -> Glow {
    Glow {
        id: id.into(),
        ground,
        edge: None,
        radius: 0.0,
        inset: [0.0; 2],
        shown: Edges::default(),
    }
}

/// How far the pointer is on something, for a text that changes its color, and
/// what `on_hover` tells it to.
pub fn over(id: impl Into<ElementId>, window: &mut Window, cx: &mut App) -> (f32, Entity<bool>) {
    let id = id.into();
    let hovered = window.use_keyed_state((id.clone(), "over"), cx, |_, _| false);
    let on = *hovered.read(cx);
    (
        motion::fade((id, "ink"), on, motion::TOUCH, window, cx),
        hovered,
    )
}

/// Remembers whether the pointer is on it.
pub fn note(hovered: Entity<bool>) -> impl Fn(&bool, &mut Window, &mut App) + 'static {
    move |on, _, cx| {
        hovered.update(cx, |hovered, cx| {
            *hovered = *on;
            cx.notify();
        });
    }
}

impl Glow {
    pub const fn radius(mut self, radius: f32) -> Self {
        self.radius = radius;
        self
    }

    /// It lies over the border of the card, and gives it this color.
    pub const fn edge(mut self, color: Hsla) -> Self {
        self.edge = Some(color);
        self.inset = [-1.0; 2];
        self
    }

    /// It shows on less than the area that reacts, by this much on each side.
    pub const fn smaller(mut self, by: Edges<f32>) -> Self {
        self.shown = by;
        self
    }

    /// The room above and below that stays free.
    pub const fn room(mut self, room: f32) -> Self {
        self.inset[1] = room;
        self
    }
}

impl RenderOnce for Glow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let hovered = window.use_keyed_state((self.id.clone(), "over"), cx, |_, _| false);
        let on = *hovered.read(cx);
        let share = motion::fade((self.id, "glow"), on, motion::TOUCH, window, cx);
        let (ground, edge, radius) = (self.ground, self.edge, self.radius);
        let by = self.shown.map(|by| px(*by));
        canvas(
            |bounds, window, _| window.insert_hitbox(bounds, HitboxBehavior::Normal),
            move |bounds: Bounds<Pixels>, hitbox, window, cx| {
                if share > 0.0 {
                    let faint = |color: Hsla| color.opacity(share);
                    let shown = Bounds::from_corners(
                        bounds.origin + point(by.left, by.top),
                        bounds.bottom_right() - point(by.right, by.bottom),
                    );
                    window.paint_quad(quad(
                        shown,
                        px(radius),
                        faint(ground),
                        px(if edge.is_some() { 1.0 } else { 0.0 }),
                        edge.map_or_else(gpui::transparent_black, faint),
                        gpui::BorderStyle::Solid,
                    ));
                }
                // What scrolls away under a pointer that rests makes no move.
                let is_on = hitbox.is_hovered(window);
                if is_on != *hovered.read(cx) {
                    let hovered = hovered.clone();
                    window.defer(cx, move |_, cx| {
                        hovered.update(cx, |hovered, cx| {
                            *hovered = is_on;
                            cx.notify();
                        });
                    });
                }
                let left = hovered.clone();
                window.on_mouse_event(move |_: &MouseMoveEvent, phase, window, cx| {
                    let is_on = hitbox.is_hovered(window);
                    if phase == DispatchPhase::Capture && is_on != *hovered.read(cx) {
                        hovered.update(cx, |hovered, cx| {
                            *hovered = is_on;
                            cx.notify();
                        });
                    }
                });
                window.on_mouse_event(move |_: &MouseExitEvent, _, _, cx| {
                    left.update(cx, |hovered, cx| {
                        if std::mem::take(hovered) {
                            cx.notify();
                        }
                    });
                });
            },
        )
        .absolute()
        .left(px(self.inset[0]))
        .right(px(self.inset[0]))
        .top(px(self.inset[1]))
        .bottom(px(self.inset[1]))
    }
}
