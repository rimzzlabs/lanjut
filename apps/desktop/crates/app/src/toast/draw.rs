//! How a toast looks: the measures of `sonner`, with the colors of the app.

use std::f32::consts::{FRAC_PI_2, TAU};
use std::time::{Duration, Instant};

use gpui::accesskit::Live;
use gpui::{
    AnyElement, App, Bounds, Context, DispatchPhase, Entity, FontWeight, Hsla,
    InteractiveElement as _, IntoElement, KeyDownEvent, MouseButton, MouseExitEvent,
    MouseMoveEvent, MouseUpEvent, ParentElement as _, PathBuilder, Pixels, Render, Role,
    SharedString, StatefulInteractiveElement as _, Styled as _, Window, canvas, div, point,
    prelude::FluentBuilder as _, px, radians, size,
};
use gpui_component::ActiveTheme as _;

use super::pile::{Card, WIDTH};
use super::{EDGE, Kind, Note, Toaster};
use crate::glow::glow;
use crate::word::Word;
use crate::{icons, theme, ui};

/// `sonner` sets its text in the font of the system, and not in that of the
/// page.
const FONT: &str = "Segoe UI";
const PADDING: f32 = 16.0;
const RING: f32 = 24.0;
const STROKE: f32 = 2.0;
/// One turn of the mark of something that goes on.
const TURN: f32 = 1.0;
const CLOSE: f32 = 20.0;
const LABEL: Word = Word::Ours([
    "Notifications",
    "Notifikasi",
    "Notifications",
    "Notificaciones",
    "Benachrichtigungen",
    "Notificações",
    "通知",
]);
const CLOSE_LABEL: Word = Word::Key("ui.close");

/// The seconds that the ring of a toast still has. As on the web, the ring
/// goes on under the pointer, where the time of the toast stands still.
pub(super) fn seconds_left(card: &Card<Note>, now: Instant) -> f32 {
    let toast = &card.note.toast;
    let lasts = toast.lasts.filter(|_| toast.kind == Kind::Undo);
    let passed = now.saturating_duration_since(card.born);
    lasts.map_or(0.0, |lasts| lasts.saturating_sub(passed).as_secs_f32())
}

/// The part of a circle from the top, clockwise.
fn arc(share: f32, bounds: Bounds<Pixels>, color: Hsla, window: &mut Window) {
    let center = bounds.center();
    let radius = (RING - STROKE) / 2.0;
    let steps = (share * 60.0).ceil().max(1.0) as usize;
    let at = |step: usize| {
        let angle = share * TAU * step as f32 / steps as f32 - FRAC_PI_2;
        center + point(px(angle.cos() * radius), px(angle.sin() * radius))
    };
    let mut path = PathBuilder::stroke(px(STROKE));
    path.move_to(at(0));
    for step in 1..=steps {
        path.line_to(at(step));
    }
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
    if share < 1.0 {
        for end in [at(0), at(steps)] {
            let half = px(STROKE / 2.0);
            let dot = Bounds::new(end - point(half, half), size(half * 2.0, half * 2.0));
            window.paint_quad(gpui::fill(dot, color).corner_radii(half));
        }
    }
}

fn ring(card: &Card<Note>, now: Instant, cx: &App) -> gpui::Div {
    let left = seconds_left(card, now);
    let whole = card.note.toast.lasts.unwrap_or(Duration::from_secs(1));
    let seconds = left.ceil();
    // With no motion it goes in steps of a second.
    let shown = if cx.reduce_motion() { seconds } else { left };
    let share = (shown / whole.as_secs_f32()).clamp(0.0, 1.0);
    let (track, ink) = (cx.theme().border, cx.theme().primary);
    div()
        .relative()
        .flex()
        .items_center()
        .justify_center()
        .size(px(RING))
        .ml(px(-3.0))
        .mr(px(8.0))
        .text_size(px(10.0))
        .line_height(px(15.0))
        .child(
            canvas(
                |_, _, _| (),
                move |bounds, (), window, _| {
                    arc(1.0, bounds, track, window);
                    if share > 0.0 {
                        arc(share, bounds, ink, window);
                    }
                },
            )
            .absolute()
            .top_0()
            .left(px(-0.5))
            .size_full(),
        )
        .child(SharedString::from(format!("{seconds:.0}")))
}

fn mark(card: &Card<Note>, now: Instant, ink: Hsla, cx: &App) -> Option<AnyElement> {
    let name = match card.note.toast.kind {
        Kind::Plain => return None,
        Kind::Undo => return Some(ring(card, now, cx).flex_none().into_any_element()),
        Kind::Success => "check-circle",
        Kind::Info => "info",
        Kind::Warning => "warning",
        Kind::Error => "x-circle",
        Kind::Loading => "circle-notch",
    };
    let mut icon = icons::icon(name).text_color(ink);
    if card.note.toast.kind == Kind::Loading && !cx.reduce_motion() {
        let passed = now.saturating_duration_since(card.born).as_secs_f32();
        let turned = radians(passed / TURN % 1.0 * TAU);
        icon = icon.with_transformation(gpui::Transformation::rotate(turned));
    }
    let icon = div().flex_none().ml(px(-4.0)).mr(px(5.0)).child(icon);
    Some(icon.into_any_element())
}

