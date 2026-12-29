//! The sheet that makes a résumé in two steps: how it looks, then what fills
//! it. The pages beside the steps show the résumé that will open.

use std::path::Path;
use std::sync::Arc;

use gpui::{
    AnyElement, App, Context, Div, EventEmitter, ExternalPaths, FontWeight,
    InteractiveElement as _, IntoElement, ParentElement as _, PathPromptOptions, Render,
    Styled as _, Window, div, prelude::FluentBuilder as _, px,
};
use gpui_component::{
    ActiveTheme as _, Disableable as _, alert::Alert, h_flex, scroll::ScrollableElement as _,
    v_flex,
};
use lanjut_core::backup::Profile;
use lanjut_core::edit::apply_profile;
use lanjut_core::layout::{PAGE_WIDTH, Template, pages};
use lanjut_core::model::{Resume, sample};
use lanjut_core::scene::Scene;

use crate::copy::{self, create as text};
use crate::ui::{self, Look};
use crate::{faces, files, icons, page, theme};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Start {
    Sample,
    Blank,
    Import,
}

pub enum CreateEvent {
    Cancelled,
    Created(Box<Resume>),
}

struct Imported {
    name: String,
    resume: Resume,
}

pub struct CreateSheet {
    title: Option<String>,
    profile: Option<Profile>,
    template: Template,
    start: Start,
    on_content: bool,
    imported: Option<Imported>,
    error: Option<String>,
    /// The pages of the chosen template. Empty while a file is missing.
    pages: Vec<Arc<Scene>>,
    /// The first page in each template.
    tiles: Vec<Arc<Scene>>,
}

impl EventEmitter<CreateEvent> for CreateSheet {}

impl CreateSheet {
    pub fn new(
        start: Start,
        title: Option<String>,
        profile: Option<Profile>,
        cx: &mut Context<Self>,
    ) -> Self {
        let mut sheet = Self {
            title: title.filter(|title| title.chars().count() >= 3),
            profile,
            template: Template::ALL[0],
            start,
            on_content: false,
            imported: None,
            error: None,
            pages: Vec::new(),
            tiles: Vec::new(),
        };
        sheet.draw_tiles(cx);
        sheet.draw(cx);
        sheet
    }

    /// The résumé that the sheet makes, or nothing while it waits for a file.
    pub fn resume(&self) -> Option<Resume> {
        let title = self.title.as_deref().unwrap_or(copy::library::UNTITLED);
        let mut resume = match self.start {
            Start::Sample => sample("en", title),
            Start::Blank => Resume::blank(title),
            Start::Import => self.imported.as_ref()?.resume.clone(),
        };
        if self.start != Start::Import
            && let Some(profile) = &self.profile
        {
            apply_profile(&mut resume, profile);
        }
        resume.template_id = self.template.id().into();
        Some(resume)
    }

    fn draw_tiles(&mut self, cx: &mut Context<Self>) {
        let shown = self
            .resume()
            .unwrap_or_else(|| sample("en", copy::library::UNTITLED));
        self.tiles = Template::ALL
            .into_iter()
            .map(|template| {
                let mut resume = shown.clone();
                resume.template_id = template.id().into();
                let first = pages(&resume, template).into_iter().next();
                let first = first.unwrap_or_default();
                faces::load([&first], cx);
                Arc::new(first)
            })
            .collect();
    }

    fn draw(&mut self, cx: &mut Context<Self>) {
        // The first step shows a template on real content, also before a file
        // is there.
        let resume = self
            .resume()
            .or_else(|| (!self.on_content).then(|| sample("en", copy::library::UNTITLED)));
        let scenes = resume.map_or_else(Vec::new, |resume| pages(&resume, self.template));
        faces::load(&scenes, cx);
        self.pages = scenes.into_iter().map(Arc::new).collect();
        cx.notify();
    }

