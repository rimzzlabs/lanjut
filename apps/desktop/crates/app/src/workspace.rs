//! The window: the frame, and the page that is open in it.

use std::rc::Rc;
use std::sync::Arc;

use gpui::{
    AnyElement, AppContext as _, Context, Entity, FocusHandle, Focusable as _, Image, ImageFormat,
    InteractiveElement as _, IntoElement, MouseButton, ParentElement as _, Render,
    StatefulInteractiveElement as _, Styled as _, Subscription, Window, div,
    prelude::FluentBuilder as _, px,
};
use gpui_component::{ActiveTheme as _, FocusTrapElement as _, h_flex, v_flex};
use lanjut_core::store::Store;

use crate::create::{CreateEvent, CreateSheet, Start};
use crate::editor::{Editor, EditorEvent, ask_to_leave};
use crate::library::{LibraryEvent, LibraryView};
use crate::shell::sidebar_width;
use crate::theme::{self, Choice};
use crate::{copy, files, motion, preferences, problems, ui};

static LOGO: &[u8] = include_bytes!("../../../../web/public/favicon.svg");
const SIDEBAR: &str = "sidebarWidth";
const FOLDED: &str = "sidebarFolded";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Library,
    Editor,
}

impl Page {
    pub const fn name(self) -> &'static str {
        match self {
            Self::Library => copy::shell::WORKSPACE,
            Self::Editor => copy::shell::EDITOR,
        }
    }
}

/// A panel that slides over the page from the right.
#[derive(Clone)]
pub enum Sheet {
    Create(Entity<CreateSheet>),
    Preferences,
}

pub struct Workspace {
    pub store: Rc<Store>,
    pub theme: Choice,
    pub motion: motion::Choice,
    pub page: Page,
    pub logo: Arc<Image>,
    pub library: Entity<LibraryView>,
    pub editor: Option<Entity<Editor>>,
    pub sheet: Option<Sheet>,
    pub layer_focus: FocusHandle,
    /// What had the focus before the sheet or the settings opened.
    before_layer: Option<FocusHandle>,
    pub sidebar: Option<f32>,
    pub folded: bool,
    pub dragging: bool,
    pub settings_open: bool,
    pub profile_open: bool,
    editor_events: Option<Subscription>,
    sheet_events: Option<Subscription>,
    _subscriptions: Vec<Subscription>,
}

impl Workspace {
    pub fn new(store: Store, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let store = Rc::new(store);
        let settings = store.settings();
        let text = |key: &str| settings.get(key).and_then(|value| value.as_str());
        let choice = text(theme::SETTING).map_or_else(Choice::default, Choice::parse);
        let motion =
            text(motion::SETTING).map_or_else(motion::Choice::default, motion::Choice::parse);
        theme::apply(choice, window, cx);
        motion::apply(motion, cx);
        let library = cx.new(|cx| LibraryView::new(store.clone(), window, cx));
        let subscriptions = vec![
            cx.subscribe_in(&library, window, Self::on_library),
            // The bar shows the profile that the library is on.
            cx.observe(&library, |_, _, cx| cx.notify()),
            cx.observe_window_appearance(window, |this, window, cx| {
                theme::apply(this.theme, window, cx);
            }),
        ];
        let this = cx.weak_entity();
        window.on_window_should_close(cx, move |window, cx| {
            let editor = this.upgrade().and_then(|this| this.read(cx).editor.clone());
            let saved = editor.is_none_or(|editor| editor.update(cx, |editor, cx| editor.save(cx)));
            if !saved {
                ask_to_leave(window, cx, |window, _| window.remove_window());
            }
            saved
        });
        Self {
            theme: choice,
            motion,
            page: Page::Library,
            logo: Arc::new(Image::from_bytes(ImageFormat::Svg, LOGO.to_vec())),
            library,
            editor: None,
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
            profile_open: false,
            store,
            editor_events: None,
            sheet_events: None,
            _subscriptions: subscriptions,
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
            LibraryEvent::Create(title) => {
                self.create(Start::Sample, title.clone(), window, cx);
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

    pub fn show_settings(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.before_layer = window.focused(cx);
        self.settings_open = true;
        self.layer_focus.focus(window, cx);
        cx.notify();
    }

    pub fn close_settings(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.settings_open = false;
        if let Some(before) = self.before_layer.take() {
            before.focus(window, cx);
        }
        cx.notify();
    }

    pub fn close_sheet(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.sheet = None;
        self.sheet_events = None;
        if let Some(before) = self.before_layer.take() {
            before.focus(window, cx);
        }
        cx.notify();
    }

    pub fn create(
        &mut self,
        start: Start,
        title: Option<String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let profile = self.library.read(cx).active().cloned();
        let sheet = cx.new(|cx| CreateSheet::new(start, title, profile, cx));
        self.sheet_events = Some(
            cx.subscribe_in(&sheet, window, |this, _, event, window, cx| match event {
                CreateEvent::Cancelled => this.close_sheet(window, cx),
                CreateEvent::Created(resume) => {
                    this.close_sheet(window, cx);
                    this.library
                        .update(cx, |library, cx| library.create(resume, window, cx));
                }
            }),
        );
        self.show_sheet(Sheet::Create(sheet), window, cx);
    }

    pub fn open(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        let resume = match self.store.read_resume(id) {
            Ok(Some(Ok(resume))) => resume,
            Ok(Some(Err(problem))) => {
                let message = problems::problem(&problem);
                files::failed(copy::library::LOAD_FAILED, message, window, cx);
                return self.leave(cx);
            }
            Ok(None) => return self.leave(cx),
            Err(error) => {
                files::failed(copy::library::LOAD_FAILED, error.to_string(), window, cx);
                return;
            }
        };
        let editor = cx.new(|cx| Editor::new(self.store.clone(), resume, cx));
        self.editor_events =
            Some(
                cx.subscribe_in(&editor, window, |this, _, event, _, cx| match event {
                    EditorEvent::Closed => this.leave(cx),
                }),
            );
        editor.focus_handle(cx).focus(window, cx);
        self.editor = Some(editor);
        self.page = Page::Editor;
        cx.notify();
    }

    /// Goes to the library. Work that cannot be saved asks first.
    pub fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(editor) = self.editor.clone()
            && !editor.update(cx, |editor, cx| editor.save(cx))
        {
            let this = cx.entity();
            return ask_to_leave(window, cx, move |_, cx| {
                this.update(cx, |this, cx| this.leave(cx));
            });
        }
        self.leave(cx);
    }

    fn leave(&mut self, cx: &mut Context<Self>) {
        self.editor = None;
        self.editor_events = None;
        self.page = Page::Library;
        self.library.update(cx, LibraryView::reload);
        cx.notify();
    }

    fn sheet_layer(&self, window: &Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let sheet = self.sheet.clone()?;
        let room = f32::from(window.viewport_size().width);
        let (width, content) = match sheet {
            Sheet::Create(sheet) => ((room * 0.96).min(1344.0), sheet.into_any_element()),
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

impl Render for Workspace {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let room = f32::from(window.viewport_size().width) - self.sidebar_space(window) - 1.0;
        let view = match (self.page, &self.editor) {
            (Page::Editor, Some(editor)) => editor.clone().into_any_element(),
            _ => {
                self.library.update(cx, |library, _| library.set_room(room));
                self.library.clone().into_any_element()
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
            .children(self.settings_layer(window, cx))
            .children(self.sheet_layer(window, cx))
    }
}
