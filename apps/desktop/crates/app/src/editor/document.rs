//! The Document tab: a download, a copy as JSON, and an import.

use std::path::Path;

use gpui::{
    AnyElement, AppContext as _, ClipboardItem, Context, Entity, ExternalPaths, FontWeight,
    InteractiveElement as _, IntoElement, ParentElement as _, PathPromptOptions, Styled as _,
    Window, div, prelude::FluentBuilder as _, px,
};
use gpui_component::{
    ActiveTheme as _, WindowExt as _,
    dialog::DialogFooter,
    h_flex,
    input::InputState,
    input::{Textarea, TextareaState},
    notification::Notification,
    v_flex,
};
use lanjut_core::edit::replace_content;
use lanjut_core::interchange::to_json;
use lanjut_core::model::Resume;

use super::panel::block_head;
use super::{Editor, EditorEvent};
use crate::copy::editor::document as text;
use crate::copy::{self, download};
use crate::files::{self, Format};
use crate::ui::{self, Look};
use crate::{icons, theme};

const FORMATS: [Format; 2] = [Format::Pdf, Format::Text];

pub struct DocumentTab {
    format: usize,
    name: Entity<InputState>,
    /// What an import read, while the person chooses where it goes.
    pending: Option<Resume>,
}

fn is_blank(resume: &Resume) -> bool {
    lanjut_core::export_text::to_text(resume).trim().is_empty()
}

impl Editor {
    fn form(&mut self, window: &mut Window, cx: &mut Context<Self>) -> &mut DocumentTab {
        let title = self.session.resume().title.clone();
        self.document.get_or_insert_with(|| DocumentTab {
            format: 0,
            name: cx.new(|cx| {
                InputState::new(window, cx)
                    .placeholder(download::PLACEHOLDER)
                    .default_value(title)
            }),
            pending: None,
        })
    }

    pub fn take_import(
        &mut self,
        read: Result<Resume, String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match read {
            Err(problem) => files::failed(copy::import::FAILED, problem, window, cx),
            // A blank résumé has nothing to lose.
            Ok(imported) if is_blank(self.resume()) => {
                self.change(window, cx, |resume| replace_content(resume, &imported));
            }
            Ok(imported) => {
                self.form(window, cx).pending = Some(imported);
                cx.notify();
            }
        }
    }

    fn import_path(&mut self, path: &Path, window: &mut Window, cx: &mut Context<Self>) {
        // A new résumé takes the name of the file, not the one inside it.
        let read = files::read_resume(path).map(|mut resume| {
            resume.title = files::title_of(path);
            resume
        });
        self.take_import(read, window, cx);
    }

