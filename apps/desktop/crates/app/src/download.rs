//! The download form: a format, a file name, and a button. The library shows
//! it in a dialog.

use gpui::{
    AppContext as _, Context, Entity, IntoElement, ParentElement as _, Render, Styled as _,
    Subscription, Window, px,
};
use gpui_component::{
    Disableable as _, WindowExt as _,
    input::{InputEvent, InputState},
    v_flex,
};
use lanjut_core::model::Resume;

use crate::copy::download as text;
use crate::files::{self, Format};
use crate::theme;
use crate::ui::{self, Look};

pub struct DownloadForm {
    resume: Resume,
    format: usize,
    name: Entity<InputState>,
    _typing: Subscription,
}

impl DownloadForm {
    pub fn new(resume: Resume, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let title = resume.title.clone();
        let name = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(text::PLACEHOLDER)
                .default_value(title)
        });
        Self {
            resume,
            format: 0,
            _typing: cx.subscribe_in(&name, window, |this, _, event, window, cx| {
                if matches!(event, InputEvent::PressEnter { .. }) {
                    this.submit(window, cx);
                }
                cx.notify();
            }),
            name,
        }
    }

    fn submit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let name = self.name.read(cx).value().trim().to_owned();
        // It waits for a name.
        if name.is_empty() {
            return;
        }
        window.close_dialog(cx);
        let format = Format::ALL[self.format];
        files::export(self.resume.clone(), &name, format, window, cx);
    }
}

pub fn open(resume: &Resume, window: &mut Window, cx: &mut gpui::App) {
    let title = text::title(&resume.title);
    let form = cx.new(|cx| DownloadForm::new(resume.clone(), window, cx));
    form.read(cx)
        .name
        .clone()
        .update(cx, |name, cx| name.focus(window, cx));
    window.open_dialog(cx, move |dialog, _, cx| {
        dialog
            .w(px(384.0))
            .bg(theme::card(cx))
            .title(title.clone())
            .on_ok(|_, _, _| false)
            .child(form.clone())
    });
}

impl Render for DownloadForm {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let format = Format::ALL[self.format];
        let view = cx.entity();
        v_flex()
            .gap(px(20.0))
            .child(ui::muted(text::HINT, 14.0, cx))
            .child(ui::labeled_field(
                text::FORMAT,
                v_flex()
                    .gap(px(8.0))
                    .child(ui::segmented(
                        "download-format",
                        &Format::ALL.map(Format::label),
                        self.format,
                        move |index, _, cx| {
                            view.update(cx, |this, cx| {
                                this.format = index;
                                cx.notify();
                            });
                        },
                        cx,
                    ))
                    .child(ui::muted(format.hint(), 12.0, cx)),
            ))
            .child(ui::labeled_field(
                text::NAME,
                ui::field(&self.name, text::NAME, cx).suffix(ui::muted(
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
                    text::submit(&format.label()),
                    cx,
                )
                .w_full()
                .disabled(self.name.read(cx).value().trim().is_empty())
                .on_click(cx.listener(|this, _, window, cx| this.submit(window, cx))),
            )
    }
}