    pub fn go(&mut self, on_content: bool, cx: &mut Context<Self>) {
        self.on_content = on_content;
        self.draw(cx);
    }

    fn pick(&mut self, start: Start, cx: &mut Context<Self>) {
        self.start = start;
        self.draw_tiles(cx);
        self.draw(cx);
    }

    fn read(&mut self, path: &Path, cx: &mut Context<Self>) {
        let name = path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string();
        match files::read_resume(path) {
            Ok(resume) => {
                self.imported = Some(Imported { name, resume });
                self.error = None;
            }
            Err(message) => {
                self.imported = None;
                self.error = Some(message);
            }
        }
        self.draw_tiles(cx);
        self.draw(cx);
    }

    fn browse(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let answer = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: None,
        });
        cx.spawn_in(window, async move |this, cx| {
            if let Ok(Ok(Some(paths))) = answer.await
                && let Some(path) = paths.first()
            {
                this.update(cx, |this, cx| this.read(path, cx)).ok();
            }
        })
        .detach();
    }

    pub fn submit(&mut self, cx: &mut Context<Self>) {
        if let Some(resume) = self.resume() {
            cx.emit(CreateEvent::Created(Box::new(resume)));
        }
    }

    fn step(&self, number: usize, label: &'static str, cx: &mut Context<Self>) -> Div {
        let current = usize::from(self.on_content) + 1;
        let (done, on) = (number < current, number == current);
        let badge = h_flex()
            .size(px(24.0))
            .justify_center()
            .rounded_full()
            .text_size(px(12.0))
            .map(|this| {
                if done {
                    this.bg(cx.theme().primary).child(
                        icons::icon("check-bold")
                            .size(px(14.0))
                            .text_color(gpui::white()),
                    )
                } else {
                    this.border_1()
                        .border_color(if on {
                            cx.theme().primary
                        } else {
                            cx.theme().border
                        })
                        .text_color(if on {
                            cx.theme().link
                        } else {
                            cx.theme().muted_foreground
                        })
                        .child(number.to_string())
                }
            });
        let name = ui::plain(("step", number), Look::Link, label, cx)
            .px(px(0.0))
            .h(px(24.0))
            .disabled(!done)
            .font_weight(if on {
                FontWeight::MEDIUM
            } else {
                FontWeight::NORMAL
            })
            .on_click(cx.listener(|this, _, _, cx| this.go(false, cx)));
        // A disabled button fades, and the current step must not.
        let name = if on {
            div()
                .text_size(px(14.0))
                .font_weight(FontWeight::MEDIUM)
                .child(label)
                .into_any_element()
        } else {
            name.text_color(cx.theme().muted_foreground)
                .into_any_element()
        };
        h_flex()
            .gap(px(8.0))
            .when(number > 1, |this| {
                this.child(div().h(px(1.0)).w(px(32.0)).bg(if number <= current {
                    cx.theme().primary
                } else {
                    cx.theme().border
                }))
            })
            .child(badge)
            .child(name)
    }

    fn header(&self, cx: &mut Context<Self>) -> Div {
        h_flex()
            .p(px(16.0))
            .flex_none()
            .border_b_1()
            .border_color(cx.theme().border)
            .child(
                v_flex()
                    .flex_1()
                    .gap(px(4.0))
                    .child(
                        div()
                            .text_size(px(14.0))
                            .line_height(px(20.0))
                            .font_weight(FontWeight::MEDIUM)
                            .child(text::TITLE),
                    )
                    .child(ui::muted(text::HINT, 14.0, cx)),
            )
            .child(
                h_flex()
                    .gap(px(8.0))
                    .child(self.step(1, text::TEMPLATE, cx))
                    .child(self.step(2, text::CONTENT, cx)),
            )
    }

    fn heading(title: &'static str, hint: &'static str, cx: &App) -> Div {
        v_flex()
            .gap(px(4.0))
            .child(
                div()
                    .text_size(px(16.0))
                    .line_height(px(24.0))
                    .font_weight(FontWeight::MEDIUM)
                    .child(title),
            )
            .child(ui::muted(hint, 14.0, cx))
    }

    fn template_step(&self, cx: &mut Context<Self>) -> Div {
        let tiles = Template::ALL.into_iter().zip(self.tiles.clone());
        let tiles: Vec<_> = tiles
            .map(|(template, scene)| {
                let on = template == self.template;
                ui::button(template.id(), Look::Link, cx)
                    .h_auto()
                    .w_full()
                    .px(px(0.0))
                    .text_color(cx.theme().foreground)
                    .accessibility_label(template.name())
                    .toggled(on)
                    .child(
                        v_flex()
                            .w_full()
                            .gap(px(8.0))
                            .child(
                                div()
                                    .p(px(4.0))
                                    .rounded(px(7.0))
                                    .border_2()
                                    .border_color(if on {
                                        cx.theme().primary
                                    } else {
                                        gpui::transparent_black()
                                    })
                                    .child(ui::paper(page::page(scene))),
                            )
                            .child(ui::content().pt(px(4.0)).child(template.name()).when(
                                on,
                                |this| {
                                    this.child(
                                        icons::icon("check-bold").text_color(cx.theme().link),
                                    )
                                },
                            )),
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.template = template;
                        this.draw(cx);
                    }))
            })
            .collect();
        v_flex()
            .gap(px(20.0))
            .child(Self::heading(text::TEMPLATE, text::TEMPLATE_HINT, cx))
            .child(
                div()
                    .grid()
                    .grid_cols(2)
                    .gap_x(px(20.0))
                    .gap_y(px(24.0))
                    .mx(px(-6.0))
                    .children(tiles),
            )
    }

    fn start_card(
        &self,
        start: Start,
        icon: &str,
        label: &'static str,
        hint: &'static str,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let on = start == self.start;
        let theme = cx.theme();
        let (line, fill, ink) = if on {
            (
                theme.primary.opacity(0.3),
                theme.primary.opacity(0.1),
                theme.link,
            )
        } else {
            (
                theme.border,
                theme.muted.opacity(0.6),
                theme.muted_foreground,
            )
        };
        ui::button(label, Look::Link, cx)
            .h_auto()
            .w_full()
            .p(px(12.0))
            .gap(px(12.0))
            .justify_start()
            .rounded(px(ui::RADIUS_XL))
            .border_1()
            .border_color(if on {
                cx.theme().primary
            } else {
                cx.theme().border
            })
            .when(on, |this| this.shadow(vec![ui::ring(cx.theme().primary)]))
            .bg(theme::card(cx))
            .text_color(cx.theme().foreground)
            .accessibility_label(label)
            .toggled(on)
            .child(
                ui::content()
                    .w_full()
                    .gap(px(12.0))
                    .child(
                        h_flex()
                            .size(px(40.0))
                            .flex_none()
                            .justify_center()
                            .rounded(px(ui::RADIUS_MD))
                            .border_1()
                            .border_color(line)
                            .bg(fill)
                            .child(icons::icon(icon).size(px(20.0)).text_color(ink)),
                    )
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w_0()
                            .items_start()
                            .gap(px(2.0))
                            .child(label)
                            .child(ui::muted(hint, 12.0, cx).font_weight(FontWeight::NORMAL)),
                    )
                    .when(on, |this| {
                        this.child(icons::icon("check-bold").text_color(cx.theme().link))
                    }),
            )
            .on_click(cx.listener(move |this, _, _, cx| this.pick(start, cx)))
    }

    fn drop_zone(&self, cx: &mut Context<Self>) -> AnyElement {
        if let Some(imported) = &self.imported {
            return h_flex()
                .p(px(12.0))
                .gap(px(12.0))
                .rounded(px(ui::RADIUS_XL))
                .border_1()
                .border_color(cx.theme().border)
                .child(icons::icon("file-text").text_color(cx.theme().link))
                .child(
                    v_flex()
                        .flex_1()
                        .min_w_0()
                        .child(
                            div()
                                .truncate()
                                .text_size(px(14.0))
                                .child(imported.name.clone()),
                        )
                        .child(ui::muted(text::READY, 12.0, cx)),
                )
                .child(
                    ui::icon_button("remove-file", "x", text::REMOVE, 32.0, cx).on_click(
                        cx.listener(|this, _, _, cx| {
                            this.imported = None;
                            this.draw_tiles(cx);
                            this.draw(cx);
                        }),
                    ),
                )
                .into_any_element();
        }
        ui::button("browse", Look::Ghost, cx)
            .w_full()
            .h(px(140.0))
            .rounded(px(ui::RADIUS_XL))
            .border_1()
            .border_dashed()
            .border_color(cx.theme().input)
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
                    .child(ui::content().child(text::DROP))
                    .child(ui::muted(text::DROP_HINT, 12.0, cx).font_weight(FontWeight::NORMAL)),
            )
            .on_click(cx.listener(|this, _, window, cx| this.browse(window, cx)))
            .into_any_element()
    }

    fn profile_note(&self, cx: &App) -> Div {
        let name = self
            .profile
            .as_ref()
            .map(Profile::display_name)
            .filter(|name| !name.is_empty())
            .unwrap_or_else(|| copy::shell::GUEST.into());
        let fills = self.start != Start::Import
            && self
                .profile
                .as_ref()
                .is_some_and(|profile| !profile.is_empty());
        let end = if fills { text::PROFILE_FILLS } else { "" };
        let start = text::PROFILE.len();
        let bold = gpui::HighlightStyle {
            color: Some(cx.theme().foreground),
            font_weight: Some(FontWeight::MEDIUM),
            ..gpui::HighlightStyle::default()
        };
        let note =
            gpui::StyledText::new(format!("{}{name}{end}.", text::PROFILE).replace("..", "."))
                .with_highlights([(start..start + name.len(), bold)]);
        h_flex()
            .items_start()
            .gap(px(10.0))
            .px(px(16.0))
            .py(px(12.0))
            .rounded(px(ui::RADIUS_LG))
            .border_1()
            .border_color(cx.theme().border)
            .child(
                icons::icon("user-circle")
                    .mt(px(3.0))
                    .text_color(cx.theme().foreground),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .text_size(px(14.0))
                    .line_height(px(22.0))
                    .text_color(cx.theme().muted_foreground)
                    .child(note),
            )
    }

    fn content_step(&self, cx: &mut Context<Self>) -> Div {
        let cards = [
            (Start::Sample, "file-text", text::SAMPLE, text::SAMPLE_HINT),
            (Start::Blank, "file-dashed", text::BLANK, text::BLANK_HINT),
            (
                Start::Import,
                "file-arrow-up",
                text::IMPORT,
                text::IMPORT_HINT,
            ),
        ];
        let cards: Vec<_> = cards
            .into_iter()
            .map(|(start, icon, label, hint)| self.start_card(start, icon, label, hint, cx))
            .collect();
        v_flex()
            .gap(px(16.0))
            .child(Self::heading(text::CONTENT_TITLE, text::CONTENT_HINT, cx))
            .child(v_flex().gap(px(8.0)).children(cards))
            .when(self.start == Start::Import, |this| {
                this.child(self.drop_zone(cx))
                    .when_some(self.error.clone(), |this, error| {
                        this.child(Alert::error("import-error", error).title(copy::import::FAILED))
                    })
            })
            .child(self.profile_note(cx))
    }

    fn preview(&self, cx: &App) -> Div {
        let sheets = self
            .pages
            .iter()
            .map(|scene| ui::paper(page::page(scene.clone())));
        let waiting = v_flex()
            .w_full()
            .h(px(480.0))
            .items_center()
            .justify_center()
            .gap(px(12.0))
            .rounded(px(4.0))
            .border_1()
            .border_dashed()
            .border_color(cx.theme().border)
            .child(
                icons::icon("file-arrow-up")
                    .size(px(24.0))
                    .text_color(cx.theme().muted_foreground),
            )
            .child(ui::muted(text::WAITING, 14.0, cx));
        v_flex()
            .flex_1()
            .min_w_0()
            .h_full()
            .border_l_1()
            .border_color(cx.theme().border)
            .bg(cx.theme().muted.opacity(0.5))
            .child(
                div().px(px(32.0)).pt(px(24.0)).pb(px(16.0)).child(
                    h_flex()
                        .max_w(px(PAGE_WIDTH))
                        .mx_auto()
                        .gap(px(8.0))
                        .child(
                            div()
                                .flex_none()
                                .text_size(px(14.0))
                                .font_weight(FontWeight::MEDIUM)
                                .child(self.template.name()),
                        )
                        .child(
                            ui::muted(copy::templates::description(self.template.id()), 14.0, cx)
                                .min_w_0()
                                .truncate(),
                        ),
                ),
            )
            .child(
                div().flex_1().min_h_0().child(
                    div()
                        .size_full()
                        .child(
                            div().px(px(32.0)).pb(px(32.0)).child(
                                v_flex()
                                    .w_full()
                                    .max_w(px(PAGE_WIDTH))
                                    .mx_auto()
                                    .gap(px(24.0))
                                    .children(sheets)
                                    .when(self.pages.is_empty(), |this| this.child(waiting)),
                            ),
                        )
                        .overflow_y_scrollbar(),
                ),
            )
    }

    fn footer(&self, cx: &mut Context<Self>) -> Div {
        let (back, next) = if self.on_content {
            (
                ui::labeled("back", Look::Outline, "caret-left", text::BACK, cx)
                    .on_click(cx.listener(|this, _, _, cx| this.go(false, cx))),
                ui::labeled("submit", Look::Primary, "plus", text::CREATE, cx)
                    .disabled(self.resume().is_none())
                    .on_click(cx.listener(|this, _, _, cx| this.submit(cx))),
            )
        } else {
            (
                ui::labeled("back", Look::Outline, "x", text::CANCEL, cx)
                    .on_click(cx.listener(|_, _, _, cx| cx.emit(CreateEvent::Cancelled))),
                ui::button("submit", Look::Primary, cx)
                    .accessibility_label(text::NEXT)
                    .child(
                        ui::content()
                            .child(text::NEXT)
                            .child(icons::icon("caret-right").text_color(gpui::white())),
                    )
                    .on_click(cx.listener(|this, _, _, cx| this.go(true, cx))),
            )
        };
        h_flex()
            .p(px(16.0))
            .flex_none()
            .justify_between()
            .border_t_1()
            .border_color(cx.theme().border)
            .child(back)
            .child(next)
    }
}

impl Render for CreateSheet {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let step = if self.on_content {
            self.content_step(cx)
        } else {
            self.template_step(cx)
        };
        v_flex()
            .id("create")
            .size_full()
            .on_drop(cx.listener(|this, paths: &ExternalPaths, _, cx| {
                if let Some(path) = paths.paths().first() {
                    this.start = Start::Import;
                    this.on_content = true;
                    this.read(path, cx);
                }
            }))
            .child(self.header(cx))
            .child(
                h_flex()
                    .flex_1()
                    .min_h_0()
                    .items_start()
                    .child(
                        div().w(px(480.0)).flex_none().h_full().child(
                            div()
                                .size_full()
                                .child(div().p(px(24.0)).child(step))
                                .overflow_y_scrollbar(),
                        ),
                    )
                    .child(self.preview(cx)),
            )
            .child(self.footer(cx))
    }
}
