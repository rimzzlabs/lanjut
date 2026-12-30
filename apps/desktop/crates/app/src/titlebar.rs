//! The strip at the top of the window, over the sidebar and the page. It holds
//! the three buttons, and the rest of it moves the window. Windows itself moves
//! and snaps the window and runs the buttons: it asks which part of the window
//! the pointer is on (`WindowControlArea`).

use gpui::{
    AnyElement, App, Bounds, Hsla, InteractiveElement as _, IntoElement, ParentElement as _,
    PathBuilder, Pixels, Role, StatefulInteractiveElement as _, Styled as _, Window,
    WindowControlArea, canvas, deferred, div, fill, outline, point, prelude::FluentBuilder as _,
    px, rgb, size,
};
use gpui_component::{ActiveTheme as _, h_flex};

use crate::copy::window as text;
use crate::motion;
use crate::word::Word;

/// The height of the strip. The app starts under it.
pub const STRIP: f32 = 32.0;
/// The box of a button that shows.
const BOX: (f32, f32) = (28.0, 24.0);
/// Between two boxes, and beside the last one.
const GAP: f32 = 2.0;
const EDGE: f32 = 8.0;
/// The size of a sign.
const SIGN: f32 = 9.0;
/// What the three buttons take of the strip.
pub const BUTTONS: f32 = (BOX.0 + GAP) * 3.0 - GAP / 2.0 + EDGE;
/// Over every menu, dialog, and tour.
pub const ON_TOP: usize = gpui_base::POPUP_PRIORITY + 1000;

/// A control in the bar of the page that takes its own clicks. All the rest
/// of that bar moves the window too.
pub fn solid(control: impl IntoElement) -> gpui::Div {
    div().flex_none().occlude().child(control)
}

#[derive(Clone, Copy)]
enum Shape {
    Line,
    Square,
    TwoSquares,
    Cross,
}

struct Sign {
    id: &'static str,
    shape: Shape,
    label: Word,
    area: WindowControlArea,
}

/// Draws a sign with lines on whole pixels of the screen, so that it is sharp
/// at each scale.
fn draw(shape: Shape, bounds: Bounds<Pixels>, ink: Hsla, window: &mut Window) {
    let scale = window.scale_factor();
    let whole = |value: f32| (value * scale).round() / scale;
    let line = scale.round().max(1.0) / scale;
    let side = whole(SIGN);
    let left = whole(f32::from(bounds.center().x) - side / 2.0);
    let top = whole(f32::from(bounds.center().y) - side / 2.0);
    let part = |x: f32, y: f32, wide: f32, high: f32| {
        Bounds::new(point(px(left + x), px(top + y)), size(px(wide), px(high)))
    };
    let mut square = |at: Bounds<Pixels>| {
        let edge = outline(at, ink, gpui::BorderStyle::Solid);
        window.paint_quad(edge.border_widths(px(line)).corner_radii(px(1.5)));
    };
    match shape {
        Shape::Line => {
            let middle = whole((side - line) / 2.0);
            window.paint_quad(fill(part(0.0, middle, side, line), ink));
        }
        Shape::Square => square(part(0.0, 0.0, side, side)),
        Shape::TwoSquares => {
            let off = whole(2.0);
            square(part(0.0, off, side - off, side - off));
            // Of the one behind it, only the two sides that show.
            window.paint_quad(fill(part(off, 0.0, side - off, line), ink));
            let high = side - off - line;
            window.paint_quad(fill(part(side - line, line, line, high), ink));
        }
        Shape::Cross => {
            let mut path = PathBuilder::stroke(px(line * 1.1));
            let at = |x: f32, y: f32| point(px(left + x), px(top + y));
            path.move_to(at(0.0, 0.0));
            path.line_to(at(side, side));
            path.move_to(at(side, 0.0));
            path.line_to(at(0.0, side));
            if let Ok(path) = path.build() {
                window.paint_path(path, ink);
            }
        }
    }
}

/// A small box that shows, in an area that has no gap to the next one and goes
/// up to the corner of the screen.
fn button(sign: &Sign, window: &mut Window, cx: &mut App) -> impl IntoElement + use<> {
    let hovered = window.use_keyed_state((sign.id, 0_usize), cx, |_, _| false);
    let on = *hovered.read(cx);
    let share = motion::fade((sign.id, 1_usize), on, motion::TOUCH, window, cx);
    let ink = cx.theme().foreground;
    let closes = matches!(sign.area, WindowControlArea::Close);
    let (hover, press, on_hover): (Hsla, Hsla, Hsla) = if closes {
        let red: Hsla = rgb(0x00c4_2b1c).into();
        (red, red.blend(gpui::black().opacity(0.18)), gpui::white())
    } else {
        (ink.opacity(0.07), ink.opacity(0.14), ink)
    };
    let quiet = if window.is_window_active() { 0.8 } else { 0.4 };
    let color = ink
        .blend(on_hover.opacity(share))
        .opacity(quiet + (1.0 - quiet) * share);
    let shape = sign.shape;
    h_flex()
        .id(sign.id)
        .group(sign.id)
        .role(Role::Button)
        .aria_label(sign.label)
        .window_control_area(sign.area)
        .occlude()
        .h_full()
        .flex_none()
        .px(px(GAP / 2.0))
        .when(closes, |this| this.pr(px(EDGE)))
        .on_hover(move |on, _, cx| {
            hovered.update(cx, |hovered, cx| {
                *hovered = *on;
                cx.notify();
            });
        })
        .child(
            div()
                .w(px(BOX.0))
                .h(px(BOX.1))
                .rounded(px(8.0))
                .bg(hover.opacity(share))
                .id("box")
                .group_active(sign.id, move |style| style.bg(press))
                .child(
                    canvas(
                        |_, _, _| (),
                        move |bounds, (), window, _| draw(shape, bounds, color, window),
                    )
                    .size_full(),
                ),
        )
}

/// The ground of the strip, which what covers the page covers too.
pub fn ground(cx: &App) -> gpui::Div {
    div()
        .h(px(STRIP))
        .w_full()
        .flex_none()
        .bg(crate::theme::extra(cx).sidebar)
}

/// The part that moves the window and the three buttons, over everything.
pub fn layer(window: &mut Window, cx: &mut App) -> AnyElement {
    let max = if window.is_maximized() {
        (Shape::TwoSquares, text::RESTORE)
    } else {
        (Shape::Square, text::MAXIMIZE)
    };
    let signs = [
        Sign {
            id: "window-minimize",
            shape: Shape::Line,
            label: text::MINIMIZE,
            area: WindowControlArea::Min,
        },
        Sign {
            id: "window-maximize",
            shape: max.0,
            label: max.1,
            area: WindowControlArea::Max,
        },
        Sign {
            id: "window-close",
            shape: Shape::Cross,
            label: text::CLOSE,
            area: WindowControlArea::Close,
        },
    ];
    let buttons = signs.each_ref().map(|sign| button(sign, window, cx));
    let bar = h_flex()
        .absolute()
        .top_0()
        .left_0()
        .right_0()
        .h(px(STRIP))
        .child(
            div()
                .id("window-drag")
                .window_control_area(WindowControlArea::Drag)
                .occlude()
                .flex_1()
                .h_full(),
        )
        .children(buttons);
    deferred(bar).with_priority(ON_TOP).into_any_element()
}
