//! How the library looks: the search and the views, the résumés as a grid or a
//! list, and the page with no résumé.

use std::rc::Rc;

use gpui::{
    Anchor, AnyElement, App, Context, Div, ExternalPaths, FontWeight, InteractiveElement as _,
    IntoElement, ParentElement as _, Render, SharedString, StatefulInteractiveElement as _,
    Styled as _, Window, div, prelude::FluentBuilder as _, px,
};
use gpui_component::{
    ActiveTheme as _, Disableable as _,
    alert::Alert,
    h_flex,
    scroll::{ScrollableElement as _, ScrollbarAxis},
    v_flex,
};
use lanjut_core::layout::{PAGE_HEIGHT, PAGE_WIDTH};
use lanjut_core::model::Resume;
use lanjut_core::store::BadFile;
use lanjut_core::templates::Template;

use crate::copy::library as text;
use crate::library::{Card, LibraryEvent, LibraryView, shown_title};
use crate::menu::{self, Menu, Row};
use crate::sheet::sheet;
use crate::ui::{self, Look};
use crate::{copy, icons, links, problems, theme, when};

const GAP: f32 = 24.0;
/// The height of the name, the facts, and the readiness under a page.
const FACTS: f32 = 60.0;

/// As in the web app: the columns follow the width that the list has.
fn columns(width: f32) -> u16 {
    match width {
        ..672.0 => 2,
        ..896.0 => 3,
        ..1408.0 => 4,
        _ => 5,
    }
}

fn padding(room: f32) -> f32 {
    if room < 720.0 { 24.0 } else { 32.0 }
}

/// Two blank pages, fanned: the picture of an empty library. They are paths,
/// because GPUI does not turn an element.
fn fanned_pages() -> impl IntoElement {
    // Each line of a page: its place and its size as shares of the width.
    const LINES: [(f32, f32, f32, f32); 14] = [
        (0.09, 0.1, 0.35, 0.035),
        (0.09, 0.16, 0.23, 0.02),
        (0.62, 0.1, 0.29, 0.02),
        (0.66, 0.135, 0.25, 0.02),
        (0.09, 0.28, 0.23, 0.025),
        (0.09, 0.33, 0.82, 0.018),
        (0.09, 0.373, 0.77, 0.018),
        (0.09, 0.416, 0.57, 0.018),
        (0.09, 0.53, 0.28, 0.025),
        (0.09, 0.58, 0.37, 0.018),
        (0.09, 0.623, 0.75, 0.018),
        (0.09, 0.666, 0.7, 0.018),
        (0.09, 0.78, 0.2, 0.025),
        (0.09, 0.83, 0.65, 0.018),
    ];
    let draw = |bounds: gpui::Bounds<gpui::Pixels>, left: f32, top: f32, width: f32, turn: f32| {
        let height = width * 297.0 / 210.0;
        let (sin, cos) = turn.to_radians().sin_cos();
        let (middle_x, middle_y) = (left + width / 2.0, top + height / 2.0);
        // A box inside the page, turned around the middle of the page.
        move |x: f32, y: f32, w: f32, h: f32, builder: gpui::PathBuilder| {
            let mut path = builder;
            let at = |x: f32, y: f32| {
                let (dx, dy) = (x - width / 2.0, y - height / 2.0);
                let turned = gpui::point(
                    px(dx.mul_add(cos, -(dy * sin)) + middle_x),
                    px(dx.mul_add(sin, dy * cos) + middle_y),
                );
                bounds.origin + turned
            };
            path.move_to(at(x, y));
            path.line_to(at(x + w, y));
            path.line_to(at(x + w, y + h));
            path.line_to(at(x, y + h));
            path.close();
            path.build().ok()
        }
    };
    gpui::canvas(
        |_, _, _| (),
        move |bounds, (), window, _| {
            for (left, top, width, turn) in [(8.0, 8.0, 72.0, -8.0), (36.0, 0.0, 80.0, 4.0)] {
                let height = width * 297.0 / 210.0;
                let shape = draw(bounds, left, top, width, turn);
                let fill = gpui::PathBuilder::fill;
                // The shadow, as a few faint pages that grow.
                for grow in [3.0, 2.0, 1.0] {
                    let shade = shape(
                        -grow,
                        1.0 - grow + 2.0,
                        2.0f32.mul_add(grow, width),
                        2.0f32.mul_add(grow, height),
                        fill(),
                    );
                    if let Some(path) = shade {
                        window.paint_path(path, gpui::black().opacity(0.035));
                    }
                }
                if let Some(path) = shape(0.0, 0.0, width, height, fill()) {
                    window.paint_path(path, gpui::white());
                }
                let edge = gpui::PathBuilder::stroke(px(1.0));
                if let Some(path) = shape(0.0, 0.0, width, height, edge) {
                    window.paint_path(path, gpui::black().opacity(0.1));
                }
                for (x, y, w, h) in LINES {
                    let tone = if h > 0.02 { 0.9 } else { 0.94 };
                    let [x, w, h] = [x, w, h].map(|share| share * width);
                    if let Some(path) = shape(x, y * height, w, h, fill()) {
                        window.paint_path(path, gpui::hsla(0.0, 0.0, tone, 1.0));
                    }
                }
            }
        },
    )
    .w(px(128.0))
    .h(px(112.0))
}

