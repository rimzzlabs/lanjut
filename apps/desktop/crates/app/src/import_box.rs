//! What an import shows in the create sheet and in the Document tab: the place
//! to drop a file, the file that is read, and the note about what can go wrong.

use gpui::{
    App, ClickEvent, FontWeight, IntoElement, ParentElement as _, SharedString, Styled as _,
    Window, div, prelude::FluentBuilder as _, px,
};
use gpui_component::{ActiveTheme as _, h_flex, spinner::Spinner, v_flex};

use crate::balance::Balanced;
use crate::copy::import as text;
use crate::dashes::dashes;
use crate::icons;
use crate::ui::{self, Look};

pub type Click = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// Where to drop a file. In a narrow place the text takes two lines.
pub fn drop_zone(narrow: bool, browse: Click, cx: &App) -> impl IntoElement + use<> {
    let zone = ui::button("browse", Look::Ghost, cx)
        .steady()
        .over(cx.theme().muted.opacity(0.4))
        .w_full()
        .h(px(if narrow { 146.0 } else { 126.0 }))
        .rounded(px(ui::RADIUS_XL))
        .accessibility_label(text::DROP)
        .child(
            v_flex()
                .w_full()
                .px(px(14.0))
                .items_center()
                .text_center()
                .gap(px(8.0))
                .child(
                    icons::icon("upload-simple")
                        .size(px(24.0))
                        .text_color(cx.theme().muted_foreground),
                )
                .child(
                    div()
                        .w_full()
                        .text_size(px(14.0))
                        .line_height(px(20.0))
                        .child(Balanced(SharedString::from(text::DROP))),
                )
                .child(ui::muted(text::DROP_HINT, 12.0, cx).font_weight(FontWeight::NORMAL)),
        )
        .on_click(browse);
    div()
        .relative()
        .w_full()
        .child(zone)
        .child(dashes(ui::RADIUS_XL, 1.0, cx.theme().border))
}

/// The file in place of the drop zone. It can go once it is read.
pub fn file(name: String, is_reading: bool, remove: Click, cx: &App) -> impl IntoElement + use<> {
    h_flex()
        .w_full()
        .gap(px(12.0))
        .p(px(12.0))
        .rounded(px(ui::RADIUS_XL))
        .border_1()
        .border_color(cx.theme().border)
        .bg(cx.theme().muted.opacity(0.4))
        .map(|this| {
            if is_reading {
                this.child(Spinner::new().color(cx.theme().muted_foreground))
            } else {
                this.child(ui::quiet_icon("file-text", cx).size(px(20.0)))
            }
        })
        .child(
            v_flex()
                .flex_1()
                .min_w_0()
                .child(ui::label(name).truncate())
                .child(ui::muted(
                    if is_reading {
                        text::READING
                    } else {
                        text::READY
                    },
                    12.0,
                    cx,
                )),
        )
        .when(!is_reading, |this| {
            this.child(ui::icon_button("remove-file", "x", text::REMOVE, 32.0, cx).on_click(remove))
        })
}

/// Says that an import can miss something, with a way to report it.
pub fn disclaimer(report: Click, cx: &App) -> impl IntoElement + use<> {
    let words = text::DISCLAIMER
        .split(' ')
        .map(|word| ui::muted(format!("{word}\u{a0}"), 12.0, cx).line_height(px(16.0)));
    h_flex()
        .w_full()
        .items_start()
        .gap(px(10.0))
        .px(px(16.0))
        .py(px(12.0))
        .rounded(px(ui::RADIUS_LG))
        .border_1()
        .border_color(cx.theme().border)
        .child(ui::plain_icon("info", cx).mt(px(1.0)))
        .child(
            div().flex_1().min_w_0().child(
                h_flex().flex_wrap().children(words).child(
                    ui::button("report-import", Look::Link, cx)
                        .px(px(0.0))
                        .h(px(20.0))
                        .accessibility_label(text::REPORT)
                        .child(
                            div()
                                .text_size(px(12.0))
                                .line_height(px(20.0))
                                .child(text::REPORT),
                        )
                        .on_click(report),
                ),
            ),
        )
}
