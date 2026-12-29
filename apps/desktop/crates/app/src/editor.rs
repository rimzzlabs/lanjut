//! The editor of one résumé: its changes, its undo steps, and its saves. The
//! parts that show are in the files of `editor/`.

mod content;
mod custom;
mod dates;
mod desk;
mod document;
mod drag;
mod entries;
mod grid;
mod layout;
mod links;
mod notice;
mod panel;
mod photo;
mod styling;
mod tabs;

use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

use gpui::{
    AnyElement, AppContext as _, Context, Entity, EventEmitter, FocusHandle, Focusable, Image,
    InteractiveElement as _, IntoElement, MouseButton, ParentElement as _, Render, ScrollHandle,
    Styled as _, Subscription, Task, Window, actions, prelude::FluentBuilder as _,
};
use gpui_component::{
    WindowExt as _, h_flex,
    input::{InputEvent, InputState},
    notification::Notification,
    v_flex,
};

use lanjut_core::edit;
use lanjut_core::model::Resume;
use lanjut_core::readiness::{self, Readiness};
use lanjut_core::registry::SectionKind;
use lanjut_core::scene::Scene;
use lanjut_core::session::Session;
use lanjut_core::store::{SaveError, Store};

use crate::field::Field;
use crate::files;
use crate::preview::Preview;
use crate::rich::{RichEvent, RichField};
use crate::{copy, problems};

pub use self::document::DocumentTab;
pub use self::notice::ask_to_leave;
pub use self::panel::Tab;
pub use self::tabs::{OpenTab, SavedResume};

actions!(lanjut, [Undo, Redo, Save, PastePhoto]);

pub const CONTEXT: &str = "LanjutEditor";
/// The pause in the edits after which they are saved.
const PAUSE: Duration = Duration::from_millis(600);
/// The longest that an edit waits while the person keeps typing.
const LONGEST_WAIT: Duration = Duration::from_secs(4);
const CHECK_SHOWS: Duration = Duration::from_secs(2);

/// What a tab asks of the window.
pub enum EditorEvent {
    Show(String),
    Close(String),
    Rename(String, String),
    Duplicate(String),
    Delete(String),
    /// Puts a tab in the place of another one.
    Move(String, String),
    New,
    /// Saves a résumé that a file held as a new one.
    Import(Box<Resume>),
    /// The résumé on screen is another file now.
    Replaced(String),
    /// The person changed the profile that this form is for.
    Edited,
}

pub(crate) enum SaveState {
    Rest,
    Waiting,
    /// A write just landed. The check shows for a moment.
    Landed,
    Failed(SaveError),
}

/// The part of the Content tab that is open.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Part {
    Personal,
    Section(String),
}

pub enum Input {
    Line(Entity<InputState>),
    Rich(Entity<RichField>),
}