fn latest_mark(cx: &App) -> Div {
    h_flex()
        .flex_none()
        .gap(px(6.0))
        .text_size(px(12.0))
        .line_height(px(16.0))
        .font_weight(FontWeight::MEDIUM)
        .text_color(cx.theme().link)
        .child(div().size(px(6.0)).rounded_full().bg(cx.theme().primary))
        .child(text::BY_EDIT)
}

fn ready_line(percent: u32, cx: &App) -> Div {
    h_flex()
        .gap(px(6.0))
        .child(ui::progress_ring(percent, 16.0, cx))
        .child(ui::muted(text::ready(percent), 12.0, cx))
}

impl LibraryView {
    fn view_menu(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let view = cx.entity();
        let button = ui::labeled("view", Look::Outline, "sliders-horizontal", text::VIEW, cx);
        let rows = move |cx: &App| {
            let (list, by_name) = (view.read(cx).list, view.read(cx).by_name);
            let sort = [(text::BY_EDIT, false), (text::BY_NAME, true)].map(|(label, name)| {
                let view = view.clone();
                menu::item(label, move |window, cx| {
                    view.update(cx, |view, cx| view.set_by_name(name, window, cx));
                })
                .checked(name == by_name)
                .stays()
                .into()
            });
            let layout = [(text::GRID, false), (text::LIST, true)].map(|(label, as_list)| {
                let view = view.clone();
                menu::item(label, move |window, cx| {
                    view.update(cx, |view, cx| view.set_list(as_list, window, cx));
                })
                .checked(as_list == list)
                .stays()
                .into()
            });
            vec![
                menu::submenu(text::SORT, "arrows-down-up", sort.into()),
                menu::submenu(text::LAYOUT, "squares-four", layout.into()),
            ]
        };
        Menu::new("view-menu", button, rows)
            .anchor(Anchor::TopRight, 4.0)
            .least(144.0)
    }

    fn toolbar(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        h_flex()
            .w_full()
            .gap(px(8.0))
            .child(div().flex_1().min_w_0().child(div().max_w(px(384.0)).child(
                ui::field(&self.search, text::SEARCH, cx).prefix(
                    icons::icon("magnifying-glass").text_color(cx.theme().muted_foreground),
                ),
            )))
            .child(self.view_menu(cx))
            .child(
                ui::labeled("new", Look::Primary, "plus", text::NEW, cx)
                    .on_click(cx.listener(|_, _, _, cx| cx.emit(LibraryEvent::Create(None)))),
            )
    }

