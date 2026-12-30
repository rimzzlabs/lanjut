//! The template page: every preset by field of work, and one of them at full
//! size beside the others of its field.

mod drawer;
mod split;

use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::sync::Arc;

use gpui::{
    AppContext as _, Context, Entity, EventEmitter, FocusHandle, InteractiveElement as _,
    IntoElement, ParentElement as _, Render, ScrollHandle, StatefulInteractiveElement as _,
    Styled as _, Subscription, Task, Window, div, px,
};
use gpui_component::{
    scroll::{ScrollableElement as _, ScrollbarAxis},
    v_flex,
};
use lanjut_core::layout::{pages_on_screen, thumbnail};
use lanjut_core::model::Resume;
use lanjut_core::presets::{self, Field, Preset};
use lanjut_core::scene::Scene;

use crate::copy::templates as text;
use crate::drawer::Layer;
use crate::library::LibraryView;
use crate::tours::{self, steps::Spot};
use crate::{faces, page, tile, ui};

/// Below this window width the web app shows three columns.
const FOUR_COLUMNS: f32 = 1280.0;

pub enum TemplatesEvent {
    /// Starts a new résumé in a look.
    Use(Preset),
    /// Gives a saved résumé a look and opens it.
    Apply(String, Preset),
    Open(String),
}

/// What the pages show: a preset, on the sample person or on a saved résumé.
type Key = (Option<String>, String);

pub struct TemplatesView {
    library: Entity<LibraryView>,
    pub(crate) open: Option<Preset>,
    /// The saved résumé that the pages show. Without one they show the sample.
    source: Option<Rc<Resume>>,
    tiles: HashMap<Key, Arc<Scene>>,
    pages: Vec<Arc<Scene>>,
    gallery_scroll: ScrollHandle,
    list_scroll: ScrollHandle,
    page_scroll: ScrollHandle,
    list_focus: FocusHandle,
    drawing: Option<Task<()>>,
    paging: Option<Task<()>>,
    room: f32,
    /// The window has no room for the presets beside the pages.
    narrow: bool,
    layer: Layer,
    _library: Subscription,
}

impl EventEmitter<TemplatesEvent> for TemplatesView {}

impl TemplatesView {
    /// The samples follow the language of the app.
    pub fn read_words_again(&mut self, cx: &mut Context<Self>) {
        self.tiles.clear();
        self.draw(cx);
    }

    pub fn new(library: Entity<LibraryView>, cx: &mut Context<Self>) -> Self {
        let mut view = Self {
            open: None,
            source: None,
            tiles: HashMap::new(),
            pages: Vec::new(),
            gallery_scroll: ScrollHandle::new(),
            list_scroll: ScrollHandle::new(),
            page_scroll: ScrollHandle::new(),
            list_focus: cx.focus_handle(),
            drawing: None,
            paging: None,
            room: 0.0,
            narrow: false,
            layer: Layer::new(cx),
            _library: cx.observe(&library, |this: &mut Self, _, cx| this.follow(cx)),
            library,
        };
        view.draw_tiles(cx);
        view
    }

    pub fn set_room(&mut self, room: f32) {
        self.room = room;
    }

    pub fn is_drawn(&self) -> bool {
        self.drawing.is_none() && self.paging.is_none()
    }

    /// Keeps the chosen résumé as it is saved now, and lets go of one that is
    /// gone or in another profile.
    fn follow(&mut self, cx: &mut Context<Self>) {
        let Some(old) = &self.source else {
            return cx.notify();
        };
        let resumes = self.library.read(cx).resumes();
        let now = resumes.into_iter().find(|resume| resume.id == old.id);
        if now.as_ref() != Some(old) {
            self.show(now, cx);
        }
    }

    pub fn show(&mut self, source: Option<Rc<Resume>>, cx: &mut Context<Self>) {
        self.tiles.retain(|(of, _), _| of.is_none());
        self.source = source;
        self.draw(cx);
    }

    pub fn pick(&mut self, preset: Option<Preset>, cx: &mut Context<Self>) {
        if preset.map(|preset| preset.field) != self.open.map(|open| open.field) {
            self.list_scroll.set_offset(gpui::Point::default());
        }
        self.open = preset;
        self.draw(cx);
    }

    fn draw(&mut self, cx: &mut Context<Self>) {
        self.paging = None;
        if let Some(preset) = self.open {
            let resume = self.worn(preset, false);
            self.paging = Some(cx.spawn(async move |this, cx| {
                let scenes = cx
                    .background_spawn(async move { pages_on_screen(&resume, preset.layout) })
                    .await;
                this.update(cx, |this, cx| {
                    faces::load(&scenes, cx);
                    this.pages = scenes.into_iter().map(Arc::new).collect();
                    this.page_scroll.set_offset(gpui::Point::default());
                    this.paging = None;
                    cx.notify();
                })
                .ok();
            }));
        } else {
            self.pages.clear();
        }
        self.draw_tiles(cx);
        cx.notify();
    }

