//! The dialog that imports a résumé from pasted text. It says what is wrong
//! while the person types.

use gpui::{
    AppContext as _, Context, Entity, IntoElement, ParentElement as _, Render, SharedString,
    Styled as _, Subscription, WeakEntity, Window, div, prelude::FluentBuilder as _, px,
};
use gpui_component::{
    ActiveTheme as _, Disableable as _, WindowExt as _, h_flex,
    input::{InputEvent, Textarea, TextareaState},
    notification::Notification,
    v_flex,
};
use lanjut_core::import::Imported;
use lanjut_core::interchange::ReadError;
use lanjut_core::model::Resume;
use lanjut_core::yaml::{from_text, is_json};

use super::Editor;
use super::document::is_blank;
use crate::copy::editor::document as text;
use crate::copy::export;
use crate::ui::{self, Look};
use crate::{icons, theme};

const SHOWN: usize = 3;

pub struct PasteForm {
    editor: WeakEntity<Editor>,
    input: Entity<TextareaState>,
    /// What the text holds, or nothing for no text.
    read: Option<Result<Resume, ReadError>>,
    /// The open résumé has nothing to lose, so the paste fills it.
    blank: bool,
    _typing: Subscription,
}

impl PasteForm {
    fn new(
        editor: WeakEntity<Editor>,
        blank: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let input = cx.new(|cx| {
            TextareaState::new(window, cx)
                .rows(12)
                .placeholder(text::PASTE_HERE)
        });
        input.update(cx, |input, cx| input.focus(window, cx));
        Self {
            editor,
            blank,
            read: None,
            _typing: cx.subscribe(&input, |this, _, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    this.check(cx);
                }
            }),
            input,
        }
    }

    fn is_frozen(&self, cx: &Context<Self>) -> bool {
        let editor = self.editor.upgrade();
        editor.is_none_or(|editor| editor.read(cx).is_frozen())
    }

    fn check(&mut self, cx: &mut Context<Self>) {
        let value = self.input.read(cx).value();
        self.read = (!value.trim().is_empty()).then(|| from_text(&value, &text::PASTED));
        cx.notify();
    }

    fn import(&mut self, replaces: bool, window: &mut Window, cx: &mut Context<Self>) {
        // The text stays in the dialog while another window edits the résumé.
        if replaces && self.is_frozen(cx) {
            return;
        }
        let Some(Ok(resume)) = self.read.take() else {
            return;
        };
        let imported = Imported {
            resume,
            leftovers: Vec::new(),
        };
        window.close_dialog(cx);
        self.editor
            .update(cx, |editor, cx| {
                if replaces {
                    editor.replace_with(imported, window, cx);
                    window.push_notification(Notification::success(text::IMPORTED), cx);
                } else {
                    editor.create_from(imported, cx);
                }
            })
            .ok();
    }

    fn status(&self, cx: &Context<Self>) -> Option<impl IntoElement + use<>> {
        let value = self.input.read(cx).value();
        let format = if is_json(&value) {
            export::JSON
        } else {
            export::YAML
        };
        let (title, lines): (SharedString, Vec<String>) = match self.read.as_ref()? {
            Ok(_) => {
                return Some(
                    h_flex()
                        .gap(px(8.0))
                        .child(
                            ui::label(format)
                                .px(px(8.0))
                                .rounded_full()
                                .text_size(px(12.0))
                                .bg(cx.theme().muted),
                        )
                        .child(
                            icons::icon("check-circle-fill")
                                .size(px(16.0))
                                .text_color(cx.theme().link),
                        )
                        .child(ui::muted(text::PASTE_READY, 14.0, cx)),
                );
            }
            Err(ReadError::Syntax(why)) => (
                text::paste_syntax(&format).into(),
                vec![why.lines().next().unwrap_or("").into()],
            ),
            Err(ReadError::Schema(issues)) => {
                let shown = issues.iter().take(SHOWN);
                let mut lines: Vec<_> = shown
                    .map(|issue| format!("{}: {}", issue.path, issue.message))
                    .collect();
                if issues.len() > SHOWN {
                    lines.push(text::more_problems(issues.len() - SHOWN));
                }
                (text::PASTE_SCHEMA.into(), lines)
            }
        };
        Some(
            h_flex().child(
                v_flex()
                    .w_full()
                    .p(px(12.0))
                    .gap(px(2.0))
                    .rounded(px(ui::RADIUS_MD))
                    .border_1()
                    .border_color(cx.theme().danger.opacity(0.4))
                    .child(ui::error(title, cx))
                    .children(lines.into_iter().map(|line| {
                        div()
                            .text_size(px(12.0))
                            .whitespace_normal()
                            .child(ui::error(line, cx).text_size(px(12.0)))
                    })),
            ),
        )
    }
}

impl Render for PasteForm {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let waits = !matches!(self.read, Some(Ok(_)));
        let frozen = self.is_frozen(cx);
        let button = |id, look, label, replaces, cx: &mut Context<Self>| {
            ui::plain(id, look, label, cx)
                .disabled(waits || (replaces && frozen))
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.import(replaces, window, cx);
                }))
        };
        let buttons = h_flex().justify_end().gap(px(8.0)).map(|this| {
            if self.blank {
                return this.child(button(
                    "import",
                    Look::Primary,
                    text::PASTE_IMPORT,
                    true,
                    cx,
                ));
            }
            this.child(button(
                "replace",
                Look::Outline,
                text::PASTE_REPLACE,
                true,
                cx,
            ))
            .child(button(
                "create",
                Look::Primary,
                text::PASTE_CREATE,
                false,
                cx,
            ))
        });
        v_flex()
            .gap(px(12.0))
            .child(ui::muted(text::PASTE_HINT, 14.0, cx))
            .child(
                Textarea::new(&self.input)
                    .aria_label(text::PASTE_LABEL)
                    .h(px(288.0)),
            )
            .children(self.status(cx))
            .child(buttons)
    }
}

impl Editor {
    pub fn ask_paste(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Entity<TextareaState> {
        let blank = is_blank(self.resume());
        let editor = cx.weak_entity();
        let form = cx.new(|cx| PasteForm::new(editor, blank, window, cx));
        let input = form.read(cx).input.clone();
        window.open_dialog(cx, move |dialog, _, cx| {
            dialog
                .w(px(672.0))
                .bg(theme::card(cx))
                .title(text::PASTE)
                // Enter would close it, and the pasted text would go.
                .on_ok(|_, _, _| false)
                .child(form.clone())
        });
        input
    }
}
