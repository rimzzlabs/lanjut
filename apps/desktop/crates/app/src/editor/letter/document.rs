//! The Document tab of a letter: a download of the letter, of its résumé, or of
//! both as two files.

use gpui::{
    AnyElement, App, AppContext as _, Context, Div, Entity, FontWeight, IntoElement as _,
    ParentElement as _, Styled as _, Subscription, Window, div, px,
};
use gpui_component::input::{InputEvent, InputState};
use gpui_component::{Disableable as _, WindowExt as _, dialog::DialogFooter};
use gpui_component::{h_flex, v_flex};
use lanjut_core::docx::letter_to_docx;
use lanjut_core::letter_view::letter_to_text;
use lanjut_core::letter_words::{ResolvedLetter, count_placeholders};
use lanjut_core::model::Resume;
use lanjut_core::pdf::letter_to_pdf;

use super::super::Editor;
use super::super::document::FORMATS;
use super::super::panel::block_head;
use crate::copy::download;
use crate::copy::editor::document as text;
use crate::copy::letter::{self as copy, panel};
use crate::files::{self, Format, Made};
use crate::ui::{self, Look};

const LETTER: usize = 0;
const RESUME: usize = 1;

/// What the person chose in the tab.
#[derive(Default)]
pub struct LetterDownload {
    what: usize,
    format: usize,
    /// The input of the name, and the name that it started with. Another
    /// company gives the letter another name.
    name: Option<(String, Entity<InputState>, Subscription)>,
}

pub fn letter_bytes(
    letter: &ResolvedLetter,
    resume: &Resume,
    format: Format,
) -> Result<Vec<u8>, String> {
    match format {
        Format::Pdf => letter_to_pdf(letter, resume),
        Format::Docx => letter_to_docx(letter, resume),
        Format::Text => Ok(letter_to_text(letter, resume).into_bytes()),
        Format::Json | Format::Yaml => Err("a letter has no such format".into()),
    }
}