    fn menu(&self, resume: &Rc<Resume>, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        type Act = fn(&mut LibraryView, &Resume, &mut Window, &mut Context<LibraryView>);
        let (view, resume) = (cx.entity(), resume.clone());
        let button = ui::icon_button(
            SharedString::from(format!("more-{}", resume.id)),
            "dots-three",
            text::MORE,
            32.0,
            cx,
        );
        let id = SharedString::from(format!("menu-{}", resume.id));
        Menu::new(id, button, move |_| {
            let item = |label: &'static str, icon: &'static str, act: Act| {
                let (view, resume) = (view.clone(), resume.clone());
                menu::item(label, move |window, cx| {
                    view.update(cx, |view, cx| act(view, &resume, window, cx));
                })
                .icon(icon)
            };
            vec![
                item(text::RENAME, "pencil-simple", Self::ask_rename).into(),
                item(text::DUPLICATE, "copy", Self::duplicate).into(),
                item(text::DOWNLOAD, "download-simple", Self::download).into(),
                Row::Line,
                item(text::DELETE, "trash", Self::ask_delete)
                    .danger()
                    .into(),
            ]
        })
        .anchor(Anchor::TopRight, 4.0)
    }

    /// The page of a résumé. A click opens it, as the title beside it does for
    /// the keyboard too.
    fn sheet(
        &self,
        resume: &Rc<Resume>,
        card: &Card,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let id = resume.id.clone();
        ui::paper(sheet(card.first.clone(), px(3.0).into(), cx))
            .id(SharedString::from(format!("open-{id}")))
            .relative()
            .cursor_pointer()
            .on_click(cx.listener(move |_, _, _, cx| {
                cx.emit(LibraryEvent::Open(id.clone()));
            }))
    }

    fn name_line(&self, resume: &Rc<Resume>, latest: bool, cx: &mut Context<Self>) -> Div {
        let id = resume.id.clone();
        let title = shown_title(resume).to_owned();
        let name = ui::button(SharedString::from(format!("name-{id}")), Look::Link, cx)
            .h(px(20.0))
            .px(px(0.0))
            .rounded(px(3.0))
            .flex_shrink(1.0)
            .min_w_0()
            .accessibility_label(text::open(&title))
            .child(
                ui::content()
                    .text_color(cx.theme().foreground)
                    .child(div().truncate().child(title)),
            )
            .on_click(cx.listener(move |_, _, _, cx| {
                cx.emit(LibraryEvent::Open(id.clone()));
            }));
        h_flex()
            .min_w_0()
            .gap(px(8.0))
            .child(name)
            .when(latest, |this| this.child(latest_mark(cx)))
    }

    fn facts(resume: &Rc<Resume>, cx: &App) -> Div {
        let template = Template::name_of(&resume.template_id);
        ui::muted(
            text::facts(&template, &when::since(&resume.updated_at)),
            12.0,
            cx,
        )
        .truncate()
    }

