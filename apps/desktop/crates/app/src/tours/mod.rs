//! The guided tours: a card that points at the parts of a page, one after the
//! other. A tour starts by itself once on each page, and a button of the
//! sidebar starts it again. It only points: while it shows, the page takes no
//! click and no key.

mod layer;
mod light;
mod marks;
pub mod steps;
pub mod words;

/// The width of the card of a step.
// The smoke test uses the rest.
#[cfg_attr(not(feature = "smoke"), allow(unused_imports))]
pub use light::WIDTH as CARD;

use std::time::Duration;

use gpui::{App, Context, FocusHandle, Task, Window};
use gpui_component::WindowExt as _;
use lanjut_core::store::Store;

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
pub const SEEN: &str = "seenTours";
/// The focus contexts of what a person types in, and of an open menu.
const BUSY: [&str; 3] = ["Input", crate::rich::FIELD, crate::popup::CONTEXT];

/// The page, and the résumé that is open on it.
type Place = (Page, Option<String>);

pub struct Tours {
    seen: Vec<String>,
    /// Where the person is, and whether the window was in front there.
    place: Option<Place>,
    in_front: bool,
    /// The tour that fitted the window as the person came here. A later change
    /// of the width starts no other one.
    chosen: Option<Tour>,
    shown: Option<(Tour, usize)>,
    /// The tour that starts as soon as the page is quiet.
    waiting: Option<(Tour, Task<()>)>,
    /// Writes the seen tours.
    saving: Option<Task<()>>,
    pub(crate) focus: FocusHandle,
    primary: FocusHandle,
    before: Option<FocusHandle>,
    light: light::Light,
    /// Starts tours in a window that is not in front too, for the smoke test.
    pub(crate) unseen_window: bool,
}

fn stored(settings: &serde_json::Map<String, serde_json::Value>) -> Vec<String> {
    let seen = settings.get(SEEN).and_then(|seen| seen.as_array());
    let seen = seen.into_iter().flatten();
    seen.filter_map(|id| id.as_str().map(String::from))
        .collect()
}

fn add(seen: &mut Vec<String>, more: Vec<String>) {
    for id in more {
        if !seen.contains(&id) {
            seen.push(id);
        }
    }
}

impl Tours {
    pub fn new(settings: &serde_json::Map<String, serde_json::Value>, cx: &App) -> Self {
        Self {
            seen: stored(settings),
            place: None,
            in_front: false,
            chosen: None,
            shown: None,
            waiting: None,
            saving: None,
            focus: cx.focus_handle(),
            primary: cx.focus_handle(),
            before: None,
            light: light::Light::default(),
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
                // The tours are about résumés.
                (!editor.is_frozen() && !editor.shows_letter()).then_some(tour)
            }
            _ => None,
        }
    }

    /// Whether something is over the page.
    fn is_covered(&self, window: &mut Window, cx: &mut App) -> bool {
        self.sheet.is_some()
            || self.feedback_sheet.open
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
            editor.is_coding(cx) || editor.shows_forms(window, cx) || editor.holds_a_row()
        });
        // The page of a résumé comes from another thread.
        let is_ready = self.is_drawn(cx);
        let template = self.templates.as_ref();
        let opened = template.is_some_and(|view| view.read(cx).open.is_some());
        types
            || !is_ready
            || self.is_covered(window, cx)
            || cx.has_active_drag()
            || crate::grab::is_on(cx)
            || (self.page == Page::Editor && forms)
            || (self.page == Page::Templates && opened)
            || !self.is_in_front(window)
    }

    fn is_in_front(&self, window: &Window) -> bool {
        window.is_window_active() || self.tours.unseen_window
    }

    /// Chooses the tour as the person comes to a page, opens a résumé, or comes
    /// back to the window, and keeps that choice until the next time.
    fn choose_tour(&mut self, here: Option<Tour>, window: &Window, cx: &App) {
        let editor = self.editor.as_ref().filter(|_| self.page == Page::Editor);
        let id = editor.map(|editor| editor.read(cx).resume().id.clone());
        let place = Some((self.page, id));
        let in_front = self.is_in_front(window);
        let came_back = in_front && !self.tours.in_front;
        if came_back || self.tours.place != place {
            self.tours.chosen = None;
        }
        self.tours.place = place;
        self.tours.in_front = in_front;
        if in_front && self.tours.chosen.is_none() {
            self.tours.chosen = here;
        }
    }

    /// Starts the tour of a page that is new to the person, and ends one whose
    /// page went away. Call it before each frame.
    pub(crate) fn follow_tours(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let here = self.tour_here(window, cx);
        self.choose_tour(here, window, cx);
        if let Some((tour, _)) = self.tours.shown {
            if here != Some(tour) || self.is_covered(window, cx) {
                self.end_tour(window, cx);
            } else if !self.tours.focus.contains_focused(window, cx) {
                self.tours.primary.focus(window, cx);
            }
            return;
        }
        let new = self.tours.chosen.filter(|tour| !self.tours.has_seen(*tour));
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

    /// Whether the button of the sidebar can start a tour. As on the web, it
    /// waits only for a résumé that cannot be used yet.
    pub(crate) fn has_tour(&self, window: &Window, cx: &App) -> bool {
        self.page != Page::Editor || self.tour_here(window, cx).is_some()
    }

    /// The button of the sidebar: the tour of this page from its start. A page
    /// without one goes to the library, and that tour starts there.
    pub(crate) fn replay_tour(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.page == Page::Tracker {
            self.close(window, cx);
        }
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

    /// Saves which tours the person has seen, away from the thread of the
    /// window: the first look at a file that was just written takes longer
    /// than a frame has.
    fn save_seen(&mut self, cx: &Context<Self>) {
        let root = self.store.root().to_owned();
        let mut seen = self.tours.seen.clone();
        let before = self.tours.saving.take();
        self.tours.saving = Some(cx.spawn(async move |this, cx| {
            // One at a time, or an older list could come last.
            if let Some(before) = before {
                before.await;
            }
            let write = cx.background_executor().spawn(async move {
                let store = Store::open(root).ok()?;
                // Another window may have shown other tours since this one opened.
                add(&mut seen, stored(&store.settings()));
                // A failure only shows the tour once more.
                store.save_setting(SEEN, seen.clone().into()).ok();
                Some(seen)
            });
            if let Some(seen) = write.await {
                this.update(cx, |this, _| add(&mut this.tours.seen, seen))
                    .ok();
            }
        }));
    }

    pub(crate) fn start_tour(&mut self, tour: Tour, window: &mut Window, cx: &mut Context<Self>) {
        if !self.tours.has_seen(tour) {
            self.tours.seen.push(tour.id().into());
            self.save_seen(cx);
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
                self.library
                    .update(cx, |view, cx| view.scroll_to_top(window, cx));
                // These steps point into the sidebar.
                if matches!(step.id, "nav" | "replay") && self.folded {
                    self.folded = false;
                    self.remember_sidebar(window, cx);
                }
            }
            Tour::Template => {
                if let Some(view) = &self.templates {
                    view.update(cx, |view, cx| view.scroll_to_top(window, cx));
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
