//! The window: the frame, and the page that is open in it.

use std::cell::Cell;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;

use gpui::{
    AnyElement, AppContext as _, Context, Entity, FocusHandle, Image, ImageFormat,
    InteractiveElement as _, IntoElement, MouseButton, ParentElement as _, Render,
    StatefulInteractiveElement as _, Styled as _, Subscription, Window, div,
    prelude::FluentBuilder as _, px,
};
use gpui_component::{ActiveTheme as _, FocusTrapElement as _, h_flex, v_flex};
use lanjut_core::feedback::{Area, Kind};
use lanjut_core::presets::Preset;
use lanjut_core::session::Session;
use lanjut_core::store::Store;
use lanjut_core::store::changes::Changes;
use lanjut_core::store::edit_lock::{EditKind, EditLocks};

use crate::create::{CreateEvent, CreateSheet, Start};
use crate::drawer::LG;
use crate::editor::Editor;
use crate::feedback::FeedbackView;
use crate::guide::GuideView;
use crate::leave::Leaving;
use crate::library::{LibraryEvent, LibraryView};
use crate::profiles::{Closing, EditHere, Mode, ProfileForm};
use crate::shell::sidebar_width;
use crate::templates::{TemplatesEvent, TemplatesView};
use crate::theme::{self, Choice};
use crate::tracker::{self, ApplicationSheet, TrackerEvent, TrackerView};
use crate::word::Word;
use crate::{copy, files, motion, preferences, ui};

static LOGO: &[u8] = include_bytes!("../../../../web/public/favicon.svg");
const SIDEBAR: &str = "sidebarWidth";
const FOLDED: &str = "sidebarFolded";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Library,
    Editor,
    Templates,
    Tracker,
    Guide,
    Feedback,
}

impl Page {
    pub const fn name(self) -> Word {
        match self {
            Self::Library => copy::shell::WORKSPACE,
            Self::Editor => copy::shell::EDITOR,
            Self::Templates => copy::shell::TEMPLATES,
            Self::Tracker => copy::shell::TRACKER,
            Self::Guide => copy::shell::GUIDE,
            Self::Feedback => copy::shell::FEEDBACK,
        }
    }
}

/// A panel that slides over the page from the right.
#[derive(Clone)]
pub enum Sheet {
    Create(Entity<CreateSheet>),
    Preferences,
    Profile(Entity<ProfileForm>),
    Application(Entity<ApplicationSheet>),
}

pub struct Workspace {
    pub store: Rc<Store>,
    pub theme: Choice,
    pub motion: motion::Choice,
    pub page: Page,
    pub logo: Arc<Image>,
    pub library: Entity<LibraryView>,
    pub editor: Option<Entity<Editor>>,
    pub templates: Option<Entity<TemplatesView>>,
    pub guide: Option<Entity<GuideView>>,
    pub feedback: Option<Entity<FeedbackView>>,
    pub tracker: Option<Entity<TrackerView>>,
    tracker_events: Option<Subscription>,
    pub sheet: Option<Sheet>,
    pub layer_focus: FocusHandle,
    /// What had the focus before the sheet or the settings opened.
    before_layer: Option<FocusHandle>,
    pub sidebar: Option<f32>,
    pub folded: bool,
    pub dragging: bool,
    pub settings_open: bool,
    pub settings_focus: FocusHandle,
    /// The list of the languages is open over the settings.
    pub language_open: Rc<Cell<bool>>,
    pub profile_open: bool,
    /// The profiles that are selected in the profile menu.
    pub picked: Vec<String>,
    /// The dialog that asks which version to keep is on screen.
    pub(crate) asks_which: bool,
    pub(crate) unsaved_open: bool,
    /// The résumés that have a tab, in the order of the strip.
    pub tabs: Vec<String>,
    /// The tabs as the settings hold them.
    pub(crate) saved_tabs: Vec<String>,
    /// The undo steps of the tabs that are not on screen.
    pub(crate) parked: HashMap<String, Session>,
    pub(crate) editor_events: Option<Subscription>,
    sheet_events: Option<Subscription>,
    /// The create sheet, while the person reports an import from it.
    waiting_sheet: Option<(Sheet, Option<Subscription>)>,
    pub(crate) locks: EditLocks,
    /// The items whose lock this window has asked for.
    pub(crate) held: Vec<(EditKind, String)>,
    pub(crate) changes: Changes,
    pub(crate) tours: crate::tours::Tours,
    _subscriptions: Vec<Subscription>,
}

