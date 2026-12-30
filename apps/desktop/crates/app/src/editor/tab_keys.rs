//! The keyboard of the tabs: a new name, the order, and the list of the "+".

use gpui::{Context, Focusable as _, KeyDownEvent, Window};
use gpui_component::{WindowExt as _, notification::Notification};

use super::{Editor, EditorEvent};
use crate::files;

impl Editor {
    /// Saves the new name. One that is too short says so. The field then stays
    /// after an Enter, and the old name comes back when the field lost the
    /// focus.
    pub(super) fn finish_rename(
        &mut self,
        by_enter: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some((id, input, _)) = &self.tabs.renaming else {
            return;
        };
        let (id, title) = (id.clone(), input.read(cx).value().trim().to_owned());
        let was = self.tabs.open.iter().find(|tab| tab.id == id);
        let was = was.map(|tab| self.title_of_tab(tab));
        if was.as_ref().is_some_and(|was| *was == title) {
            return self.end_rename(cx);
        }
        if let Some(problem) = files::title_problem(&title) {
            window.push_notification(Notification::error(problem), cx);
            if !by_enter {
                self.end_rename(cx);
            }
            return;
        }
        self.end_rename(cx);
        cx.emit(EditorEvent::Rename(id, title));
    }

    pub(crate) fn end_rename(&mut self, cx: &mut Context<Self>) {
        self.tabs.renaming = None;
        cx.notify();
    }

    /// The keys of a tab: F2 names it, and Alt+Shift with an arrow moves it.
    pub(super) fn on_tab_key(
        &mut self,
        id: &str,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // The field of a name keeps its keys.
        if self.tabs.renaming.is_some() {
            return;
        }
        let keys = &event.keystroke;
        let moves = keys.modifiers.alt && keys.modifiers.shift && !keys.modifiers.control;
        let step: isize = match keys.key.as_str() {
            "f2" => return self.start_rename(id, window, cx),
            "left" if moves => -1,
            "right" if moves => 1,
            _ => return,
        };
        cx.stop_propagation();
        let at = self.tabs.open.iter().position(|tab| tab.id == id);
        let beside = at.and_then(|at| self.tabs.open.get(at.checked_add_signed(step)?));
        if let Some(beside) = beside {
            cx.emit(EditorEvent::Move(id.into(), beside.id.clone()));
        }
    }

    /// The keys of the list of the "+": the arrows walk through it, and Enter
    /// in the search opens the first match.
    pub(super) fn on_list_key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let search = self.tabs.search.as_ref().map(|(input, _)| input.clone());
        match event.keystroke.key.as_str() {
            "down" => window.focus_next(cx),
            "up" => window.focus_prev(cx),
            "enter" => {
                let Some(search) = search else {
                    return;
                };
                let query = search.read(cx).value().trim().to_owned();
                let searches = search.focus_handle(cx).is_focused(window);
                let first = self
                    .tabs
                    .listed(&query)
                    .first()
                    .map(|found| found.id.clone());
                match first {
                    Some(id) if searches && !query.is_empty() => {
                        self.show_list(false, window, cx);
                        cx.emit(EditorEvent::Show(id));
                    }
                    _ => return,
                }
            }
            _ => return,
        }
        cx.stop_propagation();
    }
}
