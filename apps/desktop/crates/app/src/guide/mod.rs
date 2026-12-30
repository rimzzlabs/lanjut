//! The guides of the web app: the list, and the page of one guide.

mod article;
mod list;
mod sample;
mod text;

use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;

use gpui::{
    AnyElement, AppContext as _, Context, Entity, EventEmitter, FocusHandle,
    InteractiveElement as _, IntoElement, KeyDownEvent, ParentElement as _, Render, ScrollHandle,
    SharedString, StatefulInteractiveElement as _, Styled as _, Task, Window, div, px,
};
use gpui_component::scroll::{ScrollableElement as _, ScrollbarAxis};
use lanjut_core::guide::{self, Block, Cover, Guide, Link, Part, Words};
use lanjut_core::layout::thumbnail;
use lanjut_core::model::sample;
use lanjut_core::presets::Preset;
use lanjut_core::scene::Scene;
use lanjut_core::templates::Template;

use crate::copy;
use crate::create::Start;
use crate::feedback::outside;
use crate::workspace::{Page, Workspace};
use sample::SampleView;

/// The page that peeks into the card at the end of a guide.
const PEEK: &str = "awal";
/// From this width the list "On this page" has a column of its own.
const RAIL: f32 = 1024.0;

pub enum GuideEvent {
    /// The template page, with this layout open.
    Templates(Option<Template>),
    Create,
    /// Another page of the app, by its path on the web.
    Page(String),
}

pub struct GuideView {
    words: &'static Words,
    guides: Vec<Rc<Guide>>,
    open: Option<usize>,
    /// The first page of the sample résumé in each template that shows.
    tiles: HashMap<String, Arc<Scene>>,
    /// The sample résumé as plain text, whole and for a cover.
    plain: SharedString,
    cover: SharedString,
    /// The sample that is open at full size.
    sample: Option<Entity<SampleView>>,
    list_scroll: ScrollHandle,
    page_scroll: ScrollHandle,
    focus: FocusHandle,
    /// Another page shows since the last frame, so the focus goes to it.
    arrives: bool,
    drawing: Option<Task<()>>,
    room: f32,
}

impl EventEmitter<GuideEvent> for GuideView {}

impl GuideView {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let mut view = Self {
            words: guide::words(copy::language()),
            guides: guide::guides(copy::language())
                .into_iter()
                .map(Rc::new)
                .collect(),
            open: None,
            tiles: HashMap::new(),
            plain: guide::sample_text(copy::language()).into(),
            cover: guide::cover_text(copy::language()).into(),
            sample: None,
            list_scroll: ScrollHandle::new(),
            page_scroll: ScrollHandle::new(),
            focus: cx.focus_handle(),
            arrives: true,
            drawing: None,
            room: 0.0,
        };
        view.draw_tiles(cx);
        view
    }

    /// The guide that is open stays open in another language.
    pub fn read_words_again(&mut self, cx: &mut Context<Self>) {
        let (open, sample) = (self.open, self.sample.take());
        drop(sample);
        *self = Self {
            open,
            focus: self.focus.clone(),
            arrives: false,
            ..Self::new(cx)
        };
        cx.notify();
    }

    pub fn is_drawn(&self, cx: &gpui::App) -> bool {
        let sample = self.sample.as_ref();
        self.drawing.is_none() && sample.is_none_or(|sample| sample.read(cx).is_drawn())
    }

    /// The slug of the guide that is open.
    pub fn shown(&self) -> Option<&str> {
        Some(&self.guides[self.open?].slug)
    }

    /// How far the guide that is open is scrolled down.
    pub fn scrolled(&self) -> gpui::Pixels {
        -self.page_scroll.offset().y
    }

    /// Every template that a cover, a gallery, or the last card shows.
    fn templates(&self) -> Vec<String> {
        let mut ids = vec![PEEK.to_owned()];
        for guide in &self.guides {
            if let Cover::Page(id) = guide.cover {
                ids.push(id.into());
            }
            for part in &guide.parts {
                if let Part::Samples(samples) = part {
                    ids.extend(samples.iter().map(|sample| sample.id.clone()));
                }
            }
        }
        ids.sort();
        ids.dedup();
        ids
    }

    fn draw_tiles(&mut self, cx: &mut Context<Self>) {
        let resume = sample(copy::language(), "");
        let ids = self.templates();
        self.drawing = Some(cx.spawn(async move |this, cx| {
            for id in ids {
                let Some(template) = Template::parse(&id) else {
                    continue;
                };
                let resume = resume.clone();
                let first = cx
                    .background_spawn(async move { thumbnail(&resume, template) })
                    .await;
                let shown = this.update(cx, |this, cx| {
                    this.tiles.insert(id, Arc::new(first));
                    cx.notify();
                });
                if shown.is_err() {
                    return;
                }
            }
            this.update(cx, |this, cx| {
                this.drawing = None;
                cx.notify();
            })
            .ok();
        }));
    }

    /// Goes to a guide and a heading in it, or to the list.
    pub fn show(&mut self, slug: Option<&str>, heading: Option<&str>, cx: &mut Context<Self>) {
        let open = slug.and_then(|slug| self.guides.iter().position(|guide| guide.slug == slug));
        if open != self.open {
            self.page_scroll = ScrollHandle::new();
            self.arrives = true;
        }
        self.open = open;
        if let Some(heading) = heading {
            self.scroll_to(heading, cx);
        }
        cx.notify();
    }

    fn scroll_to(&mut self, heading: &str, cx: &mut Context<Self>) {
        let Some(guide) = self.open.map(|at| self.guides[at].clone()) else {
            return;
        };
        let place = article::items(&guide).iter().position(
            |item| matches!(item, article::Item::Block(Block::Heading { id, .. }) if id == heading),
        );
        if let Some(place) = place {
            self.page_scroll.scroll_to_top_of_item(place);
            cx.notify();
        }
    }

    /// The keys that scroll a page in a browser.
    fn scroll_by_key(&mut self, event: &KeyDownEvent, cx: &mut Context<Self>) {
        const LINE: gpui::Pixels = px(40.0);
        let scroll = match self.open {
            Some(_) => &self.page_scroll,
            None => &self.list_scroll,
        };
        let (page, lowest) = (scroll.bounds().size.height * 0.9, scroll.max_offset().y);
        let keys = &event.keystroke;
        if keys.modifiers.modified() {
            return;
        }
        let mut offset = scroll.offset();
        offset.y = match keys.key.as_str() {
            "down" => offset.y - LINE,
            "up" => offset.y + LINE,
            "pagedown" => offset.y - page,
            "pageup" => offset.y + page,
            "home" => px(0.0),
            "end" => -lowest,
            _ => return,
        }
        .max(-lowest)
        .min(px(0.0));
        scroll.set_offset(offset);
        cx.stop_propagation();
        cx.notify();
    }

    pub fn follow(&mut self, link: &Link, cx: &mut Context<Self>) {
        match link {
            Link::Guides => self.show(None, None, cx),
            Link::Guide(slug, heading) => self.show(Some(slug), heading.as_deref(), cx),
            Link::Heading(heading) => self.scroll_to(heading, cx),
            Link::Templates(id) => {
                let template = id.as_deref().and_then(Template::parse);
                cx.emit(GuideEvent::Templates(template));
            }
            Link::Page(path) => cx.emit(GuideEvent::Page(path.clone())),
            Link::Site(path) => outside::open(&format!("{}{path}", outside::SITE), cx),
            Link::Web(address) => outside::open(address, cx),
        }
    }
}

