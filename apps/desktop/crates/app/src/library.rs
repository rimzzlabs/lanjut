//! The résumés of the active profile, with what a person does to a whole one.
//! How it looks is in `library_view.rs`.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use gpui::{
    AppContext as _, Context, Entity, EventEmitter, ParentElement as _, ScrollHandle, Styled as _,
    Subscription, Window, px,
};
use gpui_component::{
    WindowExt as _,
    input::{InputEvent, InputState},
    v_flex,
};
use lanjut_core::application::{Application, applications_of};
use lanjut_core::backup::Profile;
use lanjut_core::layout::thumbnail;
use lanjut_core::model::{Resume, now_iso};
use lanjut_core::readiness;
use lanjut_core::scene::Scene;
use lanjut_core::store::{Library, RemovedLetters, SaveError, Store};
use lanjut_core::templates::Template;

use crate::asks;
use crate::bar;
use crate::copy::{self, library as text};
use crate::leaving::Leaving;
use crate::library_view::card_facts::CardFacts;
use crate::toast;
use crate::ui::{self, Look};
use crate::{avatar, download, files, limit, problems};

pub const ACTIVE: &str = "activeProfile";
pub const LAYOUT: &str = "libraryView";
const SORT: &str = "librarySort";

/// How long a deleted résumé can come back.
pub const UNDO_SHOWS: Duration = Duration::from_secs(10);

pub enum LibraryEvent {
    Open(String),
    /// Opens the create sheet, with a name for the résumé when there is one.
    Create(Option<String>),
    /// Opens the template page.
    Templates,
    /// A new name for a résumé.
    Rename(String, String),
    /// Files that may be open changed under their tabs.
    Rewritten,
    /// A résumé is gone, so nothing may save it again.
    Deleted(String),
}

/// What a card shows of a résumé, measured once for each edit.
#[derive(Clone)]
pub struct Card {
    edited: String,
    pub first: Option<Arc<Scene>>,
    /// Nothing until it is measured, away from the thread of the window.
    pub ready: Option<u32>,
}

pub struct LibraryView {
    pub(crate) store: Rc<Store>,
    library: Library,
    pub(crate) error: Option<String>,
    cards: HashMap<String, Card>,
    /// The lines under the names, as the grid or the list breaks them.
    pub(crate) facts: RefCell<CardFacts>,
    /// The one that was deleted a moment ago, while its card still goes.
    pub(crate) leaving: Option<Leaving<Arc<Resume>>>,
    /// The same for an application of the job tracker.
    pub(crate) leaving_job: Option<Leaving<Application>>,
    /// The résumés of the active profile, the one edited last first.
    rows: Vec<Arc<Resume>>,
    /// Its applications that this version can read, and how many it cannot.
    applications: Rc<Vec<Application>>,
    unknown: usize,
    active: Option<String>,
    pub(crate) search: Entity<InputState>,
    pub(crate) list: bool,
    pub(crate) by_name: bool,
    pub(crate) scroll: ScrollHandle,
    /// The width that the page has.
    pub(crate) room: f32,
    pub(crate) importing: bool,
    /// The profile that stands in while none is saved.
    guest: Profile,
    _search: Subscription,
}

impl EventEmitter<LibraryEvent> for LibraryView {}

pub fn shown_title(resume: &Resume) -> &str {
    let title = resume.title.trim();
    if title.is_empty() {
        text::UNTITLED.text()
    } else {
        title
    }
}

impl LibraryView {
    /// The app shows another language.
    pub fn read_words_again(&self, window: &mut Window, cx: &mut Context<Self>) {
        self.search.update(cx, |search, cx| {
            search.set_placeholder(text::SEARCH, window, cx);
        });
        cx.notify();
    }