    fn grid_item(
        &mut self,
        resume: &Rc<Resume>,
        latest: bool,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let card = self.card(resume, cx);
        v_flex()
            .min_w_0()
            .gap(px(16.0))
            .child(self.sheet(resume, &card, cx))
            .child(
                h_flex()
                    .h(px(FACTS))
                    .items_start()
                    .gap(px(4.0))
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w_0()
                            .gap(px(4.0))
                            .child(self.name_line(resume, latest, cx))
                            .child(Self::facts(resume, cx))
                            .child(ready_line(card.ready, cx)),
                    )
                    .child(div().mt(px(-6.0)).mr(px(-6.0)).child(self.menu(resume, cx))),
            )
    }

    fn list_item(
        &mut self,
        resume: &Rc<Resume>,
        latest: bool,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let card = self.card(resume, cx);
        h_flex()
            .gap(px(16.0))
            .p(px(8.0))
            .pr(px(12.0))
            .rounded(px(ui::RADIUS_XL))
            .hover(|this| this.bg(cx.theme().muted.opacity(0.6)))
            .child(
                div()
                    .w(px(44.0))
                    .flex_none()
                    .child(self.sheet(resume, &card, cx)),
            )
            .child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .gap(px(4.0))
                    .child(self.name_line(resume, latest, cx))
                    .child(Self::facts(resume, cx)),
            )
            .child(
                div()
                    .w(px(128.0))
                    .flex_none()
                    .child(ready_line(card.ready, cx)),
            )
            .child(self.menu(resume, cx))
    }

    fn collection(
        &mut self,
        resumes: &[Rc<Resume>],
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let query = self.search.read(cx).value().trim().to_string();
        let needle = query.to_lowercase();
        let latest = resumes.first().map(|resume| resume.id.clone());
        let mut found: Vec<_> = resumes
            .iter()
            .filter(|resume| shown_title(resume).to_lowercase().contains(&needle))
            .cloned()
            .collect();
        if found.is_empty() {
            return self.no_match(query, cx).into_any_element();
        }
        if self.by_name {
            found.sort_by_key(|resume| shown_title(resume).to_lowercase());
        }
        let is_latest = |resume: &Resume| Some(&resume.id) == latest.as_ref();
        if self.list {
            let mut list = v_flex().mx(px(-8.0)).gap(px(4.0));
            for resume in &found {
                list = list.child(self.list_item(resume, is_latest(resume), cx));
            }
            return list.into_any_element();
        }
        let width = 2.0f32.mul_add(-padding(self.room), self.room);
        let mut grid = div()
            .grid()
            .grid_cols(columns(width))
            .gap_x(px(GAP))
            .gap_y(px(40.0));
        let count = usize::from(columns(width));
        let card = (width - GAP * (count - 1) as f32) / count as f32;
        let row = card * PAGE_HEIGHT / PAGE_WIDTH + 16.0 + FACTS + 40.0;
        let view = f32::from(window.viewport_size().height);
        let top = -f32::from(self.scroll.offset().y);
        for (index, resume) in found.iter().enumerate() {
            // A card far from the screen only keeps its place.
            let at = (index / count) as f32 * row;
            let near = at + row > top - view && at < top + view * 2.0;
            grid = grid.child(if near {
                self.grid_item(resume, is_latest(resume), cx)
                    .into_any_element()
            } else {
                div().h(px(row - 40.0)).into_any_element()
            });
        }
        grid.into_any_element()
    }

    fn no_match(&self, query: String, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        v_flex()
            .py(px(64.0))
            .gap(px(16.0))
            .items_center()
            .child(ui::brand(text::NO_MATCH, 18.0))
            .child(
                ui::labeled(
                    "create-query",
                    Look::Outline,
                    "plus",
                    text::create(&query),
                    cx,
                )
                .on_click(cx.listener(move |_, _, _, cx| {
                    cx.emit(LibraryEvent::Create(Some(query.clone())));
                })),
            )
    }

    fn empty(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let named = (self.library().profiles.len() > 1).then(|| self.profile_name());
        let body = if named.is_some() {
            text::EMPTY_PROFILE
        } else {
            text::EMPTY_BODY
        };
        v_flex()
            .flex_1()
            .py(px(64.0))
            .items_center()
            .justify_center()
            .child(fanned_pages())
            .child(ui::brand(text::empty_title(named.as_deref()), 24.0).mt(px(24.0)))
            .child(
                ui::muted(body, 14.0, cx)
                    .mt(px(8.0))
                    .max_w(px(448.0))
                    .text_center(),
            )
            .child(
                h_flex()
                    .mt(px(24.0))
                    .gap(px(8.0))
                    .child(
                        ui::labeled(
                            "start-sample",
                            Look::Primary,
                            "file-text",
                            text::START_SAMPLE,
                            cx,
                        )
                        .h(px(40.0))
                        .on_click(cx.listener(|_, _, _, cx| cx.emit(LibraryEvent::Create(None)))),
                    )
                    .child(
                        ui::labeled(
                            "browse-templates",
                            Look::Outline,
                            "squares-four",
                            text::BROWSE,
                            cx,
                        )
                        .h(px(40.0))
                        .on_click(cx.listener(|_, _, _, cx| cx.emit(LibraryEvent::Templates))),
                    ),
            )
            .child(
                v_flex()
                    .mt(px(40.0))
                    .items_center()
                    .gap(px(4.0))
                    .child(
                        div()
                            .text_size(px(14.0))
                            .font_weight(FontWeight::MEDIUM)
                            .child(text::RESTORE_TITLE),
                    )
                    .child(ui::muted(text::RESTORE_HINT, 14.0, cx))
                    .child(
                        ui::labeled(
                            "restore-empty",
                            Look::Outline,
                            "tray-arrow-up",
                            copy::shell::RESTORE,
                            cx,
                        )
                        .mt(px(12.0))
                        .disabled(self.busy())
                        .on_click(cx.listener(|this, _, window, cx| this.ask_import(window, cx))),
                    ),
            )
    }

    fn thanks(cx: &App) -> impl IntoElement + use<> {
        v_flex()
            .pt(px(32.0))
            .gap(px(12.0))
            .child(ui::brand(text::THANKS, 16.0))
            .child(
                h_flex()
                    .p(px(20.0))
                    .gap(px(20.0))
                    .justify_between()
                    .rounded(px(ui::RADIUS_XL))
                    .bg(theme::card(cx))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .child(ui::muted(text::THANKS_BODY, 14.0, cx).max_w(px(576.0))),
                    )
                    .child(
                        ui::labeled(
                            "contribute",
                            Look::Outline,
                            "github-mark",
                            text::CONTRIBUTE,
                            cx,
                        )
                        .on_click(|_, _, cx| cx.open_url(links::CONTRIBUTING)),
                    ),
            )
    }

    fn bad_files(&self, cx: &mut Context<Self>) -> Option<impl IntoElement + use<>> {
        let files = &self.library().bad_files;
        if files.is_empty() {
            return None;
        }
        let row = |(index, file): (usize, &BadFile)| {
            let path = file.path.clone();
            let name = path.file_name().unwrap_or_default().to_string_lossy();
            h_flex()
                .gap(px(12.0))
                .child(
                    v_flex()
                        .flex_1()
                        .min_w_0()
                        .child(div().truncate().text_size(px(14.0)).child(name.to_string()))
                        .child(ui::muted(problems::problem(&file.problem), 12.0, cx)),
                )
                .child(
                    ui::plain(("show-file", index), Look::Outline, text::SHOW_FILE, cx)
                        .on_click(move |_, _, cx| cx.reveal_path(&path)),
                )
        };
        Some(
            v_flex()
                .gap(px(12.0))
                .child(Alert::warning("bad-files", text::BAD_FILES_BODY).title(text::BAD_FILES))
                .children(files.iter().enumerate().map(row)),
        )
    }
}