impl Workspace {
    pub fn new(store: Store, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let store = Rc::new(store);
        let changes = Changes::new(&store);
        let locks = EditLocks::new(&store);
        let settings = store.settings();
        let text = |key: &str| settings.get(key).and_then(|value| value.as_str());
        let choice = text(theme::SETTING).map_or_else(Choice::default, Choice::parse);
        let motion =
            text(motion::SETTING).map_or_else(motion::Choice::default, motion::Choice::parse);
        theme::apply(choice, window, cx);
        motion::apply(motion, cx);
        crate::editor::code::load(&settings, cx);
        let library = cx.new(|cx| LibraryView::new(store.clone(), window, cx));
        let subscriptions = vec![
            cx.subscribe_in(&library, window, Self::on_library),
            // The bar shows the profile that the library is on.
            cx.observe(&library, |this: &mut Self, _, cx| {
                this.show_tabs(cx);
                cx.notify();
            }),
            cx.observe_window_appearance(window, |this, window, cx| {
                theme::apply(this.theme, window, cx);
            }),
        ];
        let tabs = Self::stored_tabs(&settings, &library.read(cx).library().resumes);
        let this = cx.weak_entity();
        window.on_window_should_close(cx, move |window, cx| {
            let Some(this) = this.upgrade() else {
                return true;
            };
            this.update(cx, |this, cx| {
                // What waits in a sheet is saved as the sheet closes.
                this.close_sheet(window, cx);
                this.leave_editor(Leaving::Window, window, cx, |_, window, _| {
                    window.remove_window();
                });
            });
            false
        });
        Self {
            theme: choice,
            motion,
            page: Page::Library,
            logo: Arc::new(Image::from_bytes(ImageFormat::Svg, LOGO.to_vec())),
            library,
            editor: None,
            templates: None,
            guide: None,
            feedback: None,
            tracker: None,
            tracker_events: None,
            sheet: None,
            layer_focus: cx.focus_handle(),
            before_layer: None,
            sidebar: settings
                .get(SIDEBAR)
                .and_then(serde_json::Value::as_f64)
                .map(|width| width as f32),
            folded: settings
                .get(FOLDED)
                .and_then(serde_json::Value::as_bool)
                .unwrap_or(false),
            dragging: false,
            settings_open: false,
            settings_focus: cx.focus_handle(),
            language_open: Rc::default(),
            profile_open: false,
            picked: Vec::new(),
            store,
            saved_tabs: tabs.clone(),
            tabs,
            asks_which: false,
            unsaved_open: false,
            parked: HashMap::new(),
            editor_events: None,
            sheet_events: None,
            waiting_sheet: None,
            locks,
            held: Vec::new(),
            changes,
            tours: crate::tours::Tours::new(&settings, cx),
            _subscriptions: subscriptions,
        }
    }

    /// Goes to the template page. It stays as the person left it.
    pub fn show_templates(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.settle(cx);
        if self.templates.is_none() {
            let library = self.library.clone();
            let view = cx.new(|cx| TemplatesView::new(library, cx));
            self._subscriptions
                .push(cx.subscribe_in(&view, window, Self::on_templates));
            self.templates = Some(view);
        } else if self.page == Page::Templates {
            // The link of the page that is open leads back to its start.
            self.update_templates(cx, |view, cx| view.pick(None, cx));
        }
        self.page = Page::Templates;
        self.library.update(cx, LibraryView::reload);
        cx.notify();
    }

    fn update_templates(
        &self,
        cx: &mut Context<Self>,
        act: impl FnOnce(&mut TemplatesView, &mut Context<TemplatesView>),
    ) {
        if let Some(view) = &self.templates {
            view.update(cx, act);
        }
    }

