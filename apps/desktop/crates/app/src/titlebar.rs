//! The top of the window. The bar of the page and the head of the sidebar are
//! the title bar too, so the app has one bar and not two. Windows moves the
//! window, snaps it, and runs the three buttons: it asks which part of the
//! window the pointer is on (`WindowControlArea`).

use gpui::{
    AnyElement, App, FontWeight, Hsla, InteractiveElement as _, IntoElement, ParentElement as _,
    Role, StatefulInteractiveElement as _, Styled as _, Window, WindowControlArea, deferred, div,
    prelude::FluentBuilder as _, px, rgb,
};
use gpui_component::{ActiveTheme as _, WindowExt as _, h_flex};

use crate::copy::window as text;
use crate::shell::BAR;
use crate::word::Word;

/// The width of a button, as Windows draws its own.
const BUTTON: f32 = 46.0;
/// What the three buttons take of the bar.
pub const BUTTONS: f32 = BUTTON * 3.0;
/// Windows 10 and 11 both have this font with the signs of the buttons.
const SIGNS: &str = "Segoe MDL2 Assets";
/// Over every menu, dialog, and tour.
pub const ON_TOP: usize = gpui_base::POPUP_PRIORITY + 1000;

/// A control in the bar that takes its own clicks. All the rest of the bar
/// moves the window.
pub fn solid(control: impl IntoElement) -> gpui::Div {
    div().flex_none().occlude().child(control)
}

struct Sign {
    id: &'static str,
    sign: &'static str,
    label: Word,
    area: WindowControlArea,
}

fn button(sign: &Sign, window: &Window, cx: &App) -> impl IntoElement + use<> {
    let ink = cx.theme().foreground;
    let closes = matches!(sign.area, WindowControlArea::Close);
    let (hover, press, on_hover): (Hsla, Hsla, Hsla) = if closes {
        let red: Hsla = rgb(0x00c4_2b1c).into();
        (red, red.opacity(0.9), gpui::white())
    } else {
        (ink.opacity(0.06), ink.opacity(0.1), ink)
    };
    h_flex()
        .id(sign.id)
        .role(Role::Button)
        .aria_label(sign.label)
        .window_control_area(sign.area)
        .occlude()
        .w(px(BUTTON))
        .h_full()
        .flex_none()
        .justify_center()
        .font_family(SIGNS)
        .font_weight(FontWeight::NORMAL)
        .text_size(px(10.0))
        .line_height(px(10.0))
        .text_color(ink.opacity(if window.is_window_active() { 0.9 } else { 0.45 }))
        .hover(move |style| style.bg(hover).text_color(on_hover))
        .active(move |style| style.bg(press).text_color(on_hover))
        .child(sign.sign)
}

/// The three buttons, over everything. While something modal covers the page,
/// the rest of the bar still moves the window.
pub fn layer(covered: bool, window: &mut Window, cx: &mut App) -> AnyElement {
    let max = if window.is_maximized() {
        ("\u{e923}", text::RESTORE)
    } else {
        ("\u{e922}", text::MAXIMIZE)
    };
    let signs = [
        Sign {
            id: "window-minimize",
            sign: "\u{e921}",
            label: text::MINIMIZE,
            area: WindowControlArea::Min,
        },
        Sign {
            id: "window-maximize",
            sign: max.0,
            label: max.1,
            area: WindowControlArea::Max,
        },
        Sign {
            id: "window-close",
            sign: "\u{e8bb}",
            label: text::CLOSE,
            area: WindowControlArea::Close,
        },
    ];
    let covered = covered || window.has_active_dialog(cx);
    let buttons = signs.each_ref().map(|sign| button(sign, window, cx));
    let bar = h_flex()
        .absolute()
        .top_0()
        .right_0()
        .h(px(BAR))
        .when(covered, |this| {
            this.left_0().child(
                div()
                    .id("window-drag")
                    .window_control_area(WindowControlArea::Drag)
                    .occlude()
                    .flex_1()
                    .h_full(),
            )
        })
        .children(buttons);
    deferred(bar).with_priority(ON_TOP).into_any_element()
}
