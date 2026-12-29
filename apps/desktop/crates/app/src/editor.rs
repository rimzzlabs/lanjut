//! The editor of one résumé: its changes, its undo steps, and its saves. The
//! forms are in `form.rs`.

use std::collections::HashMap;
use std::rc::Rc;
use std::time::{Duration, Instant};

use gpui::{
    AppContext as _, Context, Entity, EventEmitter, FocusHandle, Focusable,
    InteractiveElement as _, IntoElement, ParentElement as _, Render, Styled as _, Subscription,
    Task, Window, actions, div, prelude::FluentBuilder as _, px,
};
use gpui_component::{
    ActiveTheme as _, Disableable as _, Icon, Sizable as _, WindowExt as _,
    alert::Alert,
    button::{Button, ButtonVariant, ButtonVariants as _},
    h_flex, h_resizable,
    input::{InputEvent, InputState, TextareaState},
    menu::{DropdownMenu as _, PopupMenuItem},
    notification::Notification,
    resizable_panel,
    spinner::Spinner,
    v_flex,
};
use gpui_kit_assets::IconName;
use lanjut_core::model::Resume;
use lanjut_core::session::Session;
use lanjut_core::store::{SaveError, Store};

use crate::field::Field;
use crate::files::{self, Format};
use crate::preview::Preview;
use crate::{copy, problems};

actions!(lanjut, [Undo, Redo, Save, Bold, Italic]);

pub const CONTEXT: &str = "LanjutEditor";
/// The pause in the edits after which they are saved.
const PAUSE: Duration = Duration::from_millis(600);
/// The longest that an edit waits while the person keeps typing.
const LONGEST_WAIT: Duration = Duration::from_secs(4);
const CHECK_SHOWS: Duration = Duration::from_secs(2);

pub enum EditorEvent {
    Closed,
}

enum SaveState {
    Rest,
    Waiting,
    /// A write just landed. The check shows for a moment.
    Landed,
    Failed(SaveError),
}

/// The part of the form that is open.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Panel {
    Document,
    Header,
    Section(String),
}

pub enum Input {
    Line(Entity<InputState>),
    Area(Entity<TextareaState>),
}

pub struct Editor {
    store: Rc<Store>,
    pub(crate) session: Session,
    pub(crate) inputs: HashMap<Field, (Input, Subscription)>,
    pub(crate) panel: Option<Panel>,
    pub(crate) entry: Option<String>,
    preview: Entity<Preview>,
    state: SaveState,
    waiting_since: Option<Instant>,
    timer: Option<Task<()>>,
    focus: FocusHandle,
}

impl EventEmitter<EditorEvent> for Editor {}

