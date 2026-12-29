//! The window: the library, or the editor of one résumé.

use std::rc::Rc;

use gpui::{
    AppContext as _, Context, Entity, Focusable as _, IntoElement, ParentElement as _, Render,
    Styled as _, Subscription, Window, div,
};
use gpui_component::ActiveTheme as _;
use lanjut_core::store::Store;

use crate::editor::{Editor, EditorEvent, ask_to_leave};
use crate::library::{LibraryEvent, LibraryView};
use crate::theme::{self, Choice};
use crate::{copy, files, problems};

pub struct Workspace {
    store: Rc<Store>,
    theme: Choice,
    pub library: Entity<LibraryView>,
    pub editor: Option<Entity<Editor>>,
    editor_events: Option<Subscription>,
    _subscriptions: Vec<Subscription>,
}

impl Workspace {
    pub fn new(store: Store, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let store = Rc::new(store);
        let choice = store
            .settings()
            .get(theme::SETTING)
            .and_then(|value| value.as_str())
            .map_or_else(Choice::default, Choice::parse);
        theme::apply(choice, window, cx);
        let library = cx.new(|cx| LibraryView::new(store.clone(), choice, cx));
        let subscriptions = vec![
            cx.subscribe_in(&library, window, Self::on_library),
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
            store,
            theme: choice,
            library,
            editor: None,
            editor_events: None,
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
            LibraryEvent::Theme(choice) => {
                self.set_theme(*choice, window, cx);
                // The next start reads it. The window already shows it.
                let value = choice.id().into();
                if let Err(error) = self.store.save_setting(theme::SETTING, value) {
                    files::failed(copy::save::FAILED, error.to_string(), window, cx);
                }
            }
        }
    }

    pub fn set_theme(&mut self, choice: Choice, window: &mut Window, cx: &mut Context<Self>) {
        self.theme = choice;
        theme::apply(choice, window, cx);
    }

    pub fn open(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        let resume = match self.store.read_resume(id) {
            Ok(Some(Ok(resume))) => resume,
            Ok(Some(Err(problem))) => {
                let message = problems::problem(&problem);
                files::failed(copy::library::LOAD_FAILED, message, window, cx);
                return self.close(window, cx);
            }
            Ok(None) => return self.close(window, cx),
            Err(error) => {
                files::failed(copy::library::LOAD_FAILED, error.to_string(), window, cx);
                return;
            }
        };
        let editor = cx.new(|cx| Editor::new(self.store.clone(), resume, cx));
        self.editor_events =
            Some(
                cx.subscribe_in(&editor, window, |this, _, event, window, cx| match event {
                    EditorEvent::Closed => this.close(window, cx),
                }),
            );
        editor.focus_handle(cx).focus(window, cx);
        self.editor = Some(editor);
        cx.notify();
    }

    pub fn close(&mut self, _: &mut Window, cx: &mut Context<Self>) {
        self.editor = None;
        self.editor_events = None;
        self.library.update(cx, LibraryView::reload);
        cx.notify();
    }
}

impl Render for Workspace {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = match &self.editor {
            Some(editor) => editor.clone().into_any_element(),
            None => self.library.clone().into_any_element(),
        };
        div()
            .size_full()
            .bg(cx.theme().background)
            .text_color(cx.theme().foreground)
            .child(view)
    }
}