    /// The résumé that a page shows in a preset's look. A tile of a blank
    /// résumé keeps the sample, because every look of it is the same.
    fn worn(&self, preset: Preset, tile: bool) -> Resume {
        match &self.source {
            Some(resume) if !tile || !self.narrow && page::has_content(resume) => {
                let mut resume = Resume::clone(resume);
                preset.apply(&mut resume);
                resume
            }
            _ => preset.sample(crate::copy::language()),
        }
    }

    fn key(&self, preset: Preset) -> Key {
        let own = self.source.as_ref().map(|resume| resume.id.clone());
        (
            own.filter(|_| self.open.is_some() && !self.narrow),
            preset.id(),
        )
    }

    /// Lays the missing tiles out one after the other, away from the window's
    /// thread. The tiles on screen come first.
    fn draw_tiles(&mut self, cx: &mut Context<Self>) {
        let mut seen = HashSet::new();
        let shown = self.open.map(|open| open.field);
        let mut missing: Vec<_> = shown
            .into_iter()
            .chain(Field::ALL)
            .flat_map(presets::of_field)
            .filter(|preset| self.narrow || self.open.is_none() || shown == Some(preset.field))
            .map(|preset| (self.key(preset), preset))
            .filter(|(key, _)| !self.tiles.contains_key(key) && seen.insert(key.clone()))
            .map(|(key, preset)| (key, preset, self.worn(preset, true)))
            .collect();
        if missing.is_empty() {
            self.drawing = None;
            return;
        }
        missing.reverse();
        self.drawing = Some(cx.spawn(async move |this, cx| {
            while let Some((key, preset, resume)) = missing.pop() {
                let first = cx
                    .background_spawn(async move { thumbnail(&resume, preset.layout) })
                    .await;
                let shown = this.update(cx, |this, cx| {
                    this.tiles.insert(key, Arc::new(first));
                    cx.notify();
                });
                if shown.is_err() {
                    return;
                }
            }
            this.update(cx, |this, _| this.drawing = None).ok();
        }));
    }

    pub fn scroll_to_top(&self, cx: &mut Context<Self>) {
        self.gallery_scroll.scroll_to_top_of_item(0);
        cx.notify();
    }

    fn section(&self, field: Field, columns: u16, cx: &mut Context<Self>) -> impl IntoElement {
        let (title, body) = text::field(field);
        let first = field == Field::ALL[0];
        let tiles: Vec<_> = presets::of_field(field)
            .enumerate()
            .map(|(index, preset)| {
                let scene = self.tiles.get(&(None, preset.id())).cloned();
                let is_first = first && index == 0;
                tile::tile(
                    gpui::SharedString::from(preset.id()),
                    text::preset_name(&preset),
                    scene,
                    None,
                    cx,
                )
                .aria_label(text::preview_of(&text::preset_name(&preset)))
                .tab_index(0)
                .focus_visible(|this| this.shadow(ui::focus_ring(cx)))
                .on_click(cx.listener(move |this, _, _, cx| this.pick(Some(preset), cx)))
                .relative()
                .children(is_first.then(|| tours::mark(Spot::TemplateTry)))
            })
            .collect();
        v_flex()
            .gap(px(20.0))
            .child(
                v_flex()
                    .relative()
                    .children(first.then(|| tours::mark(Spot::TemplateList)))
                    .gap(px(4.0))
                    .child(ui::brand(title, 20.0).line_height(px(28.0)))
                    .child(ui::muted(body, 14.0, cx)),
            )
            .child(
                div()
                    .grid()
                    .grid_cols(columns)
                    .gap_x(px(if columns == 4 { 24.0 } else { 20.0 }))
                    .gap_y(px(28.0))
                    .children(tiles),
            )
    }

    fn gallery(&self, window: &Window, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let columns = if f32::from(window.viewport_size().width) < FOUR_COLUMNS {
            3
        } else {
            4
        };
        let sections: Vec<_> = Field::ALL
            .into_iter()
            .map(|field| self.section(field, columns, cx).into_any_element())
            .collect();
        div()
            .relative()
            .size_full()
            .child(
                div()
                    .id("gallery")
                    .size_full()
                    .overflow_y_scroll()
                    .track_scroll(&self.gallery_scroll)
                    .child(
                        div().p(px(32.0)).child(
                            v_flex()
                                .w_full()
                                .max_w(px(1280.0))
                                .mx_auto()
                                .gap(px(56.0))
                                .children(sections),
                        ),
                    ),
            )
            .scrollbar(&self.gallery_scroll, ScrollbarAxis::Vertical)
    }
}

impl Render for TemplatesView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.settle_width(window, cx);
        let view = match self.open {
            Some(preset) if !self.narrow => self.split(preset, window, cx).into_any_element(),
            _ => self.gallery(window, cx).into_any_element(),
        };
        div().size_full().child(view)
    }
}