    fn browse(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let answer = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: None,
        });
        let id = self.resume().id.clone();
        cx.spawn_in(window, async move |this, cx| {
            let Ok(Ok(Some(paths))) = answer.await else {
                return;
            };
            this.update_in(cx, |this, window, cx| {
                if let Some(path) = paths.first()
                    && this.resume().id == id
                {
                    this.import_path(path, window, cx);
                }
            })
            .ok();
        })
        .detach();
    }

    pub fn ask_paste(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let state = cx.new(|cx| TextareaState::new(window, cx).rows(12));
        state.update(cx, |state, cx| state.focus(window, cx));
        let editor = cx.entity();
        window.open_dialog(cx, move |dialog, _, cx| {
            let (input, editor) = (state.clone(), editor.clone());
            dialog
                .w(px(512.0))
                .bg(theme::card(cx))
                .title(text::PASTE)
                .child(Textarea::new(&state).h(px(288.0)))
                .footer(
                    DialogFooter::new()
                        .child(
                            ui::plain("cancel", Look::Outline, copy::create::CANCEL, cx)
                                .on_click(|_, window, cx| window.close_dialog(cx)),
                        )
                        .child(
                            ui::plain("import", Look::Primary, text::IMPORT, cx).on_click(
                                move |_, window, cx| {
                                    let read = files::parse(&input.read(cx).value(), text::PASTED);
                                    if read.is_ok() {
                                        window.close_dialog(cx);
                                    }
                                    editor.update(cx, |this, cx| {
                                        this.take_import(read, window, cx);
                                    });
                                },
                            ),
                        ),
                )
        });
    }

    fn formats(chosen: usize, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let line = cx.theme().input;
        h_flex()
            .w_full()
            .h(px(36.0))
            .rounded(px(ui::RADIUS_MD))
            .border_1()
            .border_color(line)
            .overflow_hidden()
            .children(FORMATS.into_iter().enumerate().map(|(index, format)| {
                let on = index == chosen;
                ui::plain(("format", index), Look::Ghost, format.label(), cx)
                    .flex_1()
                    .h_full()
                    .rounded_none()
                    // The row does not clip to its corners, so its ends round too.
                    .when(index == 0, |this| this.rounded_l(px(ui::RADIUS_MD - 1.0)))
                    .when(index + 1 == FORMATS.len(), |this| {
                        this.rounded_r(px(ui::RADIUS_MD - 1.0))
                    })
                    .toggled(on)
                    .when(index > 0, |this| this.border_l_1().border_color(line))
                    .when(on, |this| this.bg(cx.theme().muted))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.form(window, cx).format = index;
                        cx.notify();
                    }))
            }))
    }

    fn download_block(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let form = self.form(window, cx);
        let (chosen, name) = (form.format, form.name.clone());
        let format = FORMATS[chosen];
        v_flex()
            .w_full()
            .gap(px(12.0))
            .child(ui::form_field(
                download::FORMAT,
                v_flex()
                    .gap(px(12.0))
                    .child(Self::formats(chosen, cx))
                    .child(ui::hint(format.hint(), cx)),
            ))
            .child(ui::form_field(
                download::NAME,
                ui::field(&name, download::NAME, cx).suffix(ui::muted(
                    format!(".{}", format.extension()),
                    14.0,
                    cx,
                )),
            ))
            .child(
                ui::labeled(
                    "download",
                    Look::Primary,
                    "download-simple",
                    download::submit(format.label()),
                    cx,
                )
                .w_full()
                .on_click(cx.listener(move |this, _, window, cx| {
                    let typed = name.read(cx).value().trim().to_owned();
                    let resume = this.resume().clone();
                    let name = if typed.is_empty() {
                        resume.title.clone()
                    } else {
                        typed
                    };
                    files::export(resume, &name, format, window, cx);
                })),
            )
            .into_any_element()
    }

    fn backup_block(cx: &mut Context<Self>) -> AnyElement {
        h_flex()
            .w_full()
            .gap(px(8.0))
            .child(
                ui::labeled("copy-json", Look::Outline, "copy", text::COPY, cx)
                    .flex_1()
                    .on_click(cx.listener(|this, _, window, cx| {
                        let json = to_json(this.resume());
                        cx.write_to_clipboard(ClipboardItem::new_string(json));
                        window.push_notification(Notification::success(text::COPIED), cx);
                    })),
            )
            .child(
                ui::labeled(
                    "download-json",
                    Look::Outline,
                    "download-simple",
                    text::DOWNLOAD,
                    cx,
                )
                .flex_1()
                .on_click(cx.listener(|this, _, window, cx| {
                    let resume = this.resume().clone();
                    let name = resume.title.clone();
                    files::export(resume, &name, Format::Json, window, cx);
                })),
            )
            .into_any_element()
    }

    fn drop_zone(cx: &mut Context<Self>) -> impl IntoElement + use<> {
        ui::button("browse", Look::Ghost, cx)
            .w_full()
            .h(px(146.0))
            .rounded(px(ui::RADIUS_XL))
            .border_1()
            .border_dashed()
            .border_color(cx.theme().border)
            .accessibility_label(text::DROP)
            .child(
                v_flex()
                    .items_center()
                    .gap(px(8.0))
                    .child(
                        icons::icon("upload-simple")
                            .size(px(24.0))
                            .text_color(cx.theme().muted_foreground),
                    )
                    .child(
                        ui::label(text::DROP)
                            .w(px(200.0))
                            .text_center()
                            .whitespace_normal(),
                    )
                    .child(ui::muted(text::DROP_HINT, 12.0, cx).font_weight(FontWeight::NORMAL)),
            )
            .on_click(cx.listener(|this, _, window, cx| this.browse(window, cx)))
    }

    fn replace_prompt(cx: &mut Context<Self>) -> impl IntoElement + use<> {
        v_flex()
            .w_full()
            .gap(px(8.0))
            .p(px(12.0))
            .rounded(px(ui::RADIUS_XL))
            .border_1()
            .border_color(cx.theme().border)
            .child(
                div()
                    .text_size(px(14.0))
                    .line_height(px(20.0))
                    .child(text::REPLACE_PROMPT),
            )
            .child(
                h_flex()
                    .gap(px(8.0))
                    .child(
                        ui::plain("replace", Look::Outline, text::REPLACE, cx)
                            .flex_1()
                            .on_click(cx.listener(|this, _, window, cx| {
                                if let Some(imported) = this.form(window, cx).pending.take() {
                                    this.change(window, cx, |resume| {
                                        replace_content(resume, &imported)
                                    });
                                    cx.notify();
                                }
                            })),
                    )
                    .child(
                        ui::plain("create-new", Look::Primary, text::CREATE_NEW, cx)
                            .flex_1()
                            .on_click(cx.listener(|this, _, window, cx| {
                                if let Some(mut imported) = this.form(window, cx).pending.take() {
                                    // It looks like the résumé that is open.
                                    let look = this.resume().template_id.clone();
                                    imported.template_id = look;
                                    imported.language = copy::LANGUAGE.into();
                                    cx.emit(EditorEvent::Import(Box::new(imported)));
                                    cx.notify();
                                }
                            })),
                    ),
            )
    }

    fn import_block(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let pending = self.form(window, cx).pending.is_some();
        let line = || div().flex_1().h(px(1.0)).bg(cx.theme().border);
        let or = h_flex()
            .w_full()
            .gap(px(12.0))
            .child(line())
            .child(ui::muted(text::OR, 12.0, cx))
            .child(line());
        v_flex()
            .id("import")
            .w_full()
            .gap(px(12.0))
            .on_drop(cx.listener(|this, paths: &ExternalPaths, window, cx| {
                if let Some(path) = paths.paths().first() {
                    this.import_path(path, window, cx);
                }
            }))
            .child(Self::drop_zone(cx))
            .when(pending, |this| this.child(Self::replace_prompt(cx)))
            .child(or)
            .child(
                ui::labeled("paste", Look::Outline, "clipboard-text", text::PASTE, cx)
                    .w_full()
                    .on_click(cx.listener(|this, _, window, cx| this.ask_paste(window, cx))),
            )
            .into_any_element()
    }

    pub(super) fn document_tab(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let blocks = [
            (
                ("download-simple", text::DOWNLOAD, text::DOWNLOAD_HINT),
                self.download_block(window, cx),
            ),
            (
                ("floppy-disk-back", text::BACKUP, text::BACKUP_HINT),
                Self::backup_block(cx),
            ),
            (
                ("tray-arrow-up", text::IMPORT, text::IMPORT_HINT),
                self.import_block(window, cx),
            ),
        ];
        let line = cx.theme().border;
        v_flex()
            .w_full()
            .px(px(16.0))
            .children(blocks.into_iter().enumerate().map(|(index, (head, body))| {
                v_flex()
                    .w_full()
                    .py(px(20.0))
                    .gap(px(16.0))
                    .when(index > 0, |this| this.border_t_1().border_color(line))
                    .child(block_head(head.0, head.1, head.2, None, cx))
                    .child(body)
            }))
    }
}