    fn on_templates(
        &mut self,
        _: &Entity<TemplatesView>,
        event: &TemplatesEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event {
            TemplatesEvent::Use(preset) => {
                self.create(Start::Sample, None, Some(*preset), window, cx);
            }
            TemplatesEvent::Open(id) => self.open(id, window, cx),
            // The look lands as an edit, so an undo brings the old one back.
            TemplatesEvent::Apply(id, preset) => {
                let (id, preset) = (id.clone(), *preset);
                self.open(&id, window, cx);
                if self.page != Page::Editor {
                    return;
                }
                if let Some(editor) = &self.editor {
                    editor.update(cx, |editor, cx| {
                        if editor.resume().id == id {
                            editor.change(window, cx, |resume| preset.apply(resume));
                        }
                    });
                }
            }
        }
    }

    fn on_library(
        &mut self,
        _: &Entity<LibraryView>,
        event: &LibraryEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event {
            LibraryEvent::Open(id) => self.open(id, window, cx),
            LibraryEvent::Deleted(id) => self.forget(id, window, cx),
            LibraryEvent::Rename(id, title) => self.rename(id, title, window, cx),
            LibraryEvent::Rewritten => self.follow_disk(window, cx),
            LibraryEvent::Templates => self.show_templates(window, cx),
            LibraryEvent::Create(title) => {
                self.create(Start::Sample, title.clone(), None, window, cx);
            }
        }
    }

    /// Saves a preference. The window already shows it, so a failure only
    /// costs the next start.
    pub fn remember(
        &self,
        key: &str,
        value: serde_json::Value,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Err(error) = self.store.save_setting(key, value) {
            files::failed(copy::save::FAILED, error.to_string(), window, cx);
        }
    }

    pub fn remember_sidebar(&self, window: &mut Window, cx: &mut Context<Self>) {
        self.remember(FOLDED, self.folded.into(), window, cx);
        if self.sidebar.is_some() {
            let width = sidebar_width(self.sidebar, window.viewport_size().width.into());
            self.remember(SIDEBAR, f64::from(width.round()).into(), window, cx);
        }
    }

    pub fn set_theme(&mut self, choice: Choice, window: &mut Window, cx: &mut Context<Self>) {
        self.theme = choice;
        theme::apply(choice, window, cx);
        cx.notify();
    }

    pub fn pick_theme(&mut self, choice: Choice, window: &mut Window, cx: &mut Context<Self>) {
        self.set_theme(choice, window, cx);
        self.remember(theme::SETTING, choice.id().into(), window, cx);
    }

    pub fn show_sheet(&mut self, sheet: Sheet, window: &mut Window, cx: &mut Context<Self>) {
        self.before_layer = window.focused(cx);
        self.sheet = Some(sheet);
        self.layer_focus.focus(window, cx);
        cx.notify();
    }

    pub fn show_settings(&mut self, open: bool, _: &mut Window, cx: &mut Context<Self>) {
        self.settings_open = open;
        cx.notify();
    }

    pub fn close_sheet(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // What the person typed is kept.
        match self.sheet.take() {
            Some(Sheet::Profile(form)) => {
                form.update(cx, |form, cx| form.leave(window, cx));
            }
            Some(Sheet::Application(form)) => {
                form.update(cx, |form, cx| form.leave(window, cx));
            }
            _ => {}
        }
        self.sheet_events = None;
        if let Some(before) = self.before_layer.take() {
            before.focus(window, cx);
        }
        cx.notify();
    }

    pub fn show_profile(&mut self, mode: Mode, window: &mut Window, cx: &mut Context<Self>) {
        let active = self
            .library
            .read(cx)
            .active()
            .map(|active| active.id.clone());
        if let Some(id) = active.filter(|_| mode == Mode::Active) {
            self.hold(EditKind::Profile, &id);
            self.library.update(cx, LibraryView::reload);
        }
        let form = cx.new(|cx| ProfileForm::new(mode, &self.library, window, cx));
        let closing = cx.subscribe_in(&form, window, |this, _, _: &Closing, window, cx| {
            this.close_sheet(window, cx);
        });
        let taking = cx.subscribe_in(&form, window, |this, form, _: &EditHere, window, cx| {
            if let Some(id) = form.read(cx).stored_id() {
                this.edit_here(EditKind::Profile, &id, window, cx);
            }
        });
        self.sheet_events = Some(Subscription::join(closing, taking));
        self.show_sheet(Sheet::Profile(form), window, cx);
        self.follow_locks(window, cx);
    }

