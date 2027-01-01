//! The sheet that makes a résumé in two steps: how it looks, then what fills
//! it. The pages beside the steps show the résumé that will open.

mod content;
mod narrow;
mod slides;

use std::path::Path;
use std::sync::Arc;

use gpui::{
    App, AppContext as _, Context, Div, EventEmitter, ExternalPaths, FocusHandle, FontWeight,
    InteractiveElement as _, IntoElement, ParentElement as _, PathPromptOptions, Render,
    SharedString, StatefulInteractiveElement as _, Styled as _, Task, Window, div,
    prelude::FluentBuilder as _, px,
};
use gpui_component::{
    ActiveTheme as _, Disableable as _, h_flex, scroll::ScrollableElement as _, v_flex,
};
use lanjut_core::backup::Profile;
use lanjut_core::edit::apply_profile;
use lanjut_core::import::Imported;
use lanjut_core::layout::{PAGE_HEIGHT, PAGE_WIDTH, pages_on_screen, thumbnail};
use lanjut_core::model::{Resume, sample};
use lanjut_core::presets::{Preset, field_sample};
use lanjut_core::scene::Scene;
use lanjut_core::templates::Template;

use crate::bar;
use crate::copy::{self, create as text};
use crate::dashes::dashes;
use crate::drawer::{LG, Layer, is_below};
use crate::preview;
use crate::ui::outline::{Line, outlined};
use crate::ui::{self, Look};
use crate::word::Word;
use crate::{faces, files, icons, import_box, theme, tile, titlebar};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Start {
    Sample,
    Blank,
    Import,
}

pub enum CreateEvent {
    Cancelled,
    /// The new résumé, and the text of its import that found no place.
    Created(Box<Resume>, Vec<String>),
    /// The person wants to report an import that went wrong.
    ReportImport,
}

struct ReadFile {
    name: String,
    content: Imported,
}

pub struct CreateSheet {
    title: Option<String>,
    profile: Option<Profile>,
    template: Template,
    /// The preset that the sheet opened with. Its color, font, and sample
    /// person stay when another template is picked.
    look: Option<Preset>,
    start: Start,
    on_content: bool,
    imported: Option<ReadFile>,
    /// The file that is read now.
    reading: Option<(String, Task<()>)>,
    error: Option<String>,
    /// The pages of the chosen template. Empty while a file is missing.
    pages: Vec<Arc<Scene>>,
    /// The first page in each template.
    tiles: Vec<Option<Arc<Scene>>>,
    tiling: Option<Task<()>>,
    paging: Option<Task<()>>,
    /// Every page of the template shows in a drawer.
    zoomed: bool,
    layer: Layer,
    carousel: FocusHandle,
    slides: slides::Slides,
}

impl EventEmitter<CreateEvent> for CreateSheet {}

impl CreateSheet {
    pub fn new(
        start: Start,
        title: Option<String>,
        profile: Option<Profile>,
        look: Option<Preset>,
        cx: &mut Context<Self>,
    ) -> Self {
        let mut sheet = Self {
            title: title.as_deref().and_then(files::usable_title),
            profile,
            template: look.map_or(Template::Awal, |look| look.layout),
            look,
            start,
            // A template picked before leaves only the content to pick.
            on_content: look.is_some(),
            imported: None,
            reading: None,
            error: None,
            pages: Vec::new(),
            tiles: Vec::new(),
            tiling: None,
            paging: None,
            zoomed: false,
            layer: Layer::new(cx),
            carousel: cx.focus_handle(),
            slides: slides::Slides::new(),
        };
        sheet.draw_tiles(cx);
        sheet.draw(cx);
        sheet
    }

    /// The sample person of the preset's field, or the first one.
    fn sample(&self, title: &str) -> Resume {
        self.look.map_or_else(
            || sample(copy::language(), title),
            |look| field_sample(look.field, copy::language()).duplicate(title),
        )
    }

    fn wear(&self, resume: &mut Resume, template: Template) {
        if let Some(look) = self.look {
            look.apply(resume);
        }
        resume.template_id = template.id().into();
    }

    /// The résumé that the sheet makes, or nothing while it waits for a file.
    pub fn resume(&self) -> Option<Resume> {
        let title = self.title.as_deref().unwrap_or(&copy::library::UNTITLED);
        let mut resume = match self.start {
            Start::Sample => self.sample(title),
            Start::Blank => {
                let mut resume = Resume::blank(title);
                resume.language = copy::language().into();
                resume
            }
            Start::Import => {
                let file = self.imported.as_ref()?;
                let mut resume = file.content.resume.clone();
                let named = files::usable_title(&files::title_of(Path::new(&file.name)));
                resume.title = named.unwrap_or_else(|| title.into());
                resume.language = copy::language().into();
                resume
            }
        };
        if self.start != Start::Import
            && let Some(profile) = &self.profile
        {
            apply_profile(&mut resume, profile);
        }
        self.wear(&mut resume, self.template);
        Some(resume)
    }

