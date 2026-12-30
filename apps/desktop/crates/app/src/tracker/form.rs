//! The sheet of one application. It saves a pause after each change, and once
//! more as it closes. A new one joins the active profile with its first save.

use std::time::Duration;

use gpui::{
    AppContext as _, Context, Entity, EventEmitter, ScrollHandle, Subscription, Task, Window,
};
use gpui_component::{
    WindowExt as _,
    input::{InputEvent, InputState, TextareaState},
    notification::Notification,
};
use lanjut_core::application::{
    Application, ApplicationForm, FormField, FormProblem, NOTES_MAX, POSTING_MAX, Stage, TEXT_MAX,
    without_scheme,
};
use lanjut_core::job_match::{ApplicationMatch, match_application};
use lanjut_core::model::now_iso;

use crate::copy::tracker as text;
use crate::library::LibraryView;
use crate::limit;
use crate::word::Word;

/// The pause after the last change before it saves itself.
const PAUSE: Duration = Duration::from_millis(1500);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tab {
    Details,
    Match,
    Notes,
}

/// The form is done, and its sheet can close.
pub struct Closing;

/// Goes to a letter of a résumé.
pub struct OpenLetter {
    pub resume: String,
    pub letter: String,
}

pub struct ApplicationSheet {
    pub(super) library: Entity<LibraryView>,
    /// What a new application starts from.
    draft: Application,
    /// The copy that this form read or wrote last.
    pub(super) written: Option<Application>,
    pub(super) values: ApplicationForm,
    pub(crate) lines: Vec<(FormField, Entity<InputState>)>,
    pub(crate) long: Vec<(FormField, Entity<TextareaState>)>,
    /// The fields that the person left once.
    touched: Vec<FormField>,
    /// A save was tried, so every problem shows.
    tried: bool,
    changed: bool,
    pub(super) tab: Tab,
    pub(crate) found: ApplicationMatch,
    pub(super) scroll: ScrollHandle,
    pub(crate) stage_focus: gpui::FocusHandle,
    /// The list of the résumés.
    pub(crate) sent_focus: gpui::FocusHandle,
    timer: Option<Task<()>>,
    events: Vec<Subscription>,
}

impl EventEmitter<Closing> for ApplicationSheet {}
impl EventEmitter<OpenLetter> for ApplicationSheet {}

fn place(values: &mut ApplicationForm, field: FormField) -> &mut String {
    match field {
        FormField::Company => &mut values.company,
        FormField::Role => &mut values.role,
        FormField::PostingUrl => &mut values.posting_url,
        FormField::PortalUrl => &mut values.portal_url,
        FormField::CompanyUrl => &mut values.company_url,
        FormField::PostingText => &mut values.posting_text,
        FormField::Notes => &mut values.notes,
    }
}

const fn is_link(field: FormField) -> bool {
    matches!(
        field,
        FormField::PostingUrl | FormField::PortalUrl | FormField::CompanyUrl
    )
}

/// The address as the field shows it, after its fixed `https://`. A space at an
/// end stays while the person types.
fn address(value: &str) -> &str {
    let bare = without_scheme(value);
    if bare.len() == value.trim().len() {
        value
    } else {
        bare
    }
}

impl ApplicationSheet {
    pub fn new(
        application: Option<Application>,
        library: &Entity<LibraryView>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let owner = library.read(cx).active().map(|profile| profile.id.clone());
        let draft = application
            .clone()
            .unwrap_or_else(|| Application::new(&owner.unwrap_or_default()));
        let mut this = Self {
            library: library.clone(),
            values: ApplicationForm::of(&draft),
            draft,
            written: application,
            lines: Vec::new(),
            long: Vec::new(),
            touched: Vec::new(),
            tried: false,
            changed: false,
            tab: Tab::Details,
            found: ApplicationMatch::NoResume,
            scroll: ScrollHandle::new(),
            stage_focus: cx.focus_handle(),
            sent_focus: cx.focus_handle(),
            timer: None,
            events: vec![cx.observe_in(library, window, Self::follow)],
        };
        for (field, hint) in [
            (FormField::Role, text::ROLE_HERE),
            (FormField::Company, text::COMPANY_HERE),
            (FormField::PostingUrl, text::POSTING_URL_HERE),
            (FormField::PortalUrl, text::PORTAL_URL_HERE),
            (FormField::CompanyUrl, text::COMPANY_URL_HERE),
        ] {
            let value = place(&mut this.values, field).clone();
            let state = cx.new(|cx| {
                InputState::new(window, cx)
                    .placeholder(hint)
                    .default_value(value)
            });
            if is_link(field) {
                limit::follow(&state, cx);
            } else {
                limit::set(&state, TEXT_MAX, window, cx);
            }
            let events = cx.subscribe_in(&state, window, move |this, state, event, window, cx| {
                if matches!(event, InputEvent::Change) {
                    let value = state.read(cx).value();
                    let fits = if is_link(field) {
                        address(&value)
                    } else {
                        &value
                    };
                    this.typed(field, fits, window, cx);
                    state.update(cx, |state, cx| limit::correct(state, fits, window, cx));
                }
                this.left(field, event, window, cx);
            });
            this.events.push(events);
            this.lines.push((field, state));
        }
        for (field, rows, hint, most) in [
            (FormField::PostingText, 10, "", POSTING_MAX),
            (FormField::Notes, 12, text::NOTES_HERE.text(), NOTES_MAX),
        ] {
            let value = place(&mut this.values, field).clone();
            let state = cx.new(|cx| {
                TextareaState::new(window, cx)
                    .rows(rows)
                    .placeholder(hint)
                    .default_value(value)
            });
            limit::set(&state, most, window, cx);
            let events = cx.subscribe_in(&state, window, move |this, state, event, window, cx| {
                if matches!(event, InputEvent::Change) {
                    let value = state.read(cx).value();
                    this.typed(field, &value, window, cx);
                }
            });
            this.events.push(events);
            this.long.push((field, state));
        }
        this.compare(cx);
        this
    }