impl Focusable for Editor {
    fn focus_handle(&self, _: &gpui::App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Editor {
    pub fn new(store: Rc<Store>, resume: Resume, cx: &mut Context<Self>) -> Self {
        let preview = cx.new(|cx| Preview::new(&resume, cx));
        Self {
            store,
            session: Session::stored(resume),
            inputs: HashMap::new(),
            panel: Some(Panel::Header),
            entry: None,
            preview,
            state: SaveState::Rest,
            waiting_since: None,
            timer: None,
            focus: cx.focus_handle(),
        }
    }

    pub fn resume(&self) -> &Resume {
        self.session.resume()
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
        let changed = self.session.edit(Instant::now(), change);
        self.session.end_step();
        if changed {
            self.changed(cx);
            self.refresh_inputs(window, cx);
        }
    }

    fn typed(&mut self, field: &Field, text: &str, cx: &mut Context<Self>) {
        if self
            .session
            .edit(Instant::now(), |resume| field.write(resume, text))
        {
            self.changed(cx);
        }
    }

    fn changed(&mut self, cx: &mut Context<Self>) {
        let resume = self.session.resume();
        self.preview
            .update(cx, |preview, cx| preview.show(resume, cx));
        self.schedule_save(cx);
        cx.notify();
    }

    pub fn undo(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.session.undo() {
            self.changed(cx);
            self.refresh_inputs(window, cx);
        }
    }

    pub fn redo(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.session.redo() {
            self.changed(cx);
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
                    if !field.agrees(resume, &state.read(cx).value()) {
                        state.update(cx, |state, cx| state.set_value(text, window, cx));
                    }
                }
                Input::Area(state) => {
                    if !field.agrees(resume, &state.read(cx).value()) {
                        state.update(cx, |state, cx| state.set_value(text, window, cx));
                    }
                }
            }
            true
        });
    }

    fn on_input<M>(
        this: &mut Self,
        field: &Field,
        event: &InputEvent,
        text: impl FnOnce(&M, &Context<Self>) -> String,
        state: &Entity<M>,
        cx: &mut Context<Self>,
    ) where
        M: 'static,
    {
        match event {
            InputEvent::Change => {
                let text = text(state.read(cx), cx);
                this.typed(field, &text, cx);
            }
            InputEvent::Blur => this.session.end_step(),
            _ => {}
        }
    }

    pub(crate) fn line(
        &mut self,
        field: Field,
        placeholder: &'static str,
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
        let subscription = cx.subscribe_in(&state, window, move |this, state, event, _, cx| {
            Self::on_input(
                this,
                &target,
                event,
                |state: &InputState, _| state.value().to_string(),
                state,
                cx,
            );
        });
        self.inputs
            .insert(field, (Input::Line(state.clone()), subscription));
        state
    }

    pub(crate) fn area(
        &mut self,
        field: Field,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Entity<TextareaState> {
        if let Some((Input::Area(state), _)) = self.inputs.get(&field) {
            return state.clone();
        }
        let text = field.read(self.resume()).unwrap_or_default();
        let state = cx.new(|cx| {
            TextareaState::new(window, cx)
                .auto_grow(4, 14)
                .default_value(text)
        });
        let target = field.clone();
        let subscription = cx.subscribe_in(&state, window, move |this, state, event, _, cx| {
            Self::on_input(
                this,
                &target,
                event,
                |state: &TextareaState, _| state.value().to_string(),
                state,
                cx,
            );
        });
        self.inputs
            .insert(field, (Input::Area(state.clone()), subscription));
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

    fn leave(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.save(cx) {
            cx.emit(EditorEvent::Closed);
            return;
        }
        let editor = cx.entity();
        ask_to_leave(window, cx, move |_, cx| {
            editor.update(cx, |_, cx| cx.emit(EditorEvent::Closed));
        });
    }

    fn open(&mut self, session: Session, cx: &mut Context<Self>) {
        self.session = session;
        self.inputs.clear();
        self.panel = Some(Panel::Header);
        self.entry = None;
        self.state = SaveState::Rest;
        self.timer = None;
        self.waiting_since = None;
        let resume = self.session.resume();
        self.preview
            .update(cx, |preview, cx| preview.show(resume, cx));
        cx.notify();
    }

    fn open_saved_version(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        match self.store.read_resume(&self.resume().id) {
            Ok(Some(Ok(resume))) => self.open(Session::stored(resume), cx),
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
            Ok(session) => self.open(session, cx),
            Err(error) => {
                files::failed(copy::save::FAILED, problems::save_error(&error), window, cx);
            }
        }
    }

    fn save_mark(&self, cx: &Context<Self>) -> impl IntoElement {
        let mark = div().size_4().flex().items_center().justify_center();
        match &self.state {
            SaveState::Rest => mark,
            SaveState::Waiting => mark.child(Spinner::new().xsmall()),
            SaveState::Landed => mark.child(
                Icon::new(IconName::Check)
                    .xsmall()
                    .text_color(cx.theme().link),
            ),
            SaveState::Failed(_) => mark.child(
                Icon::new(IconName::TriangleAlert)
                    .xsmall()
                    .text_color(cx.theme().danger),
            ),
        }
    }

    fn save_notice(&self, cx: &mut Context<Self>) -> Option<impl IntoElement> {
        let SaveState::Failed(error) = &self.state else {
            return None;
        };
        let (title, body) = match error {
            SaveError::Conflict => (
                copy::save::CONFLICT_TITLE,
                copy::save::CONFLICT_BODY.to_string(),
            ),
            SaveError::Refused(problem) => (copy::save::REFUSED_TITLE, problems::problem(problem)),
            SaveError::Io(error) => (
                copy::save::IO_TITLE,
                format!("{} ({error})", copy::save::IO_BODY),
            ),
        };
        let conflict = matches!(error, SaveError::Conflict);
        let retry = matches!(error, SaveError::Io(_));
        let actions = h_flex()
            .gap_2()
            .when(conflict, |this| {
                this.child(
                    Button::new("open-saved")
                        .small()
                        .outline()
                        .label(copy::save::LOAD_SAVED)
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.open_saved_version(window, cx);
                        })),
                )
            })
            .when(!retry, |this| {
                this.child(
                    Button::new("keep-copy")
                        .small()
                        .outline()
                        .label(copy::save::KEEP_COPY)
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.keep_as_copy(window, cx);
                        })),
                )
            })
            .when(retry, |this| {
                this.child(
                    Button::new("save-again")
                        .small()
                        .outline()
                        .label(copy::save::TRY_AGAIN)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.save(cx);
                        })),
                )
            });
        Some(
            v_flex()
                .p_3()
                .gap_2()
                .border_b_1()
                .border_color(cx.theme().border)
                .child(Alert::error("save-failed", body).title(title))
                .child(actions),
        )
    }

    fn toolbar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let title = self.resume().title.trim();
        let title = if title.is_empty() {
            copy::library::UNTITLED
        } else {
            title
        };
        let editor = cx.entity();
        h_flex()
            .h(px(52.0))
            .flex_none()
            .px_3()
            .gap_2()
            .border_b_1()
            .border_color(cx.theme().border)
            .child(
                Button::new("back")
                    .ghost()
                    .icon(IconName::ArrowLeft)
                    .label(copy::editor::BACK)
                    .on_click(cx.listener(|this, _, window, cx| this.leave(window, cx))),
            )
            .child(self.save_mark(cx))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .child(title.to_string()),
            )
            .child(
                Button::new("undo")
                    .ghost()
                    .icon(IconName::Undo2)
                    .accessibility_label(copy::editor::UNDO)
                    .tooltip_with_action(copy::editor::UNDO, &Undo, Some(CONTEXT))
                    .disabled(!self.session.can_undo())
                    .on_click(cx.listener(|this, _, window, cx| this.undo(window, cx))),
            )
            .child(
                Button::new("redo")
                    .ghost()
                    .icon(IconName::Redo2)
                    .accessibility_label(copy::editor::REDO)
                    .tooltip_with_action(copy::editor::REDO, &Redo, Some(CONTEXT))
                    .disabled(!self.session.can_redo())
                    .on_click(cx.listener(|this, _, window, cx| this.redo(window, cx))),
            )
            .child(
                Button::new("export")
                    .primary()
                    .icon(IconName::Download)
                    .label(copy::editor::EXPORT)
                    .dropdown_menu(move |menu, _, _| {
                        Format::ALL.into_iter().fold(menu, |menu, format| {
                            let editor = editor.clone();
                            menu.item(PopupMenuItem::new(format.label()).on_click(
                                move |_, window, cx| {
                                    let resume = editor.read(cx).resume().clone();
                                    files::export(
                                        resume.clone(),
                                        &resume.title,
                                        format,
                                        window,
                                        cx,
                                    );
                                },
                            ))
                        })
                    }),
            )
    }
}