    fn draw_tiles(&mut self, cx: &mut Context<Self>) {
        let shown = self
            .resume()
            .unwrap_or_else(|| self.sample(&copy::library::UNTITLED));
        let worn: Vec<_> = Template::ALL
            .into_iter()
            .map(|template| {
                let mut resume = shown.clone();
                self.wear(&mut resume, template);
                (template, resume)
            })
            .collect();
        self.tiles.resize(Template::ALL.len(), None);
        self.tiling = Some(cx.spawn(async move |this, cx| {
            for (index, (template, resume)) in worn.into_iter().enumerate() {
                let first = cx
                    .background_spawn(async move { thumbnail(&resume, template) })
                    .await;
                let shown = this.update(cx, |this, cx| {
                    this.tiles[index] = Some(Arc::new(first));
                    cx.notify();
                });
                if shown.is_err() {
                    return;
                }
            }
            this.update(cx, |this, _| this.tiling = None).ok();
        }));
    }

    fn draw(&mut self, cx: &mut Context<Self>) {
        // The first step shows a template on real content, also before a file
        // is there.
        let resume = self
            .resume()
            .or_else(|| (!self.on_content).then(|| self.sample(&copy::library::UNTITLED)));
        let template = self.template;
        self.paging = resume.map(|resume| {
            cx.spawn(async move |this, cx| {
                let scenes = cx
                    .background_spawn(async move { pages_on_screen(&resume, template) })
                    .await;
                this.update(cx, |this, cx| {
                    faces::load(&scenes, cx);
                    this.pages = scenes.into_iter().map(Arc::new).collect();
                    this.paging = None;
                    cx.notify();
                })
                .ok();
            })
        });
        if self.paging.is_none() {
            self.pages.clear();
        }
        cx.notify();
    }

    pub const fn is_drawn(&self) -> bool {
        self.paging.is_none() && self.tiling.is_none() && self.reading.is_none()
    }

    pub fn go(&mut self, on_content: bool, cx: &mut Context<Self>) {
        self.on_content = on_content;
        self.draw(cx);
    }

    fn pick(&mut self, start: Start, cx: &mut Context<Self>) {
        self.start = start;
        // The way back to the import starts with no file, as on the web.
        if start != Start::Import {
            (self.imported, self.reading, self.error) = (None, None, None);
        }
        self.draw_tiles(cx);
        self.draw(cx);
    }

    /// Reads a file away from the window's thread. The sheet drops the task as
    /// it closes, and the result with it.
    pub fn read(&mut self, path: &Path, cx: &mut Context<Self>) {
        if self.reading.is_some() {
            return;
        }
        let (name, path) = (files::name_of(path), path.to_owned());
        let task = cx.spawn(async move |this, cx| {
            let read = cx
                .background_spawn(async move { files::read_resume(&path) })
                .await;
            this.update(cx, |this, cx| this.read_done(read, cx)).ok();
        });
        (self.imported, self.error) = (None, None);
        self.reading = Some((name, task));
        self.draw(cx);
    }

