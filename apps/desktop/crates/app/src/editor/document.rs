//! The Document tab: a download, a copy as JSON, and an import.

use std::path::Path;

use gpui::{
    AnyElement, AppContext as _, ClipboardItem, Context, Entity, ExternalPaths,
    InteractiveElement as _, IntoElement, ParentElement as _, PathPromptOptions, Styled as _,
    Subscription, Task, Window, div, prelude::FluentBuilder as _, px,
};
use gpui_component::{
    ActiveTheme as _, Disableable as _, WindowExt as _, h_flex,
    input::{InputEvent, InputState},
    notification::Notification,
    v_flex,
};
use lanjut_core::edit::replace_content;
use lanjut_core::import::Imported;
use lanjut_core::model::Resume;

use super::panel::block_head;
use super::{Editor, EditorEvent};
use crate::copy::editor::document as text;
use crate::copy::{self, download};
use crate::files::{self, Format};
use crate::import_box;
use crate::ui::{self, Look};
use crate::word::Word;

pub(super) const FORMATS: [Format; 3] = [Format::Pdf, Format::Docx, Format::Text];
const BACKUPS: [Format; 2] = [Format::Json, Format::Yaml];

pub struct DocumentTab {
    format: usize,
    name: Entity<InputState>,
    /// What the Backup part copies and downloads.
    backup: usize,
    /// The file that an import read and its name, while the person chooses
    /// where it goes.
    pending: Option<(String, Imported)>,
    /// The file that is read now.
    reading: Option<(String, Task<()>)>,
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
                _typing: cx.subscribe_in(&name, window, |this, _, event, window, cx| {
                    if matches!(event, InputEvent::PressEnter { .. }) {
                        this.download(window, cx);
                    }
                    cx.notify();
                }),
                name,
                backup: 0,
                pending: None,
                reading: None,
                problem: None,
            }
        })
    }

    /// Puts the words of an import in the open résumé. Call it only while the
    /// résumé is not frozen.
    pub fn replace_with(
        &mut self,
        imported: Imported,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Imported { resume, leftovers } = imported;
        self.change(window, cx, |open| replace_content(open, &resume));
        self.keep_leftovers(leftovers, window, cx);
    }

    /// Replaces the words with the file that waits for the choice.
    pub fn create_pending(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some((name, mut imported)) = self.form(window, cx).pending.take() {
            imported.resume.title = files::title_of(Path::new(&name));
            self.create_from(imported, cx);
        }
    }

    pub fn replace_pending(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.is_frozen() {
            return;
        }
        if let Some((_, imported)) = self.form(window, cx).pending.take() {
            self.replace_with(imported, window, cx);
        }
    }

    /// Makes a new résumé of an import. It looks like the one that is open.
    pub fn create_from(&mut self, mut imported: Imported, cx: &mut Context<Self>) {
        let look = self.resume().template_id.clone();
        imported.resume.template_id = look;
        imported.resume.language = copy::language().into();
        cx.emit(EditorEvent::Import(Box::new(imported)));
    }

    /// Reads a file away from the window's thread. Another résumé, or another
    /// form, drops the task, and the result with it.
    pub fn import_path(&mut self, path: &Path, window: &mut Window, cx: &mut Context<Self>) {
        if self.form(window, cx).reading.is_some() {
            return;
        }
        let (name, path) = (files::name_of(path), path.to_owned());
        let task = cx.spawn_in(window, async move |this, cx| {
            let read = cx
                .background_spawn(async move { files::read_resume(&path) })
                .await;
            this.update_in(cx, |this, window, cx| this.imported(read, window, cx))
                .ok();
        });
        let form = self.form(window, cx);
        (form.pending, form.problem) = (None, None);
        form.reading = Some((name, task));
        cx.notify();
    }

    fn imported(
        &mut self,
        read: Result<Imported, String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let fills = is_blank(self.resume()) && !self.is_frozen();
        let form = self.form(window, cx);
        let Some((name, _)) = form.reading.take() else {
            return;
        };
        cx.notify();
        match read {
            Err(problem) => form.problem = Some(problem),
            // A blank résumé has nothing to lose.
            Ok(imported) if fills => self.replace_with(imported, window, cx),
            Ok(imported) => form.pending = Some((name, imported)),
        }
    }

    pub fn is_reading(&self) -> bool {
        self.document
            .as_ref()
            .is_some_and(|form| form.reading.is_some())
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

    /// A row of joined buttons of which one is on, as wide as its place.
    pub(super) fn choices(
        id: &'static str,
        labels: &[Word],
        chosen: usize,
        pick: fn(&mut Self, usize, &mut Context<Self>),
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let count = labels.len();
        let line = cx.theme().input;
        h_flex()
            .w_full()
            .h(px(36.0))
            .rounded(px(ui::RADIUS_MD))
            .border_1()
            .border_color(line)
            .overflow_hidden()
            .children(labels.iter().enumerate().map(|(index, label)| {
                let on = index == chosen;
                ui::plain((id, index), Look::Ghost, *label, cx)
                    .flex_1()
                    .h_full()
                    .rounded_none()
                    // The row does not clip to its corners, so its ends round too.
                    .when(index == 0, |this| this.rounded_l(px(ui::RADIUS_MD - 1.0)))
                    .when(index + 1 == count, |this| {
                        this.rounded_r(px(ui::RADIUS_MD - 1.0))
                    })
                    .toggled(on)
                    .when(index > 0, |this| this.border_l_1().border_color(line))
                    .when(on, |this| this.bg(cx.theme().muted))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        pick(this, index, cx);
                        cx.notify();
                    }))
            }))
    }

    fn download(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let form = self.form(window, cx);
        let (format, name) = (FORMATS[form.format], form.name.clone());
        let name = name.read(cx).value().trim().to_owned();
        // It waits for a name.
        if !name.is_empty() {
            files::export(self.resume().clone(), &name, format, window, cx);
        }
    }

    pub(super) fn download_block(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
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
                    .child(Self::choices(
                        "format",
                        &FORMATS.map(Format::label),
                        chosen,
                        |this, index, _| {
                            if let Some(form) = &mut this.document {
                                form.format = index;
                            }
                        },
                        cx,
                    ))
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
                    download::submit(&format.label()),
                    cx,
                )
                .w_full()
                .disabled(empty)
                .on_click(cx.listener(|this, _, window, cx| this.download(window, cx))),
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
                                this.replace_pending(window, cx);
                            })),
                    )
                    .child(
                        ui::plain("create-new", Look::Primary, text::CREATE_NEW, cx)
                            .flex_1()
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.create_pending(window, cx);
                            })),
                    ),
            )
    }

    fn import_block(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let form = self.form(window, cx);
        let reading = form.reading.as_ref().map(|(name, _)| name.clone());
        let is_reading = reading.is_some();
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
            .map(|this| match reading.or(pending) {
                Some(name) => {
                    let remove = cx.listener(|this, _, window, cx| {
                        this.form(window, cx).pending = None;
                        cx.notify();
                    });
                    this.child(import_box::file(name, is_reading, Box::new(remove), cx))
                        .when(!is_reading, |this| this.child(Self::replace_prompt(cx)))
                }
                None => {
                    let browse = cx.listener(|this, _, window, cx| this.browse(window, cx));
                    this.child(import_box::drop_zone(true, Box::new(browse), cx))
                        .children(problem.map(|problem| ui::error(problem, cx)))
                }
            })
            .child(or)
            .child(
                ui::labeled("paste", Look::Outline, "clipboard-text", text::PASTE, cx)
                    .w_full()
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.ask_paste(window, cx);
                    })),
            )
            .child(import_box::disclaimer(
                Box::new(cx.listener(|_, _, _, cx| cx.emit(EditorEvent::ReportImport))),
                cx,
            ))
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