impl Toaster {
    /// The ground of a toast in this frame. Like a `scale` of the web, a size
    /// under 1 keeps the middle where it is.
    pub(super) fn place(&self, card: &Card<Note>, window: &Window) -> Bounds<Pixels> {
        let room = crate::visible::room(window);
        let (share, tall) = (card.way.size.value(), card.way.tall.value());
        let (wide, high) = (WIDTH * share, tall * share);
        let x = (WIDTH - wide) / 2.0 + card.way.x.value();
        let up = self.floor.value() + card.over_floor() + (tall - high) / 2.0;
        let left = room.width - px(EDGE + WIDTH) + px(x);
        let top = room.height - px(up + high);
        Bounds::new(point(left, top), size(px(wide), px(high)))
    }

    fn button(card: &Card<Note>, this: &Entity<Self>, cx: &App) -> Option<impl IntoElement> {
        let action = card.note.toast.action.as_ref()?;
        let (key, act, this) = (card.key, action.act.clone(), this.clone());
        let is_gone = card.leaves;
        let ring = ui::outline::focus_ring(cx);
        let button = div()
            .id("toast-action")
            .role(Role::Button)
            .aria_label(action.label)
            .track_focus(&card.note.focus)
            .flex_none()
            .flex()
            .items_center()
            .h(px(24.0))
            .px(px(8.0))
            .rounded(px(4.0))
            .bg(cx.theme().foreground)
            .text_color(theme::card(cx))
            .text_size(px(12.0))
            .line_height(px(18.0))
            .cursor_pointer()
            .focus_visible(move |style| style.shadow(ring))
            .on_mouse_down(MouseButton::Left, |_, window, cx| {
                // The text that the person writes in keeps the keyboard.
                window.prevent_default();
                cx.stop_propagation();
            })
            .child(action.label)
            .on_click(move |_, window, cx| {
                if is_gone {
                    return;
                }
                this.update(cx, |this, cx| this.close(key, window, cx));
                act(window, cx);
            });
        Some(button)
    }

    fn close_button(card: &Card<Note>, this: &Entity<Self>, cx: &App) -> Option<impl IntoElement> {
        if !card.note.toast.can_close() {
            return None;
        }
        let (key, this) = (card.key, this.clone());
        let theme = cx.theme();
        let (ring, muted) = (ui::outline::focus_ring(cx), theme.muted);
        let button = div()
            .id("toast-close")
            .role(Role::Button)
            .aria_label(CLOSE_LABEL)
            .track_focus(&card.note.close)
            .absolute()
            .top(px(CLOSE * -0.35))
            .left(px(CLOSE * -0.35))
            .size(px(CLOSE))
            .flex()
            .items_center()
            .justify_center()
            .rounded_full()
            .border_1()
            .border_color(theme.border)
            .bg(theme::card(cx))
            .opacity(card.way.words.value())
            .cursor_pointer()
            .occlude()
            .focus_visible(move |style| style.shadow(ring))
            .on_mouse_down(MouseButton::Left, |_, window, cx| {
                window.prevent_default();
                cx.stop_propagation();
            })
            .child(glow("toast-close-glow", muted).radius(CLOSE / 2.0))
            .child(icons::icon("x").size(px(12.0)).text_color(theme.foreground))
            .on_click(move |_, window, cx| {
                this.update(cx, |this, cx| this.close(key, window, cx));
            });
        Some(button)
    }

    fn words(card: &Card<Note>, cx: &App) -> gpui::Div {
        let toast = &card.note.toast;
        let head = toast.title.as_ref().unwrap_or(&toast.text);
        let quiet = if theme::extra(cx).dark { 0.91 } else { 0.247 };
        div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(px(2.0))
            .child(div().line_height(px(19.5)).child(head.clone()))
            .when(toast.title.is_some(), |this| {
                this.child(
                    div()
                        .line_height(px(18.2))
                        .font_weight(FontWeight::NORMAL)
                        .text_color(gpui::hsla(0.0, 0.0, quiet, 1.0))
                        .child(toast.text.clone()),
                )
            })
    }

