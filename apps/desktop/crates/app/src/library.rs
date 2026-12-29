//! The résumés of the active profile, with what a person does to a whole one.
//! How it looks is in `library_view.rs`.

use std::collections::HashMap;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;

use gpui::{
    AppContext as _, Context, Entity, EventEmitter, ParentElement as _, PathPromptOptions,
    ScrollHandle, Styled as _, Subscription, Window, px,
};
use gpui_component::{
    WindowExt as _,
    button::{Button, ButtonVariant},
    dialog::DialogFooter,
    input::{InputEvent, InputState},
    notification::Notification,
    v_flex,
};
use lanjut_core::backup::Profile;
use lanjut_core::layout::thumbnail;
use lanjut_core::model::{Resume, now_iso};
use lanjut_core::readiness;
use lanjut_core::scene::Scene;
use lanjut_core::store::{Library, SaveError, Store};
use lanjut_core::templates::Template;

use crate::copy::{self, library as text};
use crate::ui::{self, Look};
use crate::{download, files, problems, theme};

const ACTIVE: &str = "activeProfile";
const LAYOUT: &str = "libraryView";
const SORT: &str = "librarySort";
const TITLE_MIN: usize = 3;
const TITLE_MAX: usize = 100;

pub enum LibraryEvent {
    Open(String),
    /// Opens the create sheet, with a name for the résumé when there is one.
    Create(Option<String>),
    /// Opens the template page.
    Templates,
    /// A résumé is gone, so nothing may save it again.
    Deleted(String),
}

/// What a card shows of a résumé, measured once for each edit.
#[derive(Clone)]
pub struct Card {
    edited: String,
    pub first: Option<Arc<Scene>>,
    pub ready: u32,
}

pub struct LibraryView {
    pub(crate) store: Rc<Store>,
    library: Library,
    pub(crate) error: Option<String>,
    cards: HashMap<String, Card>,
    /// The résumés of the active profile, the one edited last first.
    rows: Vec<Rc<Resume>>,
    active: Option<String>,
    pub(crate) search: Entity<InputState>,
    pub(crate) list: bool,
    pub(crate) by_name: bool,
    pub(crate) scroll: ScrollHandle,
    /// The width that the page has.
    pub(crate) room: f32,
    importing: bool,
    _search: Subscription,
}

impl EventEmitter<LibraryEvent> for LibraryView {}

pub fn shown_title(resume: &Resume) -> &str {
    let title = resume.title.trim();
    if title.is_empty() {
        text::UNTITLED
    } else {
        title
    }
}