    /// Goes to the job tracker. It starts with no search and every stage.
    pub fn show_tracker(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.settle(cx);
        self.library.update(cx, LibraryView::reload);
        let view = cx.new(|cx| TrackerView::new(self.library.clone(), window, cx));
        self.tracker_events = Some(cx.subscribe_in(
            &view,
            window,
            |this, _, TrackerEvent::Open(id), window, cx| {
                this.show_application(id.as_deref(), window, cx);
            },
        ));
        self.tracker = Some(view);
        self.page = Page::Tracker;
        cx.notify();
    }

    /// Opens an application of the active profile, or a new one.
    pub fn show_application(
        &mut self,
        id: Option<&str>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let all = self.library.read(cx).applications();
        let stored = id.and_then(|id| all.iter().find(|item| item.id == id));
        if id.is_some() && stored.is_none() {
            return;
        }
        let stored = stored.cloned();
        let form = cx.new(|cx| ApplicationSheet::new(stored, &self.library, window, cx));
        self.sheet_events = Some(cx.subscribe_in(
            &form,
            window,
            |this, _, _: &tracker::Closing, window, cx| this.close_sheet(window, cx),
        ));
        self.show_sheet(Sheet::Application(form.clone()), window, cx);
        if id.is_none() {
            form.update(cx, |form, cx| form.focus_role(window, cx));
        }
    }

    pub fn create(
        &mut self,
        start: Start,
        title: Option<String>,
        look: Option<Preset>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let profile = self.library.read(cx).active().cloned();
        let sheet = cx.new(|cx| CreateSheet::new(start, title, profile, look, cx));
        self.sheet_events = Some(
            cx.subscribe_in(&sheet, window, |this, _, event, window, cx| match event {
                CreateEvent::Cancelled => this.close_sheet(window, cx),
                CreateEvent::Created(resume, leftovers) => {
                    this.close_sheet(window, cx);
                    this.library.update(cx, |library, cx| {
                        library.create(resume, leftovers, window, cx);
                    });
                }
                CreateEvent::ReportImport => {
                    // The file and the choices wait for the way back.
                    let events = this.sheet_events.take();
                    this.waiting_sheet = this.sheet.take().map(|sheet| (sheet, events));
                    this.show_feedback_about(Some((Kind::Bug, Area::Import)), window, cx);
                }
            }),
        );
        self.show_sheet(Sheet::Create(sheet), window, cx);
    }

    /// The create sheet shows again after a report about an import.
    fn bring_sheet_back(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.sheet.is_none()
            && let Some((sheet, events)) = self.waiting_sheet.take()
        {
            self.sheet_events = events;
            self.show_sheet(sheet, window, cx);
        }
    }

    fn sheet_layer(&self, window: &Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let sheet = self.sheet.clone()?;
        if let Some(low) = self.low_sheet(&sheet, window, cx) {
            return Some(low);
        }
        let room = f32::from(window.viewport_size().width);
        let share = if room < LG { 1.0 } else { 0.96 };
        let (width, content) = match sheet {
            Sheet::Create(sheet) => ((room * share).min(1344.0), sheet.into_any_element()),
            Sheet::Profile(form) => ((room * 0.94).min(704.0), form.into_any_element()),
            Sheet::Application(form) => (room.min(576.0), form.into_any_element()),
            Sheet::Preferences => (
                (room * 0.96).min(704.0),
                preferences::view(self, cx).into_any_element(),
            ),
        };
        let panel = v_flex()
            .size_full()
            .bg(theme::card(cx))
            .shadow(vec![ui::shadow(10.0, 24.0, -4.0, 0.2)])
            .on_key_down(cx.listener(|this, event: &gpui::KeyDownEvent, window, cx| {
                if event.keystroke.key == "escape" {
                    this.close_sheet(window, cx);
                }
            }))
            .child(content)
            .focus_trap("sheet", &self.layer_focus);
        Some(
            h_flex()
                .absolute()
                .inset_0()
                .occlude()
                .bg(gpui::black().opacity(if theme::extra(cx).dark { 0.4 } else { 0.12 }))
                .child(
                    div()
                        .id("sheet-backdrop")
                        .flex_1()
                        .h_full()
                        .on_click(cx.listener(|this, _, window, cx| this.close_sheet(window, cx))),
                )
                .child(div().w(px(width)).h_full().flex_none().child(panel))
                .into_any_element(),
        )
    }
}

