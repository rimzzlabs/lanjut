//! The text that an import could not place: a button over the panel, and a
//! dialog to copy it from.

use gpui::{
    ClipboardItem, Context, InteractiveElement as _, IntoElement, ParentElement as _,
    StatefulInteractiveElement as _, Styled as _, Window, div, px,
};
use gpui_component::{
    ActiveTheme as _, WindowExt as _, h_flex, notification::Notification, v_flex,
};

use super::Editor;
use crate::copy::editor::leftovers as text;
use crate::ui::{self, Look};
use crate::{files, theme};

/// The text for one résumé, by its id.
#[derive(Default)]
pub struct Leftovers {
    of: String,
    items: Vec<String>,
}

impl Editor {
    /// What is left of the last import into the open résumé.
    pub fn leftovers(&mut self) -> &[String] {
        let id = &self.session.resume().id;
        if self.leftovers.of != *id {
            self.leftovers = Leftovers {
                of: id.clone(),
                items: self.store.leftovers(id),
            };
        }
        &self.leftovers.items
    }

    pub(super) fn keep_leftovers(
        &mut self,
        items: Vec<String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let of = self.session.resume().id.clone();
        if let Err(error) = self.store.save_leftovers(&of, &items) {
            files::failed(text::NOT_KEPT, error.to_string(), window, cx);
        }
        self.leftovers = Leftovers { of, items };
        cx.notify();
    }

    pub fn dismiss_leftovers(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.keep_leftovers(Vec::new(), window, cx);
    }

    pub(super) fn leftovers_bar(
        &mut self,
        cx: &mut Context<Self>,
    ) -> Option<impl IntoElement + use<>> {
        let count = self.leftovers().len();
        (count > 0).then(|| {
            div()
                .w_full()
                .px(px(16.0))
                .py(px(12.0))
                .border_b_1()
                .border_color(cx.theme().border)
                .child(
                    ui::labeled("leftovers", Look::Outline, "tray", text::button(count), cx)
                        .w_full()
                        .h(px(32.0))
                        .justify_start()
                        .text_color(cx.theme().muted_foreground)
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.show_leftovers(window, cx);
                        })),
                )
        })
    }

    pub fn show_leftovers(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let items = self.leftovers().to_vec();
        let editor = cx.weak_entity();
        window.open_dialog(cx, move |dialog, _, cx| {
            let line = cx.theme().border;
            let rows: Vec<_> = items
                .iter()
                .cloned()
                .enumerate()
                .map(|(index, item)| {
                    let copied = item.clone();
                    h_flex()
                        .items_start()
                        .gap(px(8.0))
                        .p(px(10.0))
                        .rounded(px(ui::RADIUS_LG))
                        .border_1()
                        .border_color(line)
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .text_size(px(14.0))
                                .line_height(px(20.0))
                                .whitespace_normal()
                                .child(item),
                        )
                        .child(
                            ui::icon_button(
                                ("copy-leftover", index),
                                "clipboard-text",
                                text::COPY,
                                24.0,
                                cx,
                            )
                            .on_click(move |_, window, cx| {
                                cx.write_to_clipboard(ClipboardItem::new_string(copied.clone()));
                                window.push_notification(Notification::success(text::COPIED), cx);
                            }),
                        )
                })
                .collect();
            let editor = editor.clone();
            dialog
                .w(px(512.0))
                .bg(theme::card(cx))
                .title(text::TITLE)
                .child(
                    v_flex()
                        .gap(px(16.0))
                        .child(ui::muted(text::DESCRIPTION, 14.0, cx))
                        .child(
                            div()
                                .id("leftover-list")
                                .max_h(px(320.0))
                                .overflow_y_scroll()
                                .child(v_flex().gap(px(8.0)).children(rows)),
                        ),
                )
                .footer(
                    h_flex()
                        .justify_end()
                        .gap(px(8.0))
                        .child(
                            ui::plain("close-leftovers", Look::Outline, text::CLOSE, cx)
                                .on_click(|_, window, cx| window.close_dialog(cx)),
                        )
                        .child(
                            ui::plain("dismiss-leftovers", Look::Danger, text::DISMISS, cx)
                                .on_click(move |_, window, cx| {
                                    editor
                                        .update(cx, |editor, cx| {
                                            editor.dismiss_leftovers(window, cx);
                                        })
                                        .ok();
                                    window.close_dialog(cx);
                                }),
                        ),
                )
        });
    }
}
