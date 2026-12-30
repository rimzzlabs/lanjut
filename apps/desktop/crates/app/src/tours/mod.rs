//! The guided tours: a card that points at the parts of a page, one after the
//! other. A tour starts by itself once on each page, and a button of the
//! sidebar starts it again. It only points: while it shows, the page takes no
//! click and no key.

mod layer;
mod marks;
pub mod steps;
pub mod words;

use std::time::Duration;

use gpui::{App, Context, FocusHandle, Task, Window};
use gpui_component::WindowExt as _;

use crate::drawer::{XL, is_below};
use crate::workspace::{Page, Workspace};
use marks::Marks;
pub use marks::{mark, marked};

/// Where a part of the page is, for the smoke test.
pub fn place(spot: steps::Spot, cx: &App) -> Option<gpui::Bounds<gpui::Pixels>> {
    Marks::place(spot, cx)
}
use steps::{Step, Tour};

/// The setting with the tours that the person has seen.
const SEEN: &str = "seenTours";
/// The focus contexts of what a person types in, and of an open menu.
const BUSY: [&str; 3] = ["Input", crate::rich::FIELD, crate::popup::CONTEXT];

pub struct Tours {
    seen: Vec<String>,
    shown: Option<(Tour, usize)>,
    /// The tour that starts as soon as the page is quiet.
    waiting: Option<(Tour, Task<()>)>,
    pub(crate) focus: FocusHandle,
    primary: FocusHandle,
    before: Option<FocusHandle>,
    /// Starts tours in a window that is not in front too, for the smoke test.
    pub(crate) unseen_window: bool,
}

impl Tours {
    pub fn new(settings: &serde_json::Map<String, serde_json::Value>, cx: &App) -> Self {
        let seen = settings.get(SEEN).and_then(|seen| seen.as_array());
        let seen = seen.into_iter().flatten();
        Self {
            seen: seen
                .filter_map(|id| id.as_str().map(String::from))
                .collect(),
            shown: None,
            waiting: None,
            focus: cx.focus_handle(),
            primary: cx.focus_handle(),
            before: None,
            unseen_window: false,
        }
    }

    pub const fn shown(&self) -> Option<(Tour, usize)> {
        self.shown
    }

    pub fn has_seen(&self, tour: Tour) -> bool {
        self.seen.iter().any(|id| id == tour.id())
    }

    fn step(&self) -> Option<(Tour, usize, Step)> {
        let (tour, index) = self.shown?;
        Some((tour, index, *tour.steps().get(index)?))
    }
}

impl Workspace {
    /// The tour of the page on screen, if it has one.
    pub fn tour_here(&self, window: &Window, cx: &App) -> Option<Tour> {
        match (self.page, &self.editor) {
            (Page::Library, _) => Some(Tour::Library),
            (Page::Templates, _) => Some(Tour::Template),
            (Page::Editor, Some(editor)) => {
                let editor = editor.read(cx);
                let tour = if is_below(XL, window) {
                    Tour::EditorSheet
                } else {
                    Tour::Editor
                };
                (!editor.is_frozen()).then_some(tour)
            }
            _ => None,
        }
    }

    /// Whether something is over the page.
    fn is_covered(&self, window: &mut Window, cx: &mut App) -> bool {
        self.sheet.is_some()
            || self.settings_open
            || self.profile_open
            || self.asks_which
            || self.unsaved_open
            || window.has_active_dialog(cx)
    }

    /// Whether a tour would come between the person and what they do.
    fn is_in_use(&self, window: &mut Window, cx: &mut App) -> bool {
        let types = window
            .context_stack()
            .iter()
            .any(|context| BUSY.iter().any(|name| context.contains(name)));
        let forms = self.editor.as_ref().is_some_and(|editor| {
            let editor = editor.read(cx);
            editor.is_coding(cx) || editor.shows_forms(window, cx)
        });
        // The page of a résumé comes from another thread.
        let is_ready = self.is_drawn(cx);
        let template = self.templates.as_ref();
        let opened = template.is_some_and(|view| view.read(cx).open.is_some());
        types
            || !is_ready
            || self.is_covered(window, cx)
            || cx.has_active_drag()
            || self.dragging
            || (self.page == Page::Editor && forms)
            || (self.page == Page::Templates && opened)
            || !(window.is_window_active() || self.tours.unseen_window)
    }

