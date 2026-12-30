//! The editor of one résumé: its changes, its undo steps, and its saves. The
//! parts that show are in the files of `editor/`.

pub mod code;
mod content;
mod custom;
mod dates;
mod desk;
mod document;
pub(crate) mod drag;
mod entries;
mod grid;
mod inputs;
mod layout;
mod leftovers;
pub mod letter;
mod links;
mod narrow;
pub mod page_text;
mod panel;
mod paste;
mod photo;
mod saving;
mod scroll;
mod styling;
mod tab_keys;
pub(crate) mod tab_name;
mod tabs;

use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

use gpui::{
    AnyElement, AppContext as _, Context, Entity, EventEmitter, FocusHandle, Focusable, Image,
    InteractiveElement as _, IntoElement, MouseButton, ParentElement as _, Render, ScrollHandle,
    Styled as _, Subscription, Task, Window, actions, prelude::FluentBuilder as _,
};
use gpui_component::{
    h_flex,
    input::{self, InputEvent, InputState},
    v_flex,
};

use lanjut_core::edit;
use lanjut_core::import::Imported;
use lanjut_core::model::Resume;
use lanjut_core::readiness::{self, Readiness};
use lanjut_core::registry::SectionKind;
use lanjut_core::scene::Scene;
use lanjut_core::session::{Session, StepKind};
use lanjut_core::store::{SaveError, Store};

use crate::conflict::Kind;
use crate::drawer::Layer;
use crate::edit_lock::{self, Hold};
use crate::field::Field;
use crate::limit;
use crate::moving;
use crate::preview::Preview;
use crate::rescue;
use crate::rich::{RichEvent, RichField};
use crate::word::Word;

pub use self::document::DocumentTab;
pub use self::panel::Tab;
pub use self::saving::Unsaved;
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
    Import(Box<Imported>),
    /// The person wants to report an import that went wrong.
    ReportImport,
    /// "Edit here", while another window edits the résumé.
    EditHere,
    /// Another window wrote or deleted the file first.
    Conflict,
    /// What the document menu asks for.
    Letter(letter::LetterAct),
    /// The person changed the profile that this form is for.
    Edited,
    /// Enter in a field of one line.
    Enter,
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
    /// Reads the readiness of the last edit away from the window's thread.
    reading_readiness: Option<Task<()>>,
    /// The first page in each template, for the Layout tab.
    looks: Vec<Option<Arc<Scene>>>,
    /// Whether they still show the résumé before its last edit.
    looks_old: bool,
    looks_task: Option<Task<()>>,
    pub(crate) state: SaveState,
    /// What another window did to the file, if it got there first.
    conflict: Option<Kind>,
    waiting_since: Option<Instant>,
    timer: Option<Task<()>>,
    focus: FocusHandle,
    /// The width of the side panel after a drag.
    width: Option<f32>,
    resizing: bool,
    panel_scroll: ScrollHandle,
    readiness_open: bool,
    /// The sheet with the forms, in a window with no room for the panel.
    forms_open: bool,
    forms_layer: Layer,
    date_open: Option<dates::Open>,
    /// What a row that is dragged goes over.
    drop: Option<(String, String)>,
    /// Whether the keyboard moves that row, and not the pointer.
    carried: bool,
    /// What the panel scrolls to when it draws next.
    aim: scroll::Aim,
    pub(crate) document: Option<DocumentTab>,
    leftovers: leftovers::Leftovers,
    pub(crate) tabs: tabs::Tabs,
    pub(crate) letters: letter::Letters,
    /// The address that a link had on each platform, by its id.
    link_memory: HashMap<(String, &'static str), String>,
    /// The links whose field the person left once. Only these show an error.
    pub(crate) left_links: HashSet<String>,
    /// The photo as an image, with the text that it was read from.
    photo: Option<(String, Arc<Image>)>,
    pub(crate) code: code::Code,
    /// Another window edits the résumé, so nothing changes it here.
    pub(crate) hold: Hold,
    /// The notice over a frozen résumé.
    notice: FocusHandle,
    /// The document and the panel, while they are frozen.
    inside: [FocusHandle; 2],
    pub(crate) page: page_text::PageText,
    /// How far the whole page is in, as one page gives way to another.
    arrival: f32,
}

