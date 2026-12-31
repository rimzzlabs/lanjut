//! How the library looks: the search and the views, the résumés as a grid or a
//! list, and the page with no résumé.

use std::sync::Arc;

use gpui::{
    Anchor, AnyElement, App, Context, Div, ExternalPaths, FontWeight, InteractiveElement as _,
    IntoElement, ParentElement as _, Render, SharedString, StatefulInteractiveElement as _,
    Styled as _, Window, div, point, prelude::FluentBuilder as _, px,
};
use gpui_component::{
    ActiveTheme as _, h_flex,
    scroll::{ScrollableElement as _, ScrollbarAxis},
    v_flex,
};
use lanjut_core::layout::{PAGE_HEIGHT, PAGE_WIDTH};
use lanjut_core::model::Resume;
use lanjut_core::search::ranked;
use lanjut_core::store::BadFile;
use lanjut_core::templates::Template;

use crate::bar;
use crate::copy::library as text;
use crate::flight::{self, Place, Skin};
use crate::glow::glow;
use crate::leaving::fades;
use crate::library::{Card, LibraryEvent, LibraryView, shown_title};
use crate::menu::{self, Menu, Row};
use crate::notice::Notice;
use crate::settle::places;
use crate::sheet::sheet;
use crate::shell::BAR;
use crate::splash;
use crate::titlebar::STRIP;
use crate::tours::{self, steps::Spot};
use crate::ui::{self, Look};
use crate::word::Word;
use crate::{icons, motion, moving, problems, when};

const GAP: f32 = 24.0;
/// The height of the name, the facts, and the readiness under a page.
const FACTS: f32 = 60.0;
/// The height of a row of the list with the gap under it.
const LIST_ROW: f32 = 82.2;

/// As in the web app: the columns follow the width that the list has.
fn columns(width: f32) -> u16 {
    match width {
        ..672.0 => 2,
        ..896.0 => 3,
        ..1408.0 => 4,
        _ => 5,
    }
}