    fn read_done(&mut self, read: Result<Imported, String>, cx: &mut Context<Self>) {
        let Some((name, _)) = self.reading.take() else {
            return;
        };
        match read {
            Ok(content) => self.imported = Some(ReadFile { name, content }),
            Err(message) => self.error = Some(message),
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
            let answer = answer.await;
            #[cfg(target_os = "linux")]
            crate::linux::tell_if_refused(&answer, cx);
            if let Ok(Ok(Some(paths))) = answer
                && let Some(path) = paths.first()
            {
                this.update(cx, |this, cx| this.read(path, cx)).ok();
            }
        })
        .detach();
    }

    /// The first page of the new résumé, as the preview shows it.
    pub fn first_page(&self) -> Option<Arc<Scene>> {
        self.pages.first().cloned()
    }

    pub fn submit(&mut self, cx: &mut Context<Self>) {
        if let Some(resume) = self.resume() {
            let file = self.imported.as_ref();
            let leftovers = file.filter(|_| self.start == Start::Import);
            let leftovers = leftovers.map(|file| file.content.leftovers.clone());
            cx.emit(CreateEvent::Created(
                Box::new(resume),
                leftovers.unwrap_or_default(),
            ));
        }
    }

    fn step(&self, number: usize, label: Word, cx: &mut Context<Self>) -> Div {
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
        let name = ui::plain(("step", number), Look::Bare, label, cx)
            .quiet()
            .px(px(0.0))
            .h(px(24.0))
            .font_weight(FontWeight::NORMAL)
            .on_click(cx.listener(|this, _, _, cx| this.go(false, cx)));
        // Only a finished step is a button. A disabled one would fade.
        let name = if on {
            div()
                .text_size(px(14.0))
                .font_weight(FontWeight::MEDIUM)
                .child(label)
                .into_any_element()
        } else if !done {
            ui::muted(label, 14.0, cx).into_any_element()
        } else {
            name.into_any_element()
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

    fn header(&self, window: &Window, cx: &mut Context<Self>) -> Div {
        let room = f32::from(crate::visible::room(window).width);
        let corner = titlebar::corner(window).0;
        h_flex()
            .p(px(16.0))
            .pl(px(narrow::title_left(room, corner)))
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

    fn heading(title: Word, hint: impl Into<SharedString>, cx: &App) -> Div {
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
                let on = Some(template == self.template);
                let tile = tile::tile(template.id(), template.name(), scene, on, cx)
                    .tab_index(0)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.template = template;
                        this.draw(cx);
                    }));
                outlined(tile, Line::Paper)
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
                    .children(tiles),
            )
    }

    fn preview(&self, cx: &App) -> Div {
        let waiting = v_flex()
            .w_full()
            .aspect_ratio(PAGE_WIDTH / PAGE_HEIGHT)
            .items_center()
            .justify_center()
            .gap(px(12.0))
            .rounded(px(4.0))
            .bg(cx.theme().background.opacity(0.6))
            .relative()
            .child(dashes(4.0, 1.0, cx.theme().border))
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
                        .items_start()
                        .gap(px(8.0))
                        .child(
                            div()
                                .flex_none()
                                .text_size(px(14.0))
                                .line_height(px(20.0))
                                .font_weight(FontWeight::MEDIUM)
                                .child(self.template.name()),
                        )
                        .child(
                            ui::muted(copy::templates::description(self.template.id()), 14.0, cx)
                                .flex_1()
                                .min_w_0()
                                .line_height(px(20.0))
                                .whitespace_normal(),
                        ),
                ),
            )
            .child(
                div().flex_1().min_h_0().child(
                    div()
                        .size_full()
                        .child(div().px(px(32.0)).pb(px(32.0)).child(
                            v_flex().w_full().max_w(px(PAGE_WIDTH)).mx_auto().child(
                                if self.pages.is_empty() {
                                    waiting
                                } else {
                                    preview::draft_sheets(&self.pages, cx)
                                },
                            ),
                        ))
                        .overflow_y_scrollbar(),
                ),
            )
    }

    /// The step, with every page of the résumé beside it.
    fn wide_body(&self, cx: &mut Context<Self>) -> Div {
        let step = if self.on_content {
            self.content_step(cx)
        } else {
            self.template_step(cx)
        };
        h_flex()
            .size_full()
            .items_start()
            .child(
                div().w(px(480.0)).flex_none().h_full().child(
                    div()
                        .size_full()
                        .child(div().p(px(24.0)).child(step))
                        .overflow_y_scrollbar(),
                ),
            )
            .child(self.preview(cx))
    }

    fn footer(&self, cx: &mut Context<Self>) -> Div {
        let next = bar::Text::new(text::NEXT, bar::ICON);
        let (back, next) = if self.on_content {
            (
                bar::labeled("back", Look::Outline, "caret-left", text::BACK, cx)
                    .pl(px(10.0))
                    .on_click(cx.listener(|this, _, _, cx| this.go(false, cx))),
                bar::labeled("submit", Look::Primary, "plus", text::CREATE, cx)
                    .pl(px(10.0))
                    .disabled(self.resume().is_none())
                    .on_click(cx.listener(|this, _, _, cx| this.submit(cx))),
            )
        } else {
            (
                bar::labeled("back", Look::Outline, "x", text::CANCEL, cx)
                    .pl(px(10.0))
                    .on_click(cx.listener(|_, _, _, cx| cx.emit(CreateEvent::Cancelled))),
                ui::button("submit", Look::Primary, cx)
                    .says(next.clone())
                    .child(
                        ui::content()
                            .child(next)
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
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let zoom = self.zoom_layer(window, cx);
        let body = if is_below(LG, window) {
            self.narrow_body(window, cx)
        } else {
            self.wide_body(cx).into_any_element()
        };
        v_flex()
            .id("create")
            .relative()
            .size_full()
            .on_drop(cx.listener(|this, paths: &ExternalPaths, _, cx| {
                if let Some(path) = paths.paths().first() {
                    this.start = Start::Import;
                    this.on_content = true;
                    this.read(path, cx);
                }
            }))
            .child(self.header(window, cx))
            .child(div().flex_1().min_h_0().w_full().child(body))
            .child(self.footer(cx))
            .children(zoom)
    }
}