    /// Notes how high the content of a toast is.
    fn measure(card: &Card<Note>, this: &Entity<Self>) -> impl IntoElement + use<> {
        let (key, this, known) = (card.key, this.clone(), card.height);
        canvas(
            move |bounds, window, cx| {
                let high = f32::from(bounds.size.height);
                if known == Some(high) {
                    return;
                }
                this.update(cx, |this, _| {
                    if let Some(card) = this.pile.card(key) {
                        card.height = Some(high);
                    }
                });
                window.defer(cx, |window, _| window.refresh());
                crate::moving::count_frame();
            },
            |_, (), _, _| {},
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full()
    }

    fn draw(
        &self,
        card: &Card<Note>,
        now: Instant,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let this = cx.entity();
        let at = self.place(card, window);
        let way = &card.way;
        let shown = way.shown.value();
        let high = card.height.unwrap_or_default();
        let ink = cx.theme().foreground;
        // Through a ground that is not there yet, its own shadow would show.
        let shadow = ui::shadow(4.0, 12.0, 0.0, 0.1 * shown * shown);
        let (key, leaves) = (card.key, card.leaves);
        let role = match card.note.toast.kind {
            Kind::Error | Kind::Warning => Role::Alert,
            _ => Role::Status,
        };
        let content = div()
            .absolute()
            .left((at.size.width - px(WIDTH)) / 2.0)
            .top((at.size.height - px(high)) / 2.0)
            .w(px(WIDTH))
            .p(px(PADDING + 1.0))
            .flex()
            .items_center()
            .gap(px(6.0))
            .opacity(way.words.value())
            .children(mark(card, now, ink, cx))
            .child(Self::words(card, cx))
            .children(Self::button(card, &this, cx))
            .child(Self::measure(card, &this));
        let toast = div()
            .id(("toast", key))
            .role(role)
            .aria_label(card.note.toast.spoken())
            .a11y_synthetic_children(|tree| tree.parent_node().set_live(Live::Polite))
            .absolute()
            .left(at.left())
            .top(at.top())
            .w(at.size.width)
            .h(at.size.height)
            .opacity(shown)
            .child(
                div()
                    .size_full()
                    .relative()
                    .overflow_hidden()
                    .rounded(px(ui::RADIUS_LG * way.size.value()))
                    .border_1()
                    .border_color(cx.theme().border)
                    .bg(theme::card(cx))
                    .shadow(vec![shadow]),
            )
            .child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full()
                    .overflow_hidden()
                    .child(content),
            )
            .children(Self::close_button(card, &this, cx))
            .when(!leaves, |this| {
                this.occlude().on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, event: &gpui::MouseDownEvent, window, cx| {
                        window.prevent_default();
                        this.press(key, event.position, cx);
                        cx.notify();
                    }),
                )
            });
        crate::slide::ghost(toast, leaves)
    }

    /// Hears the pointer in the whole window: a pull goes on beside the toast.
    fn follow(this: Entity<Self>) -> impl IntoElement {
        canvas(
            |_, _, _| (),
            move |_, (), window, _| {
                let (gone, up) = (this.clone(), this.clone());
                window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
                    if phase == DispatchPhase::Capture {
                        this.update(cx, |this, cx| this.moved(event.position, window, cx));
                    }
                });
                window.on_mouse_event(move |_: &MouseExitEvent, _, _, cx| {
                    gone.update(cx, |this, cx| {
                        this.is_away = true;
                        cx.notify();
                    });
                });
                window.on_mouse_event(move |event: &MouseUpEvent, phase, window, cx| {
                    if phase == DispatchPhase::Capture && event.button == MouseButton::Left {
                        up.update(cx, |this, cx| this.let_go(window, cx));
                    }
                });
            },
        )
        .absolute()
        .size_0()
    }
}

impl Render for Toaster {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.step(window, cx);
        let now = cx.background_executor().now();
        if self
            .pile
            .staying()
            .any(|card| card.note.toast.kind == Kind::Loading)
            && !cx.reduce_motion()
        {
            crate::moving::next_frame(window);
        }
        let region = self.region(window);
        // The newest one is drawn last, over the others.
        let cards: Vec<_> = (self.pile.cards.iter().rev())
            .map(|card| self.draw(card, now, window, cx).into_any_element())
            .collect();
        div()
            .id("toasts")
            .role(Role::Region)
            .aria_label(LABEL)
            .track_focus(&self.focus)
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                if event.keystroke.key == "escape" {
                    this.give_back(window, cx);
                    cx.stop_propagation();
                }
            }))
            .size_full()
            .relative()
            .font_family(FONT)
            .font_weight(FontWeight::MEDIUM)
            .text_size(px(13.0))
            .text_color(cx.theme().foreground)
            .child(Self::follow(cx.entity()))
            // Between two toasts the pointer is on them too.
            .child(
                div()
                    .absolute()
                    .left(region.left())
                    .top(region.top())
                    .w(region.size.width)
                    .h(region.size.height)
                    .occlude(),
            )
            .children(cards)
    }
}
