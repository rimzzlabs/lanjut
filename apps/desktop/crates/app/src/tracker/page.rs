//! The page of the job tracker: the search, the stage, and the cards.

use gpui::{
    Anchor, App, AppContext as _, Context, Entity, EventEmitter, InteractiveElement as _,
    IntoElement, ParentElement as _, Render, ScrollHandle, StatefulInteractiveElement as _,
    Styled as _, Subscription, Window, div, prelude::FluentBuilder as _, px,
};
use gpui_component::{
    h_flex,
    input::{InputEvent, InputState},
    scroll::{ScrollableElement as _, ScrollbarAxis},
    v_flex,
};
use lanjut_core::application::{Application, Stage, count_at, filtered};

use super::{card, stage_icon};
use crate::bar;
use crate::copy::tracker as text;
use crate::leaving::{Leaving, fades};
use crate::library::{LibraryView, shown_title};
use crate::library_view::padding;
use crate::menu::{self, Menu, Row};
use crate::moving;
use crate::notice::Notice;
use crate::settle::places;
use crate::ui::{self, Look};

const GAP: f32 = 12.0;
/// The least width of a card.
const CARD: f32 = 416.0;

/// The person chose the Indonesian "Wawancara" of the web for an interview. The
/// filter needs this much more room than the other buttons have to show it.
pub const WIDER: f32 = 3.0;

/// What the filter says. It is as wide as its choice, also in English, and its
/// limit goes by the widest one.
pub fn filter_says(stage: Option<Stage>) -> bar::Says {
    let name = stage.map_or(text::ALL, text::stage);
    let choices = std::iter::once(text::ALL).chain(Stage::ALL.map(text::stage));
    bar::Says::from(name).among(choices).wider(WIDER)
}

pub enum TrackerEvent {
    /// Opens an application, or a new one.
    Open(Option<String>),
}

pub struct TrackerView {
    library: Entity<LibraryView>,
    pub search: Entity<InputState>,
    pub stage: Option<Stage>,
    room: f32,
    /// The cards of the last frame, in their order.
    drawn: Vec<String>,
    scroll: ScrollHandle,
    _search: Subscription,
    _library: Subscription,
}

impl EventEmitter<TrackerEvent> for TrackerView {}

/// As many equal columns as fit, but no empty one.
fn columns(width: f32, count: usize) -> u16 {
    let fit = ((width + GAP) / (CARD + GAP)).floor().max(1.0) as usize;
    fit.min(count).clamp(1, 12) as u16
}

impl TrackerView {
    /// The app shows another language.
    pub fn read_words_again(&self, window: &mut Window, cx: &mut Context<Self>) {
        self.search.update(cx, |search, cx| {
            search.set_placeholder(text::SEARCH, window, cx);
        });
        cx.notify();
    }