pub struct Editor {
    store: Rc<Store>,
    pub(crate) session: Session,
    pub(crate) inputs: HashMap<Field, (Input, Subscription)>,
    pub(crate) tab: Tab,
    pub(crate) part: Option<Part>,
    /// It holds the fields of a profile, so nothing previews or saves them here.
    of_profile: bool,
    preview: Entity<Preview>,
    readiness: Readiness,
    /// The first page in each template, for the Layout tab.
    looks: Vec<Option<Arc<Scene>>>,
    /// Whether they still show the résumé before its last edit.
    looks_old: bool,
    looks_task: Option<Task<()>>,
    state: SaveState,
    waiting_since: Option<Instant>,
    timer: Option<Task<()>>,
    focus: FocusHandle,
    /// The width of the side panel after a drag.
    width: Option<f32>,
    resizing: bool,
    panel_scroll: ScrollHandle,
    readiness_open: bool,
    /// The date menu that is open: its entry, and whether it is the end date.
    date_open: Option<(String, bool)>,
    /// Whether that menu opens over its button, and not under it.
    date_above: bool,
    /// What a row that is dragged goes over.
    drop: Option<(String, String)>,
    pub(crate) document: Option<DocumentTab>,
    pub(crate) tabs: tabs::Tabs,
    /// The address that a link had on each platform, by its id.
    link_memory: HashMap<(String, &'static str), String>,
    /// The photo as an image, with the text that it was read from.
    photo: Option<(String, Arc<Image>)>,
}

impl EventEmitter<EditorEvent> for Editor {}

impl Focusable for Editor {
    fn focus_handle(&self, _: &gpui::App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Editor {
    pub fn new(store: Rc<Store>, session: Session, cx: &mut Context<Self>) -> Self {
        let preview = cx.new(|cx| Preview::new(session.resume(), cx));
        Self {
            store,
            readiness: readiness::measure(session.resume()),
            session,
            inputs: HashMap::new(),
            tab: Tab::Content,
            part: None,
            of_profile: false,
            preview,
            looks: Vec::new(),
            looks_old: true,
            looks_task: None,
            state: SaveState::Rest,
            waiting_since: None,
            timer: None,
            focus: cx.focus_handle(),
            width: None,
            resizing: false,
            panel_scroll: ScrollHandle::new(),
            readiness_open: false,
            date_open: None,
            date_above: false,
            drop: None,
            document: None,
            tabs: tabs::Tabs::default(),
            link_memory: HashMap::new(),
            photo: None,
        }
    }

    /// The fields of a profile, in the shape of a résumé that is never saved.
    pub fn of_profile(store: Rc<Store>, resume: Resume, cx: &mut Context<Self>) -> Self {
        let mut fields = Self::new(store, Session::stored(resume), cx);
        fields.of_profile = true;
        fields
    }

    /// The form of a profile: the personal information, then the summary.
    pub fn profile_fields(
        &mut self,
        under_names: Option<AnyElement>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> gpui::Div {
        let sections = &self.resume().sections;
        let summary = sections
            .iter()
            .find(|section| section.kind() == Some(SectionKind::Summary))
            .cloned();
        let personal = self.personal_form(under_names, window, cx);
        v_flex()
            .w_full()
            .gap(gpui::px(32.0))
            .key_context(CONTEXT)
            .track_focus(&self.focus)
            .on_action(cx.listener(|this, _: &Undo, window, cx| this.undo(window, cx)))
            .on_action(cx.listener(|this, _: &Redo, window, cx| this.redo(window, cx)))
            .child(personal)
            .children(
                summary.map(|section| self.body_form(&section, SectionKind::Summary, window, cx)),
            )
    }

    pub fn resume(&self) -> &Resume {
        self.session.resume()
    }

    pub fn is_drawn(&self, cx: &gpui::App) -> bool {
        self.looks_task.is_none() && self.preview.read(cx).is_drawn()
    }

    pub fn preview(&self) -> &Entity<Preview> {
        &self.preview
    }

    /// Changes the résumé from a control that is not a text input.
    pub fn change(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
        change: impl FnOnce(&mut Resume),
    ) {
        self.session.end_step();
        self.adjust(window, cx, change);
        self.session.end_step();
    }

    /// The same for a control that moves in steps, such as a slider. The steps
    /// that follow each other fast make one undo step.
    pub fn adjust(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
        change: impl FnOnce(&mut Resume),
    ) {
        if self.session.edit(Instant::now(), change) {
            self.changed(window, cx);
            self.refresh_inputs(window, cx);
        }
    }

    fn changed(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.of_profile {
            self.show_history(window, cx);
            cx.emit(EditorEvent::Edited);
            return cx.notify();
        }
        let resume = self.session.resume();
        self.preview
            .update(cx, |preview, cx| preview.show(resume, false, cx));
        self.readiness = readiness::measure(resume);
        self.looks_old = true;
        self.show_history(window, cx);
        self.schedule_save(cx);
        cx.notify();
    }

    /// Tells the rich text fields whether their undo and redo do something.
    fn show_history(&self, _: &Window, cx: &mut Context<Self>) {
        let (undo, redo) = (self.session.can_undo(), self.session.can_redo());
        for (input, _) in self.inputs.values() {
            if let Input::Rich(field) = input {
                field.update(cx, |field, _| field.set_history(undo, redo));
            }
        }
    }

    pub fn undo(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.session.undo() {
            self.changed(window, cx);
            self.refresh_inputs(window, cx);
        }
    }

    pub fn redo(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.session.redo() {
            self.changed(window, cx);
            self.refresh_inputs(window, cx);
        }
    }

    /// Shows the résumé's text in every input that says something else, and
    /// drops the inputs of what is gone.
    fn refresh_inputs(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let resume = self.session.resume();
        self.inputs.retain(|field, (input, _)| {
            let Some(text) = field.read(resume) else {
                return false;
            };
            match input {
                Input::Line(state) => {
                    // A color that is not whole yet stays while other things
                    // change.
                    let typing = matches!(field, Field::Color(_)) && {
                        use gpui::Focusable as _;
                        state.focus_handle(cx).is_focused(window)
                    };
                    if !typing && !field.agrees(resume, &state.read(cx).value()) {
                        state.update(cx, |state, cx| state.set_value(text, window, cx));
                    }
                }
                Input::Rich(state) => {
                    let doc = field.doc(resume);
                    state.update(cx, |state, cx| state.show(doc, cx));
                }
            }
            true
        });
    }

    pub(crate) fn line(
        &mut self,
        field: Field,
        placeholder: impl Into<gpui::SharedString>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Entity<InputState> {
        if let Some((Input::Line(state), _)) = self.inputs.get(&field) {
            return state.clone();
        }
        let text = field.read(self.resume()).unwrap_or_default();
        let state = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(placeholder)
                .default_value(text)
        });
        let target = field.clone();
        let subscription =
            cx.subscribe_in(&state, window, move |this, state, event, window, cx| {
                match event {
                    InputEvent::Change => {
                        let text = state.read(cx).value().to_string();
                        let write = |resume: &mut Resume| target.write(resume, &text);
                        if this.session.edit(Instant::now(), write) {
                            this.changed(window, cx);
                            // A pasted address can move a link to its platform, and
                            // the field then shows only the rest of it.
                            if matches!(target, Field::LinkUrl(_) | Field::ContactLabel(_)) {
                                this.refresh_inputs(window, cx);
                            }
                        }
                    }
                    InputEvent::Blur => this.session.end_step(),
                    _ => {}
                }
                cx.notify();
            });
        self.inputs
            .insert(field, (Input::Line(state.clone()), subscription));
        state
    }

    pub(crate) fn rich(
        &mut self,
        field: Field,
        copy: (&'static str, &'static str),
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Entity<RichField> {
        if let Some((Input::Rich(state), _)) = self.inputs.get(&field) {
            return state.clone();
        }
        let doc = field.doc(self.resume()).cloned();
        let (undo, redo) = (self.session.can_undo(), self.session.can_redo());
        let state = cx.new(|cx| {
            let mut state = RichField::new(doc.as_ref(), copy.0, copy.1, window, cx);
            state.set_history(undo, redo);
            state
        });
        let target = field.clone();
        let subscription = cx.subscribe_in(
            &state,
            window,
            move |this, state, event, window, cx| match event {
                RichEvent::Changed => {
                    let doc = state.read(cx).doc(target.doc(this.session.resume()));
                    let Field::Entry {
                        section,
                        entry,
                        key,
                        ..
                    } = &target
                    else {
                        return;
                    };
                    let changed = this.session.edit(Instant::now(), |resume| {
                        edit::set_rich(resume, (section, entry), key, doc);
                    });
                    if changed {
                        this.changed(window, cx);
                    }
                }
                RichEvent::Left => this.session.end_step(),
                RichEvent::Undo => this.undo(window, cx),
                RichEvent::Redo => this.redo(window, cx),
            },
        );
        self.inputs
            .insert(field, (Input::Rich(state.clone()), subscription));
        state
    }

    fn schedule_save(&mut self, cx: &mut Context<Self>) {
        let since = *self.waiting_since.get_or_insert_with(Instant::now);
        if matches!(self.state, SaveState::Rest | SaveState::Landed) {
            self.state = SaveState::Waiting;
        }
        if self.timer.is_some() && since.elapsed() > LONGEST_WAIT {
            return;
        }
        self.timer = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(PAUSE).await;
            this.update(cx, |this, cx| {
                this.save(cx);
            })
            .ok();
        }));
    }

