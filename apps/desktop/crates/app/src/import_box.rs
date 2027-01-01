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

/// Where to drop a file. It grows with the lines of its text.
pub fn drop_zone(browse: Click, cx: &App) -> impl IntoElement + use<> {
    let zone = ui::button("browse", Look::Ghost, cx)
        .takes_focus()
        .steady()
        .over(cx.theme().muted.opacity(0.4))
        .w_full()
        .h_auto()
        .p(px(0.0))
        .rounded(px(ui::RADIUS_XL))
        .accessibility_label(text::DROP)
        .child(
            v_flex()
                .w_full()
                .p(px(25.0))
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
                .child(
                    ui::balanced(text::DROP_HINT, 12.0, cx)
                        .w_full()
                        .font_weight(FontWeight::NORMAL),
                ),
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

/// The places where a line can break: after a word, and between two Chinese
/// characters, but never before a mark such as a comma.
fn parts(text: &str) -> Vec<String> {
    let mut parts: Vec<String> = vec![String::new()];
    let mut before = ' ';
    for now in format!("{text} ").chars() {
        let is_wide = |sign: char| ('\u{2e80}'..='\u{ffef}').contains(&sign);
        let is_mark = "，。、；：！？）》」』”’".contains(now);
        let breaks = before == ' ' || (is_wide(before) || is_wide(now)) && !is_mark && now != ' ';
        if breaks && parts.last().is_some_and(|part| !part.is_empty()) {
            parts.push(String::new());
        }
        if let Some(part) = parts.last_mut() {
            // A space at the end of a part would take no room.
            part.push(if now == ' ' { '\u{a0}' } else { now });
        }
        before = now;
    }
    parts
}

/// Says that an import can miss something, with a way to report it.
pub fn disclaimer(report: Click, cx: &App) -> impl IntoElement + use<> {
    let words = parts(text::DISCLAIMER.text())
        .into_iter()
        .map(|part| ui::muted(part, 12.0, cx).line_height(px(16.0)));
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
                        .takes_focus()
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

#[cfg(test)]
mod tests {
    use super::parts;

    #[test]
    fn a_line_breaks_after_words_and_between_chinese_characters() {
        assert_eq!(
            parts("Import a file"),
            ["Import\u{a0}", "a\u{a0}", "file\u{a0}"]
        );
        assert_eq!(
            parts("导入，PDF 文件。"),
            ["导", "入，", "PDF\u{a0}", "文", "件。\u{a0}"]
        );
    }
}