impl Workspace {
    /// Whether nothing on the page waits for another thread.
    pub fn is_drawn(&self, cx: &gpui::App) -> bool {
        let sheet = match &self.sheet {
            Some(Sheet::Create(sheet)) => sheet.read(cx).is_drawn(),
            _ => true,
        };
        let page = match (self.page, &self.editor, &self.templates) {
            (Page::Editor, Some(editor), _) => editor.read(cx).is_drawn(cx),
            (Page::Templates, _, Some(templates)) => templates.read(cx).is_drawn(),
            (Page::Guide, ..) => {
                let guide = self.guide.as_ref();
                guide.is_none_or(|guide| guide.read(cx).is_drawn(cx))
            }
            _ => self.library.read(cx).is_drawn(),
        };
        sheet && page
    }
}

impl Render for Workspace {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        crate::after::run(window, cx);
        crate::file_drag::wake(window, cx);
        self.follow_tours(window, cx);
        if self.page != Page::Feedback && self.waiting_sheet.is_some() {
            cx.defer_in(window, Self::bring_sheet_back);
        }
        let room = f32::from(window.viewport_size().width) - self.sidebar_space(window) - 1.0;
        let view = match (self.page, &self.editor) {
            (Page::Editor, Some(editor)) => editor.clone().into_any_element(),
            (Page::Templates, _) if self.templates.is_some() => {
                self.update_templates(cx, |view, _| view.set_room(room));
                div()
                    .size_full()
                    .children(self.templates.clone())
                    .into_any_element()
            }
            (Page::Tracker, _) if self.tracker.is_some() => {
                if let Some(view) = &self.tracker {
                    view.update(cx, |view, _| view.set_room(room));
                }
                div()
                    .size_full()
                    .children(self.tracker.clone())
                    .into_any_element()
            }
            (Page::Guide, _) => div()
                .size_full()
                .children(self.guide_page(room, cx))
                .into_any_element(),
            (Page::Feedback, _) => div()
                .size_full()
                .children(self.feedback.clone())
                .into_any_element(),
            _ => {
                self.library.update(cx, |library, _| library.set_room(room));
                let whole = gpui::StyleRefinement::default().size_full();
                self.library.clone().cached(whole).into_any_element()
            }
        };
        h_flex()
            .id("workspace")
            .relative()
            .size_full()
            .items_start()
            .bg(cx.theme().background)
            .text_color(cx.theme().foreground)
            .when(self.dragging, |this| {
                this.cursor_ew_resize()
                    .on_mouse_move(
                        cx.listener(|this, event: &gpui::MouseMoveEvent, window, cx| {
                            this.drag_sidebar(event.position.x.into(), window, cx);
                        }),
                    )
                    .on_mouse_up(
                        MouseButton::Left,
                        cx.listener(|this, _, window, cx| {
                            this.dragging = false;
                            this.remember_sidebar(window, cx);
                            cx.notify();
                        }),
                    )
            })
            .child(self.sidebar(window, cx))
            .child(self.sidebar_edge(cx))
            .child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .child(self.navbar(cx))
                    .child(div().flex_1().min_h_0().w_full().child(view)),
            )
            .child(self.settings_layer(window, cx))
            .children(self.narrow_layer(window, cx))
            .children(self.sheet_layer(window, cx))
            .children(self.tour_layer(window, cx))
    }
}