    /// Starts the tour of a page that is new to the person, and ends one whose
    /// page went away. Call it before each frame.
    pub(crate) fn follow_tours(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let here = self.tour_here(window, cx);
        if let Some((tour, _)) = self.tours.shown {
            if here != Some(tour) || self.is_covered(window, cx) {
                self.end_tour(window, cx);
            } else if !self.tours.focus.contains_focused(window, cx) {
                self.tours.primary.focus(window, cx);
            }
            return;
        }
        let new = here.filter(|tour| !self.tours.has_seen(*tour));
        if self.tours.waiting.as_ref().map(|(tour, _)| *tour) == new {
            return;
        }
        self.tours.waiting = new.map(|tour| (tour, Self::wait_for(tour, window, cx)));
    }

    /// Waits until the page came in and nobody works on it, both at the start
    /// and at the end of the pause.
    fn wait_for(tour: Tour, window: &Window, cx: &Context<Self>) -> Task<()> {
        let pause = Duration::from_millis(if tour.is_of_editor() { 700 } else { 400 });
        cx.spawn_in(window, async move |this, cx| {
            let mut quiet = true;
            loop {
                cx.background_executor().timer(pause).await;
                let goes_on = this.update_in(cx, |this, window, cx| {
                    let was = std::mem::replace(&mut quiet, !this.is_in_use(window, cx));
                    if was && quiet && this.tour_here(window, cx) == Some(tour) {
                        this.start_tour(tour, window, cx);
                        return false;
                    }
                    true
                });
                if !goes_on.unwrap_or(false) {
                    return;
                }
            }
        })
    }

    /// The button of the sidebar: the tour of this page from its start.
    pub(crate) fn replay_tour(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(tour) = self.tour_here(window, cx) else {
            return;
        };
        if let Some(editor) = self.editor.clone().filter(|_| tour.is_of_editor()) {
            // The tour points at the forms. A draft with an error asks first.
            if editor.read(cx).is_coding(cx) {
                editor.update(cx, |editor, cx| editor.show_form(window, cx));
            }
            if editor.read(cx).is_coding(cx) {
                return;
            }
        }
        if let Some(view) = self.templates.clone().filter(|_| tour == Tour::Template) {
            view.update(cx, |view, cx| view.pick(None, cx));
        }
        self.start_tour(tour, window, cx);
    }

    pub(crate) fn start_tour(&mut self, tour: Tour, window: &mut Window, cx: &mut Context<Self>) {
        if !self.tours.has_seen(tour) {
            self.tours.seen.push(tour.id().into());
            // A failure only shows the tour once more.
            self.store
                .save_setting(SEEN, self.tours.seen.clone().into())
                .ok();
        }
        self.tours.waiting = None;
        self.tours.before = window.focused(cx);
        self.show_step(tour, 0, window, cx);
    }

    fn show_step(&mut self, tour: Tour, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(step) = tour.steps().get(index) else {
            return self.end_tour(window, cx);
        };
        self.tours.shown = Some((tour, index));
        match tour {
            Tour::Library => {
                self.library.update(cx, |view, cx| view.scroll_to_top(cx));
                // These steps point into the sidebar.
                if matches!(step.id, "nav" | "replay") && self.folded {
                    self.folded = false;
                    self.remember_sidebar(window, cx);
                }
            }
            Tour::Template => {
                if let Some(view) = &self.templates {
                    view.update(cx, |view, cx| view.scroll_to_top(cx));
                }
            }
            Tour::Editor | Tour::EditorSheet => {
                if let Some(editor) = &self.editor {
                    editor.update(cx, |editor, cx| {
                        editor.open_forms(step.sheet, cx);
                        if let Some(tab) = step.tab {
                            editor.show_tab(tab, cx);
                        }
                    });
                }
            }
        }
        Marks::clear(true, cx);
        self.tours.primary.focus(window, cx);
        window.refresh();
        cx.notify();
    }

    /// Goes to the next step, or back.
    pub(crate) fn move_tour(&mut self, ahead: bool, window: &mut Window, cx: &mut Context<Self>) {
        let Some((tour, index)) = self.tours.shown else {
            return;
        };
        if ahead {
            self.show_step(tour, index + 1, window, cx);
        } else if index > 0 {
            self.show_step(tour, index - 1, window, cx);
        }
    }

    pub(crate) fn end_tour(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some((tour, _)) = self.tours.shown.take() else {
            return;
        };
        Marks::clear(false, cx);
        if let Some(editor) = self.editor.as_ref().filter(|_| tour.is_of_editor()) {
            editor.update(cx, |editor, cx| editor.open_forms(false, cx));
        }
        if let Some(before) = self.tours.before.take()
            && self.tours.focus.contains_focused(window, cx)
        {
            before.focus(window, cx);
        }
        window.refresh();
        cx.notify();
    }
}