impl Render for LibraryView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let resumes = self.resumes();
        let body = if let Some(error) = self.error.clone() {
            v_flex()
                .gap(px(12.0))
                .items_start()
                .child(Alert::error("load-failed", error).title(text::LOAD_FAILED))
                .child(
                    ui::plain("load-again", Look::Outline, text::TRY_AGAIN, cx)
                        .on_click(cx.listener(|this, _, _, cx| this.reload(cx))),
                )
                .into_any_element()
        } else if resumes.is_empty() {
            self.empty(cx).into_any_element()
        } else {
            v_flex()
                .gap(px(GAP))
                .child(self.toolbar(cx))
                .child(self.collection(&resumes, window, cx))
                .into_any_element()
        };
        let content = v_flex()
            .w_full()
            .min_h_full()
            .p(px(padding(self.room)))
            .gap(px(32.0))
            .children(self.bad_files(cx))
            .child(body)
            .child(div().flex_1())
            .child(Self::thanks(cx));
        div()
            .id("library")
            .size_full()
            .on_drop(cx.listener(|this, paths: &ExternalPaths, window, cx| {
                this.import(paths.paths(), window, cx);
            }))
            .relative()
            .child(
                div()
                    .id("library-scroll")
                    .size_full()
                    .overflow_y_scroll()
                    .track_scroll(&self.scroll)
                    .child(content),
            )
            .scrollbar(&self.scroll, ScrollbarAxis::Vertical)
    }
}