/// Asks before unsaved work goes away.
pub fn ask_to_leave(
    window: &mut Window,
    cx: &mut gpui::App,
    leave: impl Fn(&mut Window, &mut gpui::App) + 'static,
) {
    let leave = Rc::new(leave);
    window.open_alert_dialog(cx, move |alert, _, _| {
        let leave = leave.clone();
        alert
            .title(copy::save::LEAVE_TITLE)
            .description(copy::save::LEAVE_BODY)
            .show_cancel(true)
            .cancel_text(copy::save::STAY)
            .ok_text(copy::save::LEAVE)
            .ok_variant(ButtonVariant::Danger)
            .on_ok(move |_, window, cx| {
                leave(window, cx);
                true
            })
    });
}

impl Render for Editor {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let form = self.form(window, cx);
        v_flex()
            .size_full()
            .key_context(CONTEXT)
            .track_focus(&self.focus)
            .on_action(cx.listener(|this, _: &Undo, window, cx| this.undo(window, cx)))
            .on_action(cx.listener(|this, _: &Redo, window, cx| this.redo(window, cx)))
            .on_action(cx.listener(|this, _: &Save, _, cx| {
                this.save(cx);
            }))
            .child(self.toolbar(cx))
            .children(self.save_notice(cx))
            .child(
                div().flex_1().min_h_0().child(
                    h_resizable("editor-panels")
                        .child(
                            resizable_panel()
                                .size(px(500.0))
                                .size_range(px(380.0)..px(760.0))
                                .child(form),
                        )
                        .child(resizable_panel().child(self.preview.clone())),
                ),
            )
    }
}
