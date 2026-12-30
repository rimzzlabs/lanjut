//! The Document tab: a download, a copy as JSON, and an import.

use std::path::Path;

use gpui::{
    AnyElement, AppContext as _, ClipboardItem, Context, Entity, ExternalPaths, FontWeight,
    InteractiveElement as _, IntoElement, ParentElement as _, PathPromptOptions, Styled as _,
    Subscription, Window, div, prelude::FluentBuilder as _, px,
};
use gpui_component::{
    ActiveTheme as _, Disableable as _, WindowExt as _, h_flex,
    input::{InputEvent, InputState},
    notification::Notification,
    v_flex,
};
use lanjut_core::edit::replace_content;
use lanjut_core::model::Resume;

use super::panel::block_head;
use super::{Editor, EditorEvent};
use crate::copy::editor::document as text;
use crate::copy::{self, download};
use crate::files::{self, Format};
use crate::icons;
use crate::ui::{self, Look};

const FORMATS: [Format; 3] = [Format::Pdf, Format::Docx, Format::Text];
const BACKUPS: [Format; 2] = [Format::Json, Format::Yaml];

pub struct DocumentTab {
    format: usize,
    name: Entity<InputState>,
    /// What the Backup part copies and downloads.
    backup: usize,
    /// The file that an import read and its name, while the person chooses
    /// where it goes.
    pending: Option<(String, Resume)>,
    problem: Option<String>,
    _typing: Subscription,
}

pub(super) fn is_blank(resume: &Resume) -> bool {
    lanjut_core::export_text::to_text(resume).trim().is_empty()
}

impl Editor {
    fn form(&mut self, window: &mut Window, cx: &mut Context<Self>) -> &mut DocumentTab {
        let title = self.session.resume().title.clone();
        self.document.get_or_insert_with(|| {
            let name = cx.new(|cx| {
                InputState::new(window, cx)
                    .placeholder(download::PLACEHOLDER)
                    .default_value(title)
            });
            DocumentTab {
                format: 0,
                _typing: cx.subscribe(&name, |_, _, _: &InputEvent, cx| cx.notify()),
                name,
                backup: 0,
                pending: None,
                problem: None,
            }
        })
    }

    /// Puts the words of an import in the open résumé.
    pub fn replace_with(&mut self, imported: &Resume, window: &mut Window, cx: &mut Context<Self>) {
        self.change(window, cx, |resume| replace_content(resume, imported));
    }

    /// Makes a new résumé of an import. It looks like the one that is open.
    pub fn create_from(&mut self, mut imported: Resume, cx: &mut Context<Self>) {
        let look = self.resume().template_id.clone();
        imported.template_id = look;
        imported.language = copy::LANGUAGE.into();
        cx.emit(EditorEvent::Import(Box::new(imported)));
    }

    pub fn import_path(&mut self, path: &Path, window: &mut Window, cx: &mut Context<Self>) {
        let read = files::read_resume(path);
        let blank = is_blank(self.resume());
        let form = self.form(window, cx);
        (form.pending, form.problem) = (None, None);
        cx.notify();
        match read {
            Err(problem) => form.problem = Some(problem),
            // A blank résumé has nothing to lose.
            Ok(imported) if blank => self.replace_with(&imported, window, cx),
            Ok(imported) => {
                let name = path.file_name().unwrap_or_default().to_string_lossy();
                form.pending = Some((name.into(), imported));
            }
        }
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
        let empty = name.read(cx).value().trim().is_empty();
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
                // It waits for a name.
                .disabled(empty)
                .on_click(cx.listener(move |this, _, window, cx| {
                    let name = name.read(cx).value().trim().to_owned();
                    let resume = this.resume().clone();
                    files::export(resume, &name, format, window, cx);
                })),
            )
            .into_any_element()
    }

    fn backup_block(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let chosen = self.form(window, cx).backup;
        let format = BACKUPS[chosen];
        let editor = cx.entity();
        let buttons = h_flex()
            .w_full()
            .gap(px(8.0))
            .child(
                ui::labeled("copy-backup", Look::Outline, "copy", text::COPY, cx)
                    .flex_1()
                    .on_click(cx.listener(move |this, _, window, cx| {
                        let written = format.bytes(this.resume()).ok();
                        let Some(words) = written.and_then(|bytes| String::from_utf8(bytes).ok())
                        else {
                            return;
                        };
                        cx.write_to_clipboard(ClipboardItem::new_string(words));
                        window.push_notification(Notification::success(text::COPIED), cx);
                    })),
            )
            .child(
                ui::labeled(
                    "download-backup",
                    Look::Outline,
                    "download-simple",
                    text::DOWNLOAD,
                    cx,
                )
                .flex_1()
                .on_click(cx.listener(move |this, _, window, cx| {
                    let resume = this.resume().clone();
                    let name = resume.title.clone();
                    files::export(resume, &name, format, window, cx);
                })),
            );
        v_flex()
            .w_full()
            .gap(px(12.0))
            .child(ui::segmented(
                "backup-format",
                &BACKUPS.map(Format::label),
                chosen,
                move |index, window, cx| {
                    editor.update(cx, |this, cx| {
                        this.form(window, cx).backup = index;
                        cx.notify();
                    });
                },
                cx,
            ))
            .child(buttons)
            .into_any_element()
    }

    /// The file that waits for the choice, in place of the drop zone.
    fn read_file(name: String, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        h_flex()
            .w_full()
            .gap(px(12.0))
            .p(px(12.0))
            .rounded(px(ui::RADIUS_XL))
            .border_1()
            .border_color(cx.theme().border)
            .bg(cx.theme().muted.opacity(0.4))
            .child(ui::quiet_icon("file-text", cx).size(px(20.0)))
            .child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .child(ui::label(name).truncate())
                    .child(ui::muted(copy::import::READY, 12.0, cx)),
            )
            .child(
                ui::icon_button("remove-file", "x", copy::import::REMOVE, 32.0, cx).on_click(
                    cx.listener(|this, _, window, cx| {
                        this.form(window, cx).pending = None;
                        cx.notify();
                    }),
                ),
            )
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
                                let pending = this.form(window, cx).pending.take();
                                if let Some((_, imported)) = pending {
                                    this.replace_with(&imported, window, cx);
                                }
                            })),
                    )
                    .child(
                        ui::plain("create-new", Look::Primary, text::CREATE_NEW, cx)
                            .flex_1()
                            .on_click(cx.listener(|this, _, window, cx| {
                                let pending = this.form(window, cx).pending.take();
                                if let Some((name, mut imported)) = pending {
                                    imported.title = files::title_of(Path::new(&name));
                                    this.create_from(imported, cx);
                                }
                            })),
                    ),
            )
    }

    fn import_block(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let form = self.form(window, cx);
        let pending = form.pending.as_ref().map(|(name, _)| name.clone());
        let problem = form.problem.clone();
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
            .map(|this| match pending {
                Some(name) => this
                    .child(Self::read_file(name, cx))
                    .child(Self::replace_prompt(cx)),
                None => this
                    .child(Self::drop_zone(cx))
                    .children(problem.map(|problem| ui::error(problem, cx))),
            })
            .child(or)
            .child(
                ui::labeled("paste", Look::Outline, "clipboard-text", text::PASTE, cx)
                    .w_full()
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.ask_paste(window, cx);
                    })),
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
                self.backup_block(window, cx),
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