pub fn padding(room: f32) -> f32 {
    if room < 720.0 { 24.0 } else { 32.0 }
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

/// The shape of the line shows until the number is measured, as on the web.
fn ready_line(percent: Option<u32>, cx: &App) -> Div {
    let line = h_flex().h(px(16.0)).gap(px(6.0));
    let Some(percent) = percent else {
        let block = div().flex_none().bg(cx.theme().muted);
        return line.child(block.size(px(16.0)).rounded_full()).child(
            div()
                .h(px(12.0))
                .w(px(64.0))
                .rounded(px(ui::RADIUS_MD))
                .bg(cx.theme().muted),
        );
    };
    line.child(crate::ring::progress_ring(percent, 16.0, cx))
        .child(ui::muted(text::ready(percent), 12.0, cx))
}

impl LibraryView {
    fn view_menu(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let view = cx.entity();
        let button = bar::labeled("view", Look::Outline, "sliders-horizontal", text::VIEW, cx);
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
            let layouts = [
                (text::GRID, "squares-four", false),
                (text::LIST, "list-bullets", true),
            ];
            let layout = layouts.map(|(label, icon, as_list)| {
                let view = view.clone();
                menu::item(label, move |window, cx| {
                    view.update(cx, |view, cx| view.set_list(as_list, window, cx));
                })
                .icon(icon)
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
            .child(tours::marked(
                Spot::Create,
                bar::labeled("new", Look::Primary, "plus", text::NEW, cx)
                    .on_click(cx.listener(|_, _, _, cx| cx.emit(LibraryEvent::Create(None)))),
            ))
    }

    /// The menu is not a part of the item that opens.
    fn menu(&self, resume: &Arc<Resume>, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        div()
            .id("actions")
            .on_click(|_, _, cx| cx.stop_propagation())
            .child(self.actions(resume, cx))
    }

    fn actions(&self, resume: &Arc<Resume>, cx: &mut Context<Self>) -> impl IntoElement + use<> {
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
            let item = |label: Word, icon: &'static str, act: Act| {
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

    /// The page of a résumé. Its place is empty while the page is on the desk
    /// or on its way.
    fn sheet(card: &Card, resume: &Resume, cx: &App) -> Div {
        let place = Place::Card(resume.id.clone());
        let skin = Skin {
            radius: 3.0,
            border: None,
            shadows: ui::paper_shadows(),
        };
        let paper = ui::paper(sheet(card.first.clone(), px(3.0).into(), cx));
        let paper = paper.when(flight::is_away(&place, cx), |this| this.opacity(0.0));
        div()
            .relative()
            .w_full()
            .child(paper)
            .child(flight::spot(place, skin))
    }

    /// The whole item opens its résumé, as the stretched link of the web does.
    /// The title in it is the button of the keyboard.
    fn opens(item: Div, resume: &Resume, cx: &mut Context<Self>) -> gpui::Stateful<Div> {
        let id = resume.id.clone();
        item.id(SharedString::from(format!("open-{id}")))
            .cursor_pointer()
            .on_click(cx.listener(move |_, _, _, cx| {
                cx.emit(LibraryEvent::Open(id.clone()));
            }))
    }

    fn name_line(&self, resume: &Arc<Resume>, latest: bool, cx: &mut Context<Self>) -> Div {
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
                // The item around it hears the same press.
                cx.stop_propagation();
                cx.emit(LibraryEvent::Open(id.clone()));
            }));
        h_flex()
            .min_w_0()
            .gap(px(8.0))
            .child(name)
            .when(latest, |this| this.child(latest_mark(cx)))
    }

    fn facts(&self, resume: &Arc<Resume>, cx: &App) -> Div {
        let template = Template::name_of(&resume.template_id);
        let letters = self.library().letters_of(&resume.id).len();
        let facts = text::facts(&template, letters, &when::since(&resume.updated_at));
        // Only the name of the template gives way in a narrow card.
        let facts = facts.into_iter().enumerate().map(|(index, fact)| {
            h_flex()
                .gap(px(6.0))
                .when(index == 0, |this| this.min_w_0())
                .when(index > 0, |this| this.flex_none().child("·"))
                .child(div().min_w_0().truncate().child(fact))
        });
        h_flex()
            .min_w_0()
            .gap(px(6.0))
            .text_size(px(12.0))
            .line_height(px(16.0))
            .text_color(cx.theme().muted_foreground)
            .children(facts)
    }

    fn grid_item(
        &mut self,
        resume: &Arc<Resume>,
        latest: bool,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let card = self.card(resume, cx);
        let item = v_flex()
            .min_w_0()
            .h_full()
            .gap(px(16.0))
            .child(Self::sheet(&card, resume, cx))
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
                            .child(self.facts(resume, cx))
                            .child(ready_line(card.ready, cx)),
                    )
                    .child(div().mt(px(-6.0)).mr(px(-6.0)).child(self.menu(resume, cx))),
            );
        Self::opens(item, resume, cx)
    }

    fn list_item(
        &mut self,
        resume: &Arc<Resume>,
        latest: bool,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let card = self.card(resume, cx);
        let item = h_flex()
            .gap(px(16.0))
            .p(px(8.0))
            .pr(px(12.0))
            .rounded(px(ui::RADIUS_XL))
            .relative()
            .child(glow("row-glow", cx.theme().muted.opacity(0.6)).radius(ui::RADIUS_XL))
            .child(
                div()
                    .w(px(44.0))
                    .flex_none()
                    .child(Self::sheet(&card, resume, cx)),
            )
            .child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .gap(px(4.0))
                    .child(self.name_line(resume, latest, cx))
                    .child(self.facts(resume, cx)),
            )
            .child(
                div()
                    .w(px(128.0))
                    .flex_none()
                    .child(ready_line(card.ready, cx)),
            )
            .child(self.menu(resume, cx));
        Self::opens(item, resume, cx)
    }

    /// The résumés that the search leaves, in the order that shows.
    pub(crate) fn found(&self, resumes: &[Arc<Resume>], cx: &App) -> Vec<Arc<Resume>> {
        let query = self.search.read(cx).value().trim().to_string();
        let mut found = ranked(resumes.to_vec(), &query, |resume| shown_title(resume));
        if self.by_name {
            found.sort_by_key(|resume| shown_title(resume).to_lowercase());
        }
        found
    }

    /// How many cards a row of the grid has, and its height with the gap.
    fn rows_of_grid(&self) -> (usize, f32) {
        let width = 2.0f32.mul_add(-padding(self.room), self.room);
        let count = usize::from(columns(width));
        let card = (width - GAP * (count - 1) as f32) / count as f32;
        let row = card * PAGE_HEIGHT / PAGE_WIDTH + 16.0 + FACTS + 40.0;
        (count, row)
    }

    /// Scrolls the page of a résumé into view. False means that the résumé is
    /// not in the list that shows.
    pub(crate) fn reveal(&self, id: &str, window: &Window, cx: &App) -> bool {
        let found = self.found(&self.resumes(), cx);
        let Some(at) = found.iter().position(|resume| resume.id == id) else {
            return false;
        };
        let (count, row, space) = if self.list {
            (1, LIST_ROW, 4.0)
        } else {
            let (count, row) = self.rows_of_grid();
            (count, row, 40.0)
        };
        let start = padding(self.room) + 36.0 + GAP + (at / count) as f32 * row;
        let end = start + row - space;
        let room = f32::from(window.viewport_size().height) - STRIP - BAR;
        let offset = self.scroll.offset();
        let top = -f32::from(offset.y);
        let next = if start - GAP < top {
            start - GAP
        } else if end + GAP > top + room {
            end + GAP - room
        } else {
            return true;
        };
        self.scroll.set_offset(point(offset.x, px(-next.max(0.0))));
        true
    }

    /// Puts the card that goes back into its place. Gives its id, and how much
    /// of it still shows.
    fn with_leaving(
        &mut self,
        found: &mut Vec<Arc<Resume>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<(String, f32)> {
        let leaving = self.leaving.clone()?;
        let id = leaving.item.id.clone();
        // The undo can bring it back before it is away.
        let is_back = found.iter().any(|resume| resume.id == id);
        let share = (!is_back).then(|| leaving.join(&id, found, window, cx));
        let share = share.flatten();
        if share.is_none() {
            self.leaving = None;
        }
        Some((id, share?))
    }

    fn collection(
        &mut self,
        resumes: &[Arc<Resume>],
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let latest = resumes.first().map(|resume| resume.id.clone());
        let mut found = self.found(resumes, cx);
        let gone = self.with_leaving(&mut found, window, cx);
        let share = |id: &str| gone.as_ref().filter(|gone| gone.0 == id).map(|gone| gone.1);
        let words = moving::entrance("no-match", &found.is_empty(), false, window, cx).opacity();
        if found.is_empty() {
            let query = self.search.read(cx).value().trim().to_string();
            let words = self.no_match(query, cx).opacity(words);
            return words.into_any_element();
        }
        let is_latest = |resume: &Resume| Some(&resume.id) == latest.as_ref();
        if self.list {
            let places = places("list-places", false, window, cx);
            let mut list = v_flex()
                .relative()
                .mx(px(-8.0))
                .gap(px(4.0))
                .child(places.frame(false));
            for (index, resume) in found.iter().enumerate() {
                let item = self.list_item(resume, is_latest(resume), cx);
                let item = splash::rise(div().w_full(), 2 + index, cx).child(item);
                let item = fades(item, share(&resume.id));
                list = list.child(places.item(resume.id.clone(), item, window, cx));
            }
            return list.into_any_element();
        }
        let width = 2.0f32.mul_add(-padding(self.room), self.room);
        let places = places("grid-places", false, window, cx);
        let mut grid = div()
            .relative()
            .grid()
            .grid_cols(columns(width))
            .gap_x(px(GAP))
            .gap_y(px(40.0))
            .child(places.frame(false));
        let (count, row) = self.rows_of_grid();
        let view = f32::from(window.viewport_size().height);
        let top = -f32::from(self.scroll.offset().y);
        for (index, resume) in found.iter().enumerate() {
            // A card far from the screen only keeps its place.
            let at = (index / count) as f32 * row;
            let near = at + row > top - view && at < top + view * 2.0;
            let item = if near {
                let item = self.grid_item(resume, is_latest(resume), cx);
                splash::rise(div().w_full(), 2 + index, cx).child(item)
            } else {
                div().h(px(row - 40.0))
            };
            let item = fades(item, share(&resume.id));
            grid = grid.child(places.item(resume.id.clone(), item, window, cx));
        }
        grid.into_any_element()
    }

    fn no_match(&self, query: String, cx: &mut Context<Self>) -> gpui::Div {
        v_flex()
            .py(px(48.0))
            .items_center()
            .child(ui::empty_mark("magnifying-glass", cx))
            .child(ui::title(text::NO_MATCH, 18.0).mt(px(16.0)))
            .child(
                ui::muted(format!("“{query}”"), 14.0, cx)
                    .mt(px(8.0))
                    .max_w(px(576.0))
                    .line_height(px(22.75))
                    .truncate(),
            )
            .child(
                ui::labeled(
                    "create-query",
                    Look::Primary,
                    "file-plus",
                    text::create(&query),
                    cx,
                )
                .mt(px(16.0))
                .max_w(px(240.0))
                .on_click(cx.listener(move |_, _, _, cx| {
                    cx.emit(LibraryEvent::Create(Some(query.clone())));
                })),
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
                .child(Notice::warning("bad-files", text::BAD_FILES_BODY).title(text::BAD_FILES))
                .children(files.iter().enumerate().map(row)),
        )
    }
}