    pub const fn is_new(&self) -> bool {
        self.written.is_none()
    }

    /// A new application starts at its first field.
    pub fn focus_role(&self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some((_, state)) = self.lines.first() {
            state.update(cx, |state, cx| state.focus(window, cx));
        }
    }

    fn typed(
        &mut self,
        field: FormField,
        value: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let old = place(&mut self.values, field);
        if old != value {
            value.clone_into(old);
            self.edited(window, cx);
        }
    }

    fn left(
        &mut self,
        field: FormField,
        event: &InputEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event {
            InputEvent::Blur if !self.touched.contains(&field) => {
                self.touched.push(field);
                cx.notify();
            }
            // With nothing new to save, a save only gives it a new edit time.
            InputEvent::PressEnter { .. } if self.is_new() || self.is_dirty() => {
                self.save(window, cx);
            }
            _ => {}
        }
    }

    pub fn set_stage(&mut self, stage: Stage, window: &mut Window, cx: &mut Context<Self>) {
        if self.values.stage != stage {
            self.values.stage = stage;
            self.edited(window, cx);
        }
    }

    pub fn link_resume(&mut self, id: Option<String>, window: &mut Window, cx: &mut Context<Self>) {
        if self.values.resume_id != id {
            let letters = &self.library.read(cx).library().letters;
            self.values.link_resume(id, letters);
            self.edited(window, cx);
        }
    }

    pub(super) fn edited(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.changed = true;
        self.compare(cx);
        cx.notify();
        self.timer = Some(cx.spawn_in(window, async move |this, cx| {
            cx.background_executor().timer(PAUSE).await;
            this.update_in(cx, |this, window, cx| {
                if this.values.has_name() && this.is_dirty() {
                    this.save(window, cx);
                }
            })
            .ok();
        }));
    }

    /// Compares the posting with the résumé again.
    fn compare(&mut self, cx: &Context<Self>) {
        let resumes = &self.library.read(cx).library().resumes;
        let id = self.values.resume_id.as_deref();
        let resume = resumes.iter().find(|resume| Some(&*resume.id) == id);
        self.found = match_application(id, resume.map(AsRef::as_ref), &self.values.posting_text);
    }

    /// Another window can change the linked résumé, or delete the application.
    fn follow(&mut self, _: Entity<LibraryView>, _: &mut Window, cx: &mut Context<Self>) {
        let all = self.library.read(cx).applications();
        let gone = |written: &Application| !all.iter().any(|item| item.id == written.id);
        if self.written.as_ref().is_some_and(gone) {
            return cx.emit(Closing);
        }
        self.compare(cx);
        cx.notify();
    }

    /// What is wrong with a field, once the person left it.
    pub(super) fn problem(&self, field: FormField) -> Option<Word> {
        if !self.tried && !self.touched.contains(&field) {
            return None;
        }
        let problems = self.values.problems();
        let (_, problem) = problems.iter().find(|(at, _)| *at == field)?;
        match (problem, field) {
            (FormProblem::Required, FormField::Role) => Some(text::ROLE_REQUIRED),
            (FormProblem::Required, _) => Some(text::COMPANY_REQUIRED),
            (FormProblem::NotWebAddress, _) => Some(text::NOT_A_LINK),
            // The fields take no longer text.
            (FormProblem::TooLong(_), _) => None,
        }
    }

    /// Whether it can be saved. From now on every problem shows.
    pub(super) fn is_right(&mut self, cx: &mut Context<Self>) -> bool {
        self.tried = true;
        cx.notify();
        self.values.problems().is_empty()
    }

    pub(super) fn stored_or_draft(&self) -> &Application {
        self.written.as_ref().unwrap_or(&self.draft)
    }

    pub(super) fn save(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.timer = None;
        if !self.is_right(cx) {
            return;
        }
        self.changed = false;
        let mut next = self.stored_or_draft().clone();
        self.values.apply(&mut next, &now_iso());
        let expected = self
            .written
            .as_ref()
            .map(|written| written.revision.unwrap_or(0));
        let result = self.library.update(cx, |library, cx| {
            library.save_application(&next, expected, window, cx)
        });
        match result {
            Ok(written) => self.written = Some(written),
            Err(lanjut_core::store::SaveError::Conflict) => cx.emit(Closing),
            // What the person typed stays on the screen, to try again.
            Err(_) => self.changed = true,
        }
    }

    /// The values as they were read or written last.
    fn start(&self) -> ApplicationForm {
        ApplicationForm::of(self.stored_or_draft())
    }

    fn is_dirty(&self) -> bool {
        self.changed && self.values != self.start()
    }

    /// Runs as the sheet closes. What the person typed is kept.
    pub fn leave(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.timer = None;
        if !self.is_dirty() {
            return;
        }
        if !self.values.has_name() {
            window.push_notification(Notification::error(text::NOT_SAVED), cx);
            return;
        }
        let mut dropped = false;
        let mut old = self.start();
        for (field, problem) in self.values.problems() {
            if problem == FormProblem::NotWebAddress {
                let before = place(&mut old, field).clone();
                *place(&mut self.values, field) = before;
                dropped = true;
            }
        }
        self.save(window, cx);
        if dropped {
            window.push_notification(Notification::error(text::LINK_DROPPED), cx);
        }
    }

    pub(super) fn delete(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(written) = self.written.take() else {
            return;
        };
        self.changed = false;
        self.timer = None;
        cx.emit(Closing);
        self.library.update(cx, |library, cx| {
            library.delete_application(&written, window, cx);
        });
    }
}