    pub fn new(store: Rc<Store>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let settings = store.settings();
        let is = |key: &str, value: &str| {
            settings.get(key).and_then(|value| value.as_str()) == Some(value)
        };
        let search = cx.new(|cx| InputState::new(window, cx).placeholder(text::SEARCH));
        let mut view = Self {
            list: is(LAYOUT, "list"),
            by_name: is(SORT, "name"),
            active: settings
                .get(ACTIVE)
                .and_then(|value| value.as_str())
                .map(Into::into),
            library: Library::default(),
            error: None,
            cards: HashMap::new(),
            facts: RefCell::default(),
            rows: Vec::new(),
            applications: Rc::default(),
            unknown: 0,
            _search: cx.subscribe(&search, |_, _, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    cx.notify();
                }
            }),
            search,
            room: 0.0,
            scroll: ScrollHandle::new(),
            importing: false,
            leaving: None,
            leaving_job: None,
            guest: Profile::guest(),
            store,
        };
        view.reload(cx);
        view
    }

    pub const fn library(&self) -> &Library {
        &self.library
    }

    pub fn scroll_to_top(&self, window: &mut Window, cx: &mut Context<Self>) {
        crate::glide::to(&self.scroll, 0.0, cx.entity_id(), window, cx);
    }

    pub fn set_room(&mut self, room: f32) {
        self.room = room;
    }

    /// Whether no résumé is on this device, in any profile.
    pub const fn is_new(&self) -> bool {
        self.library.resumes.is_empty() && self.library.bad_files.is_empty()
    }

    pub const fn busy(&self) -> bool {
        self.importing
    }

    /// The profile that the library is on: the one picked last, or the first.
    pub fn active(&self) -> Option<&Profile> {
        let profiles = &self.library.profiles;
        profiles
            .iter()
            .find(|profile| Some(&profile.id) == self.active.as_ref())
            .or(profiles.first())
    }

    pub fn profile_name(&self) -> String {
        self.active()
            .map_or_else(|| copy::shell::GUEST.into(), avatar::label)
    }

    fn of<'a>(&'a self, profile: Option<&'a Profile>) -> impl Iterator<Item = &'a Arc<Resume>> {
        let id = profile.map(|profile| &profile.id);
        self.library
            .resumes
            .iter()
            .filter(move |resume| self.library.owner(resume).map(|owner| &owner.id) == id)
    }

    /// The résumés of the active profile, the one edited last first.
    pub fn resumes(&self) -> Vec<Arc<Resume>> {
        self.rows.clone()
    }

    fn list_rows(&mut self) {
        self.rows = self.of(self.active()).cloned().collect();
        let profile = self.active();
        let applications = profile.map(applications_of).unwrap_or_default();
        let stored = profile.map_or(0, |profile| profile.applications.len());
        self.unknown = stored - applications.len();
        self.applications = Rc::new(applications);
    }

    /// The applications of the active profile, the newest change first.
    pub fn applications(&self) -> Rc<Vec<Application>> {
        self.applications.clone()
    }

    pub const fn unknown_applications(&self) -> usize {
        self.unknown
    }

    /// Whether every card has its page and its readiness.
    pub fn is_drawn(&self) -> bool {
        self.cards
            .values()
            .all(|card| card.first.is_some() && card.ready.is_some())
    }

    pub fn count_of(&self, profile: &Profile) -> usize {
        self.of(Some(profile)).count()
    }

    pub fn switch_to(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.active = Some(id.into());
        self.list_rows();
        self.remember(ACTIVE, id, window, cx);
        cx.notify();
    }

    fn remember(&self, key: &str, value: &str, window: &mut Window, cx: &mut Context<Self>) {
        if let Err(error) = self.store.save_setting(key, value.into()) {
            files::failed(copy::save::FAILED, error.to_string(), window, cx);
        }
    }

    pub fn set_list(&mut self, list: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.list = list;
        self.remember(LAYOUT, if list { "list" } else { "grid" }, window, cx);
        cx.notify();
    }

    pub fn set_by_name(&mut self, by_name: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.by_name = by_name;
        self.remember(SORT, if by_name { "name" } else { "edited" }, window, cx);
        cx.notify();
    }

    pub fn reload(&mut self, cx: &mut Context<Self>) {
        match self.store.load() {
            Ok(mut library) => {
                if library.profiles.is_empty() {
                    library.profiles.push(self.guest.clone());
                }
                self.library = library;
                self.error = None;
            }
            Err(error) => self.error = Some(error.to_string()),
        }
        let resumes = &self.library.resumes;
        let leaving = self.leaving.as_ref().map(|leaving| &leaving.item.id);
        self.cards
            .retain(|id, _| leaving == Some(id) || resumes.iter().any(|resume| resume.id == *id));
        self.list_rows();
        cx.notify();
    }

    /// The page that the card of a résumé shows now.
    pub(crate) fn first_page(&self, id: &str) -> Option<Arc<Scene>> {
        self.cards.get(id)?.first.clone()
    }

    /// What the card of a résumé shows now, when it was drawn once.
    pub(crate) fn card_of(&self, id: &str) -> Option<&Card> {
        self.cards.get(id)
    }

    /// The card shows a page that the editor laid out, until its own is there.
    pub(crate) fn lend_page(&mut self, id: &str, page: Arc<Scene>) {
        let old = self.cards.get(id);
        let known = old.map(|card| card.edited.clone());
        let ready = old.and_then(|card| card.ready);
        let resume = self.rows.iter().find(|resume| resume.id == id);
        if resume.is_some_and(|resume| known.as_ref() != Some(&resume.updated_at)) {
            let card = Card {
                edited: known.unwrap_or_default(),
                first: Some(page),
                ready,
            };
            self.cards.insert(id.into(), card);
        }
    }

    /// What a card shows. The page and the readiness of a résumé that changed
    /// come a moment later, and the old ones stay until then. Both take
    /// milliseconds, and a scroll brings a whole row of cards in one frame.
    pub(crate) fn card(&mut self, resume: &Arc<Resume>, cx: &mut Context<Self>) -> Card {
        let old = self.cards.get(&resume.id);
        if let Some(card) = old.filter(|card| card.edited == resume.updated_at) {
            return card.clone();
        }
        let card = Card {
            edited: resume.updated_at.clone(),
            first: old.and_then(|card| card.first.clone()),
            ready: old.and_then(|card| card.ready),
        };
        self.cards.insert(resume.id.clone(), card.clone());
        let copy = resume.clone();
        let (id, edited) = (resume.id.clone(), resume.updated_at.clone());
        let drawn = cx.background_spawn(async move {
            let ready = readiness::measure(&copy).percent;
            (thumbnail(&copy, Template::of(&copy)), ready)
        });
        cx.spawn(async move |this, cx| {
            let (first, ready) = drawn.await;
            this.update(cx, |this, cx| {
                let card = this.cards.get_mut(&id);
                if let Some(card) = card.filter(|card| card.edited == edited) {
                    card.first = Some(Arc::new(first));
                    card.ready = Some(ready);
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
        card
    }

    pub(crate) fn after(
        &mut self,
        result: Result<(), SaveError>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let done = result.is_ok();
        if let Err(error) = result {
            files::failed(copy::save::FAILED, problems::save_error(&error), window, cx);
        }
        self.reload(cx);
        done
    }

    /// Saves a new résumé in the active profile and opens it.
    pub fn create(
        &mut self,
        resume: &Resume,
        leftovers: &[String],
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let mut resume = resume.clone();
        resume.profile_id = self.active().map(|profile| profile.id.clone());
        let result = self.store.save_resume(&resume, None).map(|_| ());
        if self.after(result, window, cx) {
            if let Err(error) = self.store.save_leftovers(&resume.id, leftovers) {
                files::failed(
                    copy::editor::leftovers::NOT_KEPT,
                    error.to_string(),
                    window,
                    cx,
                );
            }
            cx.emit(LibraryEvent::Open(resume.id));
        }
    }

    pub fn ask_rename(&mut self, resume: &Resume, window: &mut Window, cx: &mut Context<Self>) {
        let title = resume.title.clone();
        let input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(copy::rename::placeholder())
                .default_value(title)
        });
        limit::set(&input, files::TITLE_MAX, window, cx);
        let field = input.clone();
        let (view, id) = (cx.entity(), resume.id.clone());
        let (tried, was) = (Rc::new(Cell::new(false)), resume.title.clone());
        window.open_dialog(cx, move |dialog, window, cx| {
            let (state, view, id) = (input.clone(), view.clone(), id.clone());
            // Gives whether the name is one that the dialog can close with.
            let (asked, was) = (tried.clone(), was.clone());
            let rename = Rc::new(move |cx: &mut gpui::App| {
                let title = state.read(cx).value().trim().to_string();
                let fits = files::title_problem(&title).is_none();
                if fits && title != was {
                    view.update(cx, |view, cx| view.rename(&id, &title, cx));
                }
                asked.set(true);
                cx.refresh_windows();
                fits
            });
            let problem = files::title_problem(&input.read(cx).value());
            let confirm = rename.clone();
            let problem = problem.filter(|_| tried.get());
            asks::plain(dialog, copy::rename::TITLE)
                .hint(copy::rename::hint())
                .child(ui::form_field(
                    copy::rename::label(),
                    v_flex()
                        .gap(px(12.0))
                        .child(
                            ui::field(&input, copy::rename::label(), cx)
                                .prefix(ui::quiet_icon("text-t", cx)),
                        )
                        .child(ui::hint(copy::rename::LIMITS, cx))
                        .child(crate::wrong::wrong("wrong", problem, 12.0)),
                ))
                .on_ok(move |_, _, cx| confirm(cx))
                .button(
                    bar::labeled("cancel", Look::Outline, "x", copy::create::CANCEL, cx)
                        .on_click(|_, window, cx| window.close_dialog(cx)),
                )
                .button(
                    bar::labeled(
                        "confirm",
                        Look::Primary,
                        "floppy-disk",
                        copy::rename::SAVE,
                        cx,
                    )
                    .on_click(move |_, window, cx| {
                        if rename(cx) {
                            window.close_dialog(cx);
                        }
                    }),
                )
                .show(window, cx)
        });
        // Not before it opens, or the dialog would give the focus back to this
        // field, which goes with it.
        limit::focus_end(&field, window, cx);
    }

    /// Gives a résumé another name. The window does it, because the résumé can
    /// have undo steps in a tab.
    pub fn rename(&mut self, id: &str, title: &str, cx: &mut Context<Self>) {
        cx.emit(LibraryEvent::Rename(id.into(), title.into()));
    }

    /// Writes a new name to a file. Gives the revision before, and the résumé
    /// as it is now.
    pub fn write_title(&mut self, id: &str, title: &str) -> Result<(u64, Resume), SaveError> {
        let Some(Ok(mut next)) = self.store.read_resume(id)? else {
            return Err(SaveError::Conflict);
        };
        let before = next.revision.unwrap_or(0);
        next.title = title.into();
        next.updated_at = now_iso();
        next.revision = Some(self.store.save_resume(&next, Some(before))?);
        Ok((before, next))
    }

    pub fn duplicate(&mut self, resume: &Resume, window: &mut Window, cx: &mut Context<Self>) {
        self.copy(resume, window, cx);
    }

    /// Saves a copy of a résumé, and gives its id.
    pub fn copy(
        &mut self,
        resume: &Resume,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<String> {
        let copy = resume.duplicate(&text::copy_of(shown_title(resume)));
        let result = self.store.save_resume(&copy, None).map(|_| ());
        self.after(result, window, cx).then_some(copy.id)
    }

    pub fn download(&mut self, resume: &Resume, window: &mut Window, cx: &mut Context<Self>) {
        download::open(resume, window, cx);
    }

    pub fn ask_delete(&mut self, resume: &Resume, window: &mut Window, cx: &mut Context<Self>) {
        let (view, resume) = (cx.entity(), resume.clone());
        let letters = self.library().letters_of(&resume.id).len();
        window.open_dialog(cx, move |dialog, window, cx| {
            let (view, resume) = (view.clone(), resume.clone());
            let title = shown_title(&resume);
            asks::delete(
                dialog,
                text::delete_title(title),
                text::delete_body(title, letters),
            )
            .button(
                bar::plain("cancel", Look::Outline, copy::create::CANCEL, cx)
                    .on_click(|_, window, cx| window.close_dialog(cx)),
            )
            .button(
                bar::plain("delete", Look::Danger, text::DELETE, cx).on_click(
                    move |_, window, cx| {
                        window.close_dialog(cx);
                        view.update(cx, |view, cx| view.delete(&resume, window, cx));
                    },
                ),
            )
            .show(window, cx)
        });
    }

    fn leaves(&self, id: &str, cx: &gpui::App) -> Option<Leaving<Arc<Resume>>> {
        let found = self.found(&self.resumes(), cx);
        let at = found.iter().position(|resume| resume.id == id)?;
        (!cx.reduce_motion()).then(|| Leaving::new(found[at].clone(), at))
    }

    /// Deletes a résumé and offers it back for ten seconds.
    pub fn delete(&mut self, resume: &Resume, window: &mut Window, cx: &mut Context<Self>) {
        // What the undo puts back is the file as it is now.
        let stored = match self.store.read_resume(&resume.id) {
            Ok(Some(Ok(stored))) => stored,
            _ => resume.clone(),
        };
        let (letters, result) = match self.store.delete_resume(&resume.id) {
            Ok(letters) => (letters, Ok(())),
            Err(error) => (RemovedLetters::default(), Err(error)),
        };
        self.leaving = self.leaves(&resume.id, cx);
        if !self.after(result, window, cx) {
            self.leaving = None;
            return;
        }
        if self.leaving.is_some() {
            Self::let_go(cx, |this| {
                if let Some(leaving) = &mut this.leaving {
                    leaving.goes = true;
                }
            });
        }
        cx.emit(LibraryEvent::Deleted(resume.id.clone()));
        let view = cx.entity();
        let note = toast::undo(text::deleted(shown_title(resume)), UNDO_SHOWS).action(
            text::UNDO,
            move |window, cx| {
                view.update(cx, |view, cx| {
                    let result = view.store.restore_resume(&stored, &letters);
                    view.after(result, window, cx);
                });
            },
        );
        toast::show(note, window, cx);
    }
}