/// Asks before a letter goes out with a placeholder that nobody filled in.
fn ask(
    count: usize,
    go: impl Fn(&mut Window, &mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) {
    let go = std::rc::Rc::new(go);
    window.open_dialog(cx, move |dialog, _, cx| {
        let go = go.clone();
        ui::dialog(dialog, cx)
            .w(px(512.0))
            .p(px(24.0))
            .title(
                div()
                    .text_size(px(18.0))
                    .line_height(px(28.0))
                    .font_weight(FontWeight::MEDIUM)
                    .child(copy::placeholders::title(count)),
            )
            .close_button(false)
            .overlay_closable(false)
            .child(ui::muted(copy::placeholders::BODY, 14.0, cx))
            .footer(
                DialogFooter::new()
                    .child(
                        ui::plain("back", Look::Outline, copy::placeholders::BACK, cx)
                            .on_click(|_, window, cx| window.close_dialog(cx)),
                    )
                    .child(
                        ui::plain("anyway", Look::Primary, copy::placeholders::GO, cx).on_click(
                            move |_, window, cx| {
                                window.close_dialog(cx);
                                go(window, cx);
                            },
                        ),
                    ),
            )
    });
}

impl Editor {
    /// The name of the letter that a download gets. It is empty for none.
    fn letter_file(&self) -> String {
        self.resolved()
            .map_or_else(String::new, |letter| letter.file_name(self.resume()))
    }

    fn letter_file_name(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Entity<InputState> {
        let start = self.letter_file();
        if let Some((from, state, _)) = &self.letters.download.name
            && *from == start
        {
            return state.clone();
        }
        let state = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(download::PLACEHOLDER)
                .default_value(start.clone())
        });
        let events = cx.subscribe_in(&state, window, |this, _, event, window, cx| {
            if matches!(event, InputEvent::PressEnter { .. }) {
                this.download_letter(window, cx);
            }
            cx.notify();
        });
        self.letters.download.name = Some((start, state.clone(), events));
        state
    }

    /// The letter and its résumé as two files of one format.
    pub(crate) fn letter_pair(&self, format: Format) -> Option<[Made; 2]> {
        let (letter, resume) = (self.resolved()?, self.resume().clone());
        let own = resume.clone();
        Some([
            Made {
                name: files::file_name(&letter.file_name(&resume), format),
                bytes: Box::new(move || letter_bytes(&letter, &own, format)),
            },
            Made {
                name: files::file_name(&resume.title, format),
                bytes: Box::new(move || format.bytes(&resume)),
            },
        ])
    }

    pub(crate) fn download_letter(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(letter) = self.resolved() else {
            return;
        };
        let chosen = &self.letters.download;
        let format = FORMATS[chosen.format];
        if chosen.what == LETTER {
            let name = self.letter_file_name(window, cx);
            let name = name.read(cx).value().trim().to_owned();
            // It waits for a name.
            if !name.is_empty() {
                self.go_with_letter(&letter, window, cx, move |editor, window, cx| {
                    let (letter, resume) = (editor.resolved(), editor.resume().clone());
                    let Some(letter) = letter else { return };
                    let made = Made {
                        name: files::file_name(&name, format),
                        bytes: Box::new(move || letter_bytes(&letter, &resume, format)),
                    };
                    files::export_made(made, panel::FAILED, window, cx);
                });
            }
            return;
        }
        self.go_with_letter(&letter, window, cx, move |editor, window, cx| {
            if let Some(pair) = editor.letter_pair(format) {
                files::export_pair(pair, panel::FAILED, window, cx);
            }
        });
    }

    /// Goes on at once, or when the person wants the letter as it is.
    fn go_with_letter(
        &self,
        letter: &ResolvedLetter,
        window: &mut Window,
        cx: &mut Context<Self>,
        go: impl Fn(&Self, &mut Window, &mut Context<Self>) + 'static,
    ) {
        let count = count_placeholders(letter.body());
        if count == 0 {
            return go(self, window, cx);
        }
        let editor = cx.entity();
        ask(
            count,
            move |window, cx| editor.update(cx, |editor, cx| go(editor, window, cx)),
            window,
            cx,
        );
    }

    pub(crate) fn choose_download(&mut self, what: usize, cx: &mut Context<Self>) {
        self.letters.download.what = what;
        cx.notify();
    }

    fn letter_download(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let LetterDownload { what, format, .. } = self.letters.download;
        let chosen = FORMATS[format];
        let labels = FORMATS.map(Format::label);
        let mut form = v_flex().w_full().gap(px(12.0)).child(ui::form_field(
            download::FORMAT,
            v_flex()
                .gap(px(12.0))
                .child(Self::choices(
                    "letter-format",
                    &labels,
                    format,
                    |this, index, _| this.letters.download.format = index,
                    cx,
                ))
                .child(ui::hint(chosen.hint(), cx)),
        ));
        let mut empty = false;
        if what == LETTER {
            let name = self.letter_file_name(window, cx);
            empty = name.read(cx).value().trim().is_empty();
            let ending = ui::muted(format!(".{}", chosen.extension()), 14.0, cx);
            let input = ui::field(&name, download::NAME, cx).suffix(ending);
            form = form.child(ui::form_field(download::NAME, input));
        } else {
            let names = [self.letter_file(), self.resume().title.clone()];
            form = form.child(Self::file_list(&names, chosen, cx));
        }
        form.child(
            ui::labeled(
                "download-letter",
                Look::Primary,
                "download-simple",
                download::submit(&chosen.label()),
                cx,
            )
            .w_full()
            .disabled(empty)
            .on_click(cx.listener(|this, _, window, cx| this.download_letter(window, cx))),
        )
        .into_any_element()
    }

    /// The files of one download, in place of the one name that a person can
    /// type.
    fn file_list(names: &[String], format: Format, cx: &App) -> Div {
        let rows = names.iter().map(|name| {
            h_flex()
                .items_start()
                .child(ui::muted("•", 14.0, cx).w(px(16.0)).flex_none())
                .child(
                    ui::muted(format!("{name}.{}", format.extension()), 14.0, cx)
                        .flex_1()
                        .min_w_0(),
                )
        });
        v_flex()
            .w_full()
            .gap(px(6.0))
            .child(ui::label(panel::FILES))
            .child(v_flex().children(rows.collect::<Vec<_>>()))
    }

    pub(in crate::editor) fn letter_document_tab(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let what = self.letters.download.what;
        let form = if what == RESUME {
            self.download_block(window, cx)
        } else {
            self.letter_download(window, cx)
        };
        let shown = crate::moving::entrance("letter-download", &what, false, window, cx);
        v_flex().w_full().px(px(16.0)).child(
            v_flex()
                .w_full()
                .py(px(20.0))
                .gap(px(16.0))
                .child(block_head(
                    "download-simple",
                    text::DOWNLOAD,
                    panel::DOWNLOAD_HINT,
                    None,
                    cx,
                ))
                .child(
                    v_flex()
                        .w_full()
                        .gap(px(12.0))
                        .child(ui::form_field(
                            panel::WHAT,
                            Self::choices(
                                "letter-what",
                                &panel::DOWNLOADS,
                                what,
                                |this, index, cx| this.choose_download(index, cx),
                                cx,
                            ),
                        ))
                        .child(div().w_full().opacity(shown.opacity()).child(form)),
                ),
        )
    }
}