impl EventEmitter<EditorEvent> for Editor {}

impl Focusable for Editor {
    fn focus_handle(&self, _: &gpui::App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Editor {
    pub fn new(store: Rc<Store>, session: Session, cx: &mut Context<Self>) -> Self {
        let editor = cx.weak_entity();
        let preview = cx.new(|cx| Preview::new(session.resume(), Some(editor), cx));
        let mut this = Self {
            store,
            readiness: Readiness {
                percent: 0,
                checks: Vec::new(),
            },
            reading_readiness: None,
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
            conflict: None,
            waiting_since: None,
            timer: None,
            focus: cx.focus_handle(),
            width: None,
            resizing: false,
            panel_scroll: ScrollHandle::new(),
            readiness_open: false,
            forms_open: false,
            forms_layer: Layer::new(cx),
            date_open: None,
            drop: None,
            carried: false,
            aim: scroll::Aim::default(),
            document: None,
            leftovers: leftovers::Leftovers::default(),
            tabs: tabs::Tabs::default(),
            letters: letter::Letters::default(),
            link_memory: HashMap::new(),
            left_links: HashSet::new(),
            photo: None,
            code: code::Code::default(),
            hold: Hold::None,
            notice: cx.focus_handle(),
            inside: [cx.focus_handle(), cx.focus_handle()],
            page: page_text::PageText::default(),
            arrival: 1.0,
        };
        this.read_readiness(cx);
        this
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
            .on_action(|_: &input::Undo, _, _| {})
            .on_action(|_: &input::Redo, _, _| {})
            .child(personal)
            .children(
                summary.map(|section| self.body_form(&section, SectionKind::Summary, window, cx)),
            )
    }

    pub fn resume(&self) -> &Resume {
        self.session.resume()
    }

    /// How far the page of the editor is in, from 0 to 1. Its parts come in
    /// from their sides.
    pub const fn arrive(&mut self, share: f32) {
        self.arrival = share;
    }

    /// How far a part still is from its place, in pixels.
    pub(crate) fn off(&self, full: f32, cx: &gpui::App) -> gpui::Pixels {
        gpui::px(crate::motion::distance(full, self.arrival, cx).round())
    }

    pub fn is_drawn(&self, cx: &gpui::App) -> bool {
        let read = self.looks_task.is_none() && self.reading_readiness.is_none();
        read && self.preview.read(cx).is_drawn() && self.code.is_read()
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
        self.settle_code(cx);
        if !self.is_frozen() && self.session.edit(Instant::now(), change) {
            self.changed(cx);
            self.refresh_inputs(window, cx);
        }
    }

    pub fn is_frozen(&self) -> bool {
        self.hold.is_frozen()
    }

    /// Freezes the résumé, or lets the person edit it again.
    pub fn set_hold(&mut self, hold: Hold, window: &mut Window, cx: &mut Context<Self>) {
        if self.hold == hold {
            return;
        }
        self.hold = hold;
        if hold.is_frozen() {
            self.close_page(cx);
            self.resizing = false;
            self.date_open = None;
            self.let_go();
            self.readiness_open = false;
        } else {
            self.refresh_inputs(window, cx);
        }
        cx.notify();
    }

    /// Puts a frozen part under its cover. The keyboard cannot stay in it.
    fn frozen_part(
        &self,
        part: usize,
        content: AnyElement,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> gpui::Div {
        let inside = &self.inside[part];
        let holder = gpui::div().relative();
        if !self.is_frozen() {
            return holder.child(content);
        }
        if inside.contains_focused(window, cx) {
            self.notice.focus(window, cx);
        }
        let over = if part == 0 {
            let take = cx.listener(|_, _, _, cx| cx.emit(EditorEvent::EditHere));
            let item = crate::copy::conflict::RESUME;
            edit_lock::notice(self.hold, item, &self.notice, take, cx)
        } else {
            edit_lock::cover(cx).into_any_element()
        };
        let content = v_flex()
            .size_full()
            .min_h_0()
            .track_focus(inside)
            .child(content);
        holder.child(content).child(over)
    }

    fn changed(&mut self, cx: &mut Context<Self>) {
        self.code.outdated();
        if self.of_profile {
            cx.emit(EditorEvent::Edited);
            return cx.notify();
        }
        self.show_page(false, cx);
        self.read_readiness(cx);
        self.looks_old = true;
        self.schedule_save(cx);
        cx.notify();
    }

    fn read_readiness(&mut self, cx: &mut Context<Self>) {
        let resume = self.session.resume().clone();
        self.reading_readiness = Some(cx.spawn(async move |this, cx| {
            let read = cx.background_spawn(async move { readiness::measure(&resume) });
            let readiness = read.await;
            this.update(cx, |this, cx| {
                this.reading_readiness = None;
                if this.readiness != readiness {
                    this.readiness = readiness;
                    cx.notify();
                }
            })
            .ok();
        }));
    }

    pub fn undo(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.shows_letter() {
            return self.step_letter(StepKind::Undo, window, cx);
        }
        self.settle_code(cx);
        if self.is_frozen() || self.undo_emptied_name(window, cx) {
            return;
        }
        if self.session.undo() {
            self.changed(cx);
            self.refresh_inputs(window, cx);
        }
    }

    pub fn redo(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.shows_letter() {
            return self.step_letter(StepKind::Redo, window, cx);
        }
        if !self.is_frozen() && self.session.redo() {
            self.changed(cx);
            self.refresh_inputs(window, cx);
        }
    }

    /// Shows the résumé's text in every input that says something else, and
    /// drops the inputs of what is gone.
    fn refresh_inputs(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.follow_document(window, cx);
        let resume = self.session.resume();
        for inputs in [&mut self.inputs, &mut self.page.inputs] {
            inputs::follow(inputs, resume, window, cx);
        }
        self.follow_letter_inputs(window, cx);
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
        match &field {
            Field::ContactLabel(_) => limit::set(&state, lanjut_core::links::LABEL_MAX, window, cx),
            Field::Color(_) => limit::set(&state, "#rrggbb".len(), window, cx),
            _ => limit::follow(&state, cx),
        }
        let target = field.clone();
        let subscription =
            cx.subscribe_in(&state, window, move |this, state, event, window, cx| {
                match event {
                    InputEvent::Change if this.is_frozen() => {}
                    InputEvent::Change => {
                        let text = state.read(cx).value().to_string();
                        let write = |resume: &mut Resume| target.write(resume, &text);
                        let edited = this.session.edit(Instant::now(), write);
                        // Only the digits of a number stay, and a pasted address
                        // can move a link to its platform.
                        if matches!(target, Field::Header("phone") | Field::LinkUrl(_))
                            && !target.agrees(this.resume(), &text)
                            && let Some(shown) = target.read(this.resume())
                        {
                            state.update(cx, |state, cx| {
                                limit::correct(state, &shown, window, cx);
                            });
                        }
                        if edited {
                            this.changed(cx);
                            // A pasted address can move a link to its platform, and
                            // the field then shows only the rest of it.
                            if matches!(target, Field::LinkUrl(_) | Field::ContactLabel(_))
                                || this.has_page_form()
                            {
                                this.refresh_inputs(window, cx);
                            }
                        }
                    }
                    InputEvent::Blur => {
                        this.session.end_step();
                        if let Field::LinkUrl(id) = &target {
                            this.left_links.insert(id.clone());
                        }
                    }
                    InputEvent::PressEnter { .. } => cx.emit(EditorEvent::Enter),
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
        copy: (Word, Word),
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Entity<RichField> {
        if let Some((Input::Rich(state), _)) = self.inputs.get(&field) {
            return state.clone();
        }
        let doc = field.doc(self.resume()).cloned();
        let state = cx.new(|cx| RichField::new(doc.as_ref(), copy.0, copy.1, window, cx));
        let target = field.clone();
        let subscription =
            cx.subscribe_in(
                &state,
                window,
                move |this, state, event, _, cx| match event {
                    RichEvent::Changed if this.is_frozen() => {}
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
                            this.changed(cx);
                        }
                    }
                    RichEvent::Left => this.session.end_step(),
                    // Only a text on the page sends these.
                    RichEvent::Done | RichEvent::Next(_) | RichEvent::Link => {}
                },
            );
        self.inputs
            .insert(field, (Input::Rich(state.clone()), subscription));
        state
    }

    /// Shows another résumé, and gives the undo steps of the one before.
    pub fn open(&mut self, session: Session, cx: &mut Context<Self>) -> Session {
        let before = std::mem::replace(&mut self.session, session);
        rescue::forget(&before.resume().id);
        // A letter stays only over its own résumé.
        if before.resume().id != self.resume().id {
            self.put_letter_away();
        }
        self.inputs.clear();
        self.looks.clear();
        self.looks_old = true;
        self.part = None;
        self.date_open = None;
        self.let_go();
        self.readiness_open = false;
        self.document = None;
        self.code = code::Code::default();
        self.left_links.clear();
        self.leave_page();
        self.link_memory.clear();
        self.state = SaveState::Rest;
        self.conflict = None;
        self.timer = None;
        self.waiting_since = None;
        self.panel_scroll.set_offset(gpui::Point::default());
        self.read_readiness(cx);
        self.show_page(true, cx);
        cx.notify();
        before
    }
}

impl Drop for Editor {
    fn drop(&mut self) {
        rescue::forget(&self.resume().id);
        self.put_letter_away();
    }
}

impl Render for Editor {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.settle_page(window, cx);
        let coding = self.is_coding(cx);
        let panel = (!coding && !Self::is_narrow(window)).then(|| {
            let panel = self.panel(window, cx).into_any_element();
            let off = self.off(48.0, cx);
            self.frozen_part(1, panel, window, cx)
                .relative()
                .left(off)
                .h_full()
                .flex_none()
        });
        let body = if coding {
            self.code_workspace(window, cx)
        } else {
            self.desk(window, cx).into_any_element()
        };
        let body = self.frozen_part(0, body, window, cx);
        let flies = self.arrival < 1.0;
        let id = self.document_key();
        let other = moving::entrance("other-resume", &id, flies, window, cx).opacity();
        let mode = moving::entrance("form-or-code", &coding, flies, window, cx);
        let body = body.opacity(mode.opacity());
        let panel = panel.map(|panel| panel.opacity(other * mode.opacity()));
        h_flex()
            .size_full()
            .items_start()
            .key_context(CONTEXT)
            .track_focus(&self.focus)
            .on_action(cx.listener(|this, _: &Undo, window, cx| this.undo(window, cx)))
            .on_action(cx.listener(|this, _: &Redo, window, cx| this.redo(window, cx)))
            // A field with nothing left to undo stops there.
            .on_action(|_: &input::Undo, _, _| {})
            .on_action(|_: &input::Redo, _, _| {})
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
                    .child(
                        gpui::div()
                            .relative()
                            .w_full()
                            .top(-self.off(12.0, cx))
                            .child(self.strip(window, cx)),
                    )
                    .child(body.flex().flex_col().flex_1().min_h_0().w_full()),
            )
            .children(panel)
    }
}