    /// Writes what waits. Gives whether nothing is left to save.
    pub fn save(&mut self, cx: &mut Context<Self>) -> bool {
        self.waiting_since = None;
        if !self.session.is_dirty() {
            return true;
        }
        let result = self.session.save(&self.store);
        cx.notify();
        if let Err(error) = result {
            self.timer = None;
            self.state = SaveState::Failed(error);
            return false;
        }
        self.state = SaveState::Landed;
        self.timer = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(CHECK_SHOWS).await;
            this.update(cx, |this, cx| {
                this.state = SaveState::Rest;
                this.timer = None;
                cx.notify();
            })
            .ok();
        }));
        true
    }

    /// Whether another program changed the file first.
    pub fn has_conflict(&self) -> bool {
        matches!(self.state, SaveState::Failed(SaveError::Conflict))
    }

    /// Shows another résumé, and gives the undo steps of the one before.
    pub fn open(&mut self, session: Session, cx: &mut Context<Self>) -> Session {
        let before = std::mem::replace(&mut self.session, session);
        self.inputs.clear();
        self.looks.clear();
        self.looks_old = true;
        self.part = None;
        self.date_open = None;
        self.readiness_open = false;
        self.document = None;
        self.link_memory.clear();
        self.state = SaveState::Rest;
        self.timer = None;
        self.waiting_since = None;
        self.panel_scroll.set_offset(gpui::Point::default());
        let resume = self.session.resume();
        self.readiness = readiness::measure(resume);
        self.preview.update(cx, |preview, cx| {
            preview.show(resume, true, cx);
        });
        cx.notify();
        before
    }

    fn open_saved_version(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        match self.store.read_resume(&self.resume().id) {
            Ok(Some(Ok(resume))) => {
                self.open(Session::stored(resume), cx);
            }
            Ok(Some(Err(problem))) => {
                files::failed(copy::save::FAILED, problems::problem(&problem), window, cx);
            }
            Ok(None) => {
                window.push_notification(Notification::warning(copy::save::GONE), cx);
            }
            Err(error) => files::failed(copy::save::FAILED, error.to_string(), window, cx),
        }
    }

    pub fn keep_as_copy(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let title = copy::library::copy_of(&self.resume().title);
        match self.session.save_as_copy(&self.store, &title) {
            Ok(session) => {
                let id = session.resume().id.clone();
                self.open(session, cx);
                cx.emit(EditorEvent::Replaced(id));
            }
            Err(error) => {
                files::failed(copy::save::FAILED, problems::save_error(&error), window, cx);
            }
        }
    }
}

impl Render for Editor {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let panel = self.panel(window, cx);
        h_flex()
            .size_full()
            .items_start()
            .key_context(CONTEXT)
            .track_focus(&self.focus)
            .on_action(cx.listener(|this, _: &Undo, window, cx| this.undo(window, cx)))
            .on_action(cx.listener(|this, _: &Redo, window, cx| this.redo(window, cx)))
            .on_action(cx.listener(|this, _: &Save, _, cx| {
                this.save(cx);
            }))
            .on_action(cx.listener(Self::paste_photo))
            .when(self.resizing, |this| {
                this.cursor_ew_resize()
                    .on_mouse_move(
                        cx.listener(|this, event: &gpui::MouseMoveEvent, window, cx| {
                            this.resize(event.position.x.into(), window, cx);
                        }),
                    )
                    .on_mouse_up(
                        MouseButton::Left,
                        cx.listener(|this, _, _, cx| {
                            this.resizing = false;
                            cx.notify();
                        }),
                    )
            })
            .child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .child(self.strip(window, cx))
                    .children(self.save_notice(cx))
                    .child(self.desk(window, cx)),
            )
            .child(panel)
    }
}