impl Render for GuideView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if std::mem::take(&mut self.arrives) {
            self.focus.focus(window, cx);
        }
        let guide = self.open.map(|at| self.guides[at].clone());
        let (id, scroll) = match &guide {
            Some(guide) => (guide.slug.clone(), self.page_scroll.clone()),
            None => ("guides".into(), self.list_scroll.clone()),
        };
        let children: Vec<AnyElement> = match &guide {
            Some(guide) => self.article(guide, cx),
            None => self.list(cx),
        };
        let rail = guide.filter(|_| self.room >= RAIL);
        let rail = rail.and_then(|guide| self.rail(&guide, cx));
        div()
            .size_full()
            .flex()
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .child(
                        div()
                            .id(SharedString::from(id))
                            .size_full()
                            .flex()
                            .flex_col()
                            .overflow_y_scroll()
                            .track_scroll(&scroll)
                            .track_focus(&self.focus)
                            .on_key_down(cx.listener(|this, event: &KeyDownEvent, _, cx| {
                                this.scroll_by_key(event, cx);
                            }))
                            .children(children),
                    )
                    .scrollbar(&scroll, ScrollbarAxis::Vertical),
            )
            .children(rail)
    }
}

/// One part of a page, as wide as a column of text.
fn column(width: f32, above: f32) -> gpui::Div {
    div()
        .flex_none()
        .w_full()
        .max_w(px(width + 64.0))
        .mx_auto()
        .px(px(32.0))
        .pt(px(above))
}

impl Workspace {
    /// Goes to the guides. The link of the page that is open leads back to the
    /// list, and from another page the guide is as the person left it.
    pub fn show_guide(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.settle(cx);
        match &self.guide {
            None => {
                let view = cx.new(GuideView::new);
                cx.subscribe_in(&view, window, Self::on_guide).detach();
                self.guide = Some(view);
            }
            Some(view) if self.page == Page::Guide => {
                view.update(cx, |view, cx| view.show(None, None, cx));
            }
            Some(view) => view.update(cx, |view, _| view.arrives = true),
        }
        self.page = Page::Guide;
        cx.notify();
    }

    fn on_guide(
        &mut self,
        _: &Entity<GuideView>,
        event: &GuideEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event {
            GuideEvent::Create => self.create(Start::Sample, None, None, window, cx),
            GuideEvent::Templates(template) => {
                self.show_templates(window, cx);
                if let (Some(view), Some(template)) = (&self.templates, *template) {
                    let preset = Preset::plain(template);
                    view.update(cx, |view, cx| view.pick(Some(preset), cx));
                }
            }
            GuideEvent::Page(path) if path.starts_with("/feedback") => {
                self.show_feedback(window, cx);
            }
            GuideEvent::Page(_) => self.close(window, cx),
        }
    }

    pub(crate) fn guide_page(&self, room: f32, cx: &mut Context<Self>) -> Option<AnyElement> {
        let view = self.guide.clone()?;
        view.update(cx, |view, _| view.room = room);
        Some(view.into_any_element())
    }
}