impl LibraryView {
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
            rows: Vec::new(),
            _search: cx.subscribe(&search, |_, _, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    cx.notify();
                }
            }),
            search,
            room: 0.0,
            scroll: ScrollHandle::new(),
            importing: false,
            store,
        };
        view.reload(cx);
        view
    }

    pub const fn library(&self) -> &Library {
        &self.library
    }

    pub fn set_room(&mut self, room: f32) {
        self.room = room;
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
            .map(Profile::display_name)
            .filter(|name| !name.is_empty())
            .unwrap_or_else(|| copy::shell::GUEST.into())
    }

    fn of<'a>(&'a self, profile: Option<&'a Profile>) -> impl Iterator<Item = &'a Resume> {
        let id = profile.map(|profile| &profile.id);
        self.library
            .resumes
            .iter()
            .filter(move |resume| self.library.owner(resume).map(|owner| &owner.id) == id)
    }

    /// The résumés of the active profile, the one edited last first.
    pub fn resumes(&self) -> Vec<Rc<Resume>> {
        self.rows.clone()
    }

    fn list_rows(&mut self) {
        self.rows = self
            .of(self.active())
            .map(|resume| Rc::new(resume.clone()))
            .collect();
    }

    /// Whether the page of every card is laid out.
    pub fn is_drawn(&self) -> bool {
        self.cards.values().all(|card| card.first.is_some())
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
            Ok(library) => {
                self.library = library;
                self.error = None;
            }
            Err(error) => self.error = Some(error.to_string()),
        }
        let resumes = &self.library.resumes;
        self.cards
            .retain(|id, _| resumes.iter().any(|resume| resume.id == *id));
        self.list_rows();
        cx.notify();
    }

    /// What a card shows. The page of a résumé that changed comes a moment
    /// later, and the old one stays until then.
    pub(crate) fn card(&mut self, resume: &Rc<Resume>, cx: &mut Context<Self>) -> Card {
        let old = self.cards.get(&resume.id);
        if let Some(card) = old.filter(|card| card.edited == resume.updated_at) {
            return card.clone();
        }
        let card = Card {
            edited: resume.updated_at.clone(),
            first: old.and_then(|card| card.first.clone()),
            ready: readiness::measure(resume).percent,
        };
        self.cards.insert(resume.id.clone(), card.clone());
        let copy = Resume::clone(resume);
        let (id, edited) = (resume.id.clone(), resume.updated_at.clone());
        let drawn = cx.background_spawn(async move { thumbnail(&copy, Template::of(&copy)) });
        cx.spawn(async move |this, cx| {
            let first = Arc::new(drawn.await);
            this.update(cx, |this, cx| {
                let card = this.cards.get_mut(&id);
                if let Some(card) = card.filter(|card| card.edited == edited) {
                    card.first = Some(first);
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
        card
    }

    fn after(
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
    pub fn create(&mut self, resume: &Resume, window: &mut Window, cx: &mut Context<Self>) {
        let mut resume = resume.clone();
        resume.profile_id = self.active().map(|profile| profile.id.clone());
        let result = self.store.save_resume(&resume, None).map(|_| ());
        if self.after(result, window, cx) {
            cx.emit(LibraryEvent::Open(resume.id));
        }
    }

    pub fn ask_rename(&mut self, resume: &Resume, window: &mut Window, cx: &mut Context<Self>) {
        let title = resume.title.clone();
        let input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(copy::rename::PLACEHOLDER)
                .default_value(title)
        });
        let (view, id) = (cx.entity(), resume.id.clone());
        window.open_dialog(cx, move |dialog, _, cx| {
            let (state, view, id) = (input.clone(), view.clone(), id.clone());
            // Gives whether the name is one that the dialog can close with.
            let rename = Rc::new(move |window: &mut Window, cx: &mut gpui::App| {
                let title = state.read(cx).value().trim().to_string();
                let fits = (TITLE_MIN..=TITLE_MAX).contains(&title.chars().count());
                if fits {
                    view.update(cx, |view, cx| view.rename(&id, &title, window, cx));
                }
                fits
            });
            let confirm = rename.clone();
            dialog
                .w(px(448.0))
                .bg(theme::card(cx))
                .title(copy::rename::TITLE)
                .child(
                    v_flex()
                        .gap(px(20.0))
                        .child(ui::muted(copy::rename::HINT, 14.0, cx))
                        .child(ui::labeled_field(
                            copy::rename::LABEL,
                            v_flex()
                                .gap(px(8.0))
                                .child(ui::field(&input, copy::rename::LABEL, cx))
                                .child(ui::muted(copy::rename::LIMITS, 14.0, cx)),
                        )),
                )
                .on_ok(move |_, window, cx| confirm(window, cx))
                .footer(
                    DialogFooter::new()
                        .child(
                            ui::labeled("cancel", Look::Outline, "x", copy::create::CANCEL, cx)
                                .on_click(|_, window, cx| window.close_dialog(cx)),
                        )
                        .child(
                            ui::labeled(
                                "confirm",
                                Look::Primary,
                                "floppy-disk",
                                copy::rename::SAVE,
                                cx,
                            )
                            .on_click(move |_, window, cx| {
                                if rename(window, cx) {
                                    window.close_dialog(cx);
                                }
                            }),
                        ),
                )
        });
    }

    pub fn rename(&mut self, id: &str, title: &str, window: &mut Window, cx: &mut Context<Self>) {
        let Some(resume) = self.library.resumes.iter().find(|resume| resume.id == id) else {
            return;
        };
        if resume.title == title {
            return;
        }
        let mut next = resume.clone();
        next.title = title.into();
        next.updated_at = now_iso();
        let expected = Some(resume.revision.unwrap_or(0));
        let result = self.store.save_resume(&next, expected).map(|_| ());
        self.after(result, window, cx);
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
        window.open_alert_dialog(cx, move |alert, _, cx| {
            let (view, resume) = (view.clone(), resume.clone());
            let title = shown_title(&resume);
            alert
                .bg(theme::card(cx))
                .title(text::delete_title(title))
                .description(text::delete_body(title))
                .show_cancel(true)
                .cancel_text(copy::create::CANCEL)
                .ok_text(text::DELETE)
                .ok_variant(ButtonVariant::Danger)
                .on_ok(move |_, window, cx| {
                    view.update(cx, |view, cx| view.delete(&resume, window, cx));
                    true
                })
        });
    }

    /// Deletes a résumé and offers it back for a few seconds.
    pub fn delete(&mut self, resume: &Resume, window: &mut Window, cx: &mut Context<Self>) {
        // What the undo puts back is the file as it is now.
        let stored = match self.store.read_resume(&resume.id) {
            Ok(Some(Ok(stored))) => stored,
            _ => resume.clone(),
        };
        let result = self.store.delete_resume(&resume.id);
        if !self.after(result, window, cx) {
            return;
        }
        cx.emit(LibraryEvent::Deleted(resume.id.clone()));
        let view = cx.entity();
        let note =
            Notification::info(text::deleted(shown_title(resume))).action(move |_, _, cx| {
                let (view, stored) = (view.clone(), stored.clone());
                Button::new("undo-delete")
                    .label(text::UNDO)
                    .on_click(cx.listener(move |note, _, window, cx| {
                        view.update(cx, |view, cx| {
                            let result = view.store.save_resume(&stored, None).map(|_| ());
                            view.after(result, window, cx);
                        });
                        note.dismiss(window, cx);
                    }))
            });
        window.push_notification(note, cx);
    }

    pub fn ask_import(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let answer = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: true,
            prompt: None,
        });
        self.importing = true;
        cx.spawn_in(window, async move |this, cx| {
            let answer = answer.await;
            this.update_in(cx, |this, window, cx| {
                this.importing = false;
                if let Ok(Ok(Some(paths))) = answer {
                    this.import(&paths, window, cx);
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    pub fn import(&mut self, paths: &[PathBuf], window: &mut Window, cx: &mut Context<Self>) {
        for path in paths {
            match files::import_file(&self.store, path) {
                Ok(imported) => {
                    window.push_notification(Notification::success(imported.message), cx);
                    for note in imported.notes {
                        window.push_notification(Notification::info(note).autohide(false), cx);
                    }
                }
                Err(message) => files::failed(copy::import::FAILED, message, window, cx),
            }
        }
        self.reload(cx);
    }
}