    pub fn new(library: Entity<LibraryView>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let search = cx.new(|cx| InputState::new(window, cx).placeholder(text::SEARCH));
        Self {
            _search: cx.subscribe(&search, |_, _, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    cx.notify();
                }
            }),
            _library: cx.observe(&library, |_, _, cx| cx.notify()),
            search,
            library,
            stage: None,
            room: 0.0,
            drawn: Vec::new(),
            scroll: ScrollHandle::new(),
        }
    }

    pub fn set_room(&mut self, room: f32) {
        self.room = room;
    }

    fn stage_menu(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let says = filter_says(self.stage);
        let button = bar::labeled("stage", Look::Outline, "funnel-simple", says, cx);
        let view = cx.entity();
        let rows = move |cx: &App| {
            let this = view.read(cx);
            let (chosen, all) = (this.stage, this.library.read(cx).applications());
            let choices = std::iter::once(None).chain(Stage::ALL.map(Some));
            let choices = choices.map(|stage| {
                let view = view.clone();
                let count = stage.map_or(all.len(), |stage| count_at(&all, stage));
                menu::item(stage.map_or(text::ALL, text::stage), move |_, cx| {
                    view.update(cx, |view, cx| {
                        view.stage = stage;
                        cx.notify();
                    });
                })
                .icon(stage.map_or("stack", stage_icon))
                .end(count.to_string())
                .checked(stage == chosen)
                .stays()
                .into()
            });
            std::iter::once(Row::Label(text::STAGE.into()))
                .chain(choices)
                .collect()
        };
        Menu::new("stage-menu", button, rows)
            .anchor(Anchor::TopRight, 4.0)
            .least(192.0)
    }

    fn toolbar(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        h_flex()
            .w_full()
            .gap(px(8.0))
            .child(
                div().flex_1().min_w_0().child(
                    div().max_w(px(384.0)).child(
                        ui::field(&self.search, text::SEARCH, cx)
                            .prefix(ui::quiet_icon("magnifying-glass", cx)),
                    ),
                ),
            )
            .child(self.stage_menu(cx))
            .child(
                bar::labeled("new-application", Look::Primary, "plus", text::NEW, cx)
                    .takes_focus()
                    .on_click(cx.listener(|_, _, _, cx| cx.emit(TrackerEvent::Open(None)))),
            )
    }

    /// Puts a deleted card back where it was, until it is away.
    fn with_leaving(
        &self,
        found: &mut Vec<Application>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<(String, f32)> {
        let leaving = self.library.read(cx).leaving_job.clone()?;
        let id = leaving.item.id.clone();
        let at = self.drawn.iter().position(|drawn| *drawn == id);
        let is_back = found.iter().any(|application| application.id == id);
        let share = at.filter(|_| !is_back).and_then(|at| {
            let leaving = Leaving { at, ..leaving };
            leaving.join(&id, found, window, cx)
        });
        if share.is_none() {
            self.library
                .update(cx, |library, _| library.leaving_job = None);
        }
        Some((id, share?))
    }

    fn cards(
        &mut self,
        all: &[Application],
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> gpui::Div {
        let query = self.search.read(cx).value().trim().to_string();
        let mut found: Vec<Application> = filtered(all, self.stage, &query)
            .into_iter()
            .cloned()
            .collect();
        let gone = self.with_leaving(&mut found, window, cx);
        let share = |id: &str| gone.as_ref().filter(|gone| gone.0 == id).map(|gone| gone.1);
        self.drawn = found.iter().map(|item| item.id.clone()).collect();
        let words = moving::entrance("no-job", &found.is_empty(), false, window, cx).opacity();
        if found.is_empty() {
            let line = if query.is_empty() {
                text::NONE_AT_STAGE.into()
            } else {
                text::no_match(&query)
            };
            return ui::muted(line, 14.0, cx)
                .py(px(40.0))
                .text_center()
                .opacity(words);
        }
        let width = 2.0f32.mul_add(-padding(self.room), self.room);
        let places = places("job-places", false, window, cx);
        let resumes = &self.library.read(cx).library().resumes;
        let cards = found.iter().map(|application| {
            let key = application.id.clone();
            let sent = resumes
                .iter()
                .find(|resume| Some(&resume.id) == application.resume_id.as_ref())
                .map(|resume| shown_title(resume).to_owned());
            let (view, id) = (cx.weak_entity(), application.id.clone());
            let open = move |_: &mut Window, cx: &mut App| {
                view.update(cx, |_, cx| cx.emit(TrackerEvent::Open(Some(id.clone()))))
                    .ok();
            };
            let card = card::card(application, sent, open, cx);
            let card = fades(div().child(card), share(&key));
            places.item(key, card, window, cx)
        });
        let cards: Vec<_> = cards.collect();
        div()
            .relative()
            .child(places.frame(false))
            .grid()
            .grid_cols(columns(width, cards.len()))
            .gap(px(GAP))
            .children(cards)
    }
}

fn nothing(cx: &App) -> gpui::Div {
    v_flex()
        .py(px(80.0))
        .items_center()
        .child(ui::empty_mark("kanban", cx))
        .child(ui::title(text::EMPTY, 24.0).mt(px(16.0)))
        .child(
            ui::empty_body(text::EMPTY_BODY, cx)
                .mt(px(8.0))
                .max_w(px(448.0)),
        )
}

impl Render for TrackerView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let library = self.library.read(cx);
        let (all, unknown) = (library.applications(), library.unknown_applications());
        let is_empty = all.is_empty() && self.library.read(cx).leaving_job.is_none();
        let shown = moving::entrance("tracker-body", &is_empty, false, window, cx).opacity();
        let content = v_flex()
            .w_full()
            .p(px(padding(self.room)))
            .gap(px(24.0))
            .child(self.toolbar(cx))
            .when(unknown > 0, |this| {
                this.child(Notice::warning("unknown-stage", text::unknown(unknown)))
            })
            .map(|this| {
                if is_empty {
                    this.child(nothing(cx).opacity(shown))
                } else {
                    this.child(self.cards(&all, window, cx))
                }
            });
        div()
            .id("tracker")
            .size_full()
            .relative()
            .child(
                div()
                    .id("tracker-scroll")
                    .size_full()
                    .overflow_y_scroll()
                    .track_scroll(&self.scroll)
                    .child(content),
            )
            .scrollbar(&self.scroll, ScrollbarAxis::Vertical)
    }
}

#[cfg(test)]
mod tests {
    use super::columns;

    #[test]
    fn a_row_holds_the_cards_that_fit_and_no_empty_place() {
        assert_eq!(columns(1150.0, 5), 2);
        assert_eq!(columns(1150.0, 1), 1);
        assert_eq!(columns(300.0, 5), 1);
        assert_eq!(columns(1300.0, 9), 3);
    }
}