impl Render for LibraryView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        flight::forget(|place| matches!(place, Place::Card(_)), cx);
        let resumes = self.resumes();
        let is_empty = resumes.is_empty() && self.leaving.is_none();
        let shown = moving::entrance("library-body", &is_empty, false, window, cx).opacity();
        let body = if let Some(error) = self.error.clone() {
            v_flex()
                .gap(px(12.0))
                .items_start()
                .child(Notice::error("load-failed", error).title(text::LOAD_FAILED))
                .child(
                    ui::plain("load-again", Look::Outline, text::TRY_AGAIN, cx)
                        .on_click(cx.listener(|this, _, _, cx| this.reload(cx))),
                )
                .into_any_element()
        } else if is_empty {
            splash::rise(div().w_full(), 2, cx)
                .child(self.empty(cx))
                .into_any_element()
        } else {
            v_flex()
                .gap(px(GAP))
                .child(splash::rise(div().w_full(), 1, cx).child(self.toolbar(cx)))
                .child({
                    let view = moving::entrance("grid-or-list", &self.list, false, window, cx);
                    let off = motion::distance(8.0, view.share(), cx);
                    let items = self.collection(&resumes, window, cx);
                    div()
                        .relative()
                        .top(px(off.round()))
                        .opacity(view.opacity())
                        .child(items)
                })
                .into_any_element()
        };
        let content = v_flex()
            .w_full()
            .min_h_full()
            .p(px(padding(self.room)))
            .gap(px(32.0))
            .children(self.bad_files(cx))
            .child(div().w_full().opacity(shown).child(body))
            .child(div().flex_1())
            .child(splash::rise(div().w_full(), 8, cx).child(Self::thanks(cx)));
        div()
            .id("library")
            .size_full()
            // A backup drops on a device with nothing saved, as in the web app.
            // A library that was not read may hold something.
            .when(self.is_new() && self.error.is_none(), |this| {
                this.on_drop(cx.listener(|this, paths: &ExternalPaths, window, cx| {
                    if let Some(path) = paths.paths().first() {
                        this.import(path, window, cx);
                    }
                }))
            })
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
