//! Which résumés are open. Only the one on screen is live. The others keep
//! their undo steps, as long as nobody else changes their files.

use gpui::{AppContext as _, Context, Entity, Focusable as _, Window};
use lanjut_core::model::Resume;
use lanjut_core::session::Session;

use crate::create::Start;
use crate::editor::{Editor, EditorEvent, OpenTab, SavedResume, ask_to_leave};
use crate::library::LibraryView;
use crate::workspace::{Page, Workspace};
use crate::{copy, files, problems};

/// The tab that shows after `id` closes: the next one, or else the one before.
fn neighbour(tabs: &[String], id: &str) -> Option<String> {
    let at = tabs.iter().position(|tab| tab == id)?;
    let next = tabs.get(at + 1);
    next.or_else(|| tabs.get(at.checked_sub(1)?)).cloned()
}

fn moved(tabs: &mut Vec<String>, id: &str, target: &str) {
    let place = |id: &str| tabs.iter().position(|tab| tab == id);
    if let (Some(from), Some(to)) = (place(id), place(target)) {
        let id = tabs.remove(from);
        tabs.insert(to, id);
    }
}

impl Workspace {
    /// The résumé that the editor holds.
    fn shown(&self, cx: &Context<Self>) -> Option<String> {
        let editor = self.editor.as_ref()?;
        Some(editor.read(cx).resume().id.clone())
    }

    /// Gives the strip its tabs, and its list of the saved résumés.
    pub fn show_tabs(&mut self, cx: &mut Context<Self>) {
        let Some(editor) = self.editor.clone() else {
            return;
        };
        let library = self.library.read(cx);
        let title = |id: &String| {
            let all = &library.library().resumes;
            let resume = all.iter().find(|resume| resume.id == *id);
            resume
                .map(|resume| resume.title.clone())
                .unwrap_or_default()
        };
        let tabs = self.tabs.iter().map(|id| OpenTab {
            id: id.clone(),
            title: title(id),
        });
        let tabs = tabs.collect();
        let mut saved: Vec<_> = library.resumes();
        saved.sort_by(|a, b| b.updated_at.cmp(&a.updated_at));
        let saved = saved.into_iter().map(|resume| SavedResume {
            id: resume.id.clone(),
            title: resume.title.clone(),
            edited: resume.updated_at.clone(),
        });
        let saved = saved.collect();
        editor.update(cx, |editor, cx| editor.set_tabs(tabs, saved, cx));
    }

    /// Runs a move away from the résumé on screen. Work that cannot be saved
    /// asks first.
    pub fn leave_editor(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
        go: impl Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static,
    ) {
        if let Some(editor) = self.editor.clone()
            && !editor.update(cx, |editor, cx| editor.save(cx))
        {
            let this = cx.entity();
            return ask_to_leave(window, cx, move |window, cx| {
                this.update(cx, |this, cx| go(this, window, cx));
            });
        }
        go(self, window, cx);
    }

    pub fn open(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        let id = id.to_owned();
        self.leave_editor(window, cx, move |this, window, cx| {
            this.show_resume(&id, window, cx);
        });
    }

    fn read(&self, id: &str, window: &mut Window, cx: &mut Context<Self>) -> Option<Resume> {
        let message = match self.store.read_resume(id) {
            Ok(Some(Ok(resume))) => return Some(resume),
            Ok(Some(Err(problem))) => problems::problem(&problem),
            Ok(None) => copy::library::MISSING.into(),
            Err(error) => error.to_string(),
        };
        files::failed(copy::library::LOAD_FAILED, message, window, cx);
        None
    }

    fn show_resume(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        let Some(resume) = self.read(id, window, cx) else {
            self.tabs.retain(|tab| tab != id);
            if self.shown(cx).as_deref() == Some(id) || self.page == Page::Library {
                self.leave(cx);
            }
            return self.show_tabs(cx);
        };
        let revision = Some(resume.revision.unwrap_or(0));
        if let Some(editor) = self.editor.clone() {
            let same = {
                let session = &editor.read(cx).session;
                session.resume().id == id && session.revision() == revision && !session.is_dirty()
            };
            if !same {
                let parked = self.parked.remove(id);
                let session = parked
                    .filter(|session| session.revision() == revision)
                    .unwrap_or_else(|| Session::stored(resume));
                let before = editor.update(cx, |editor, cx| editor.open(session, cx));
                let old = before.resume().id.clone();
                if !before.is_dirty() && self.tabs.contains(&old) && old != id {
                    self.parked.insert(old, before);
                }
            }
        } else {
            let editor = cx.new(|cx| Editor::new(self.store.clone(), Session::stored(resume), cx));
            self.editor_events = Some(cx.subscribe_in(&editor, window, Self::on_editor));
            self.editor = Some(editor);
        }
        if !self.tabs.iter().any(|tab| tab == id) {
            self.tabs.push(id.into());
        }
        self.page = Page::Editor;
        self.library.update(cx, LibraryView::reload);
        self.show_tabs(cx);
        if let Some(editor) = &self.editor {
            editor.focus_handle(cx).focus(window, cx);
        }
        cx.notify();
    }

    /// Shows the open résumé as it is on disk now, when something other than
    /// its editor wrote it.
    pub fn follow_disk(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(editor) = self.editor.clone() else {
            return;
        };
        let (id, revision, dirty) = {
            let session = &editor.read(cx).session;
            let id = session.resume().id.clone();
            (id, session.revision(), session.is_dirty())
        };
        if let Ok(Some(Ok(stored))) = self.store.read_resume(&id)
            && !dirty
            && Some(stored.revision.unwrap_or(0)) != revision
        {
            editor.update(cx, |editor, cx| {
                editor.open(Session::stored(stored), cx);
            });
        }
        self.library.update(cx, LibraryView::reload);
        self.show_tabs(cx);
        cx.notify();
        window.refresh();
    }

    fn close_tab(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        if self.shown(cx).as_deref() != Some(id) {
            self.drop_tab(id);
            return self.show_tabs(cx);
        }
        let id = id.to_owned();
        self.leave_editor(window, cx, move |this, window, cx| {
            this.go_on_without(&id, window, cx);
        });
    }

    fn drop_tab(&mut self, id: &str) {
        self.tabs.retain(|tab| tab != id);
        self.parked.remove(id);
    }

    /// Takes the tab on screen away, and shows the one beside it.
    fn go_on_without(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        let next = neighbour(&self.tabs, id);
        self.drop_tab(id);
        match next {
            Some(next) if self.page == Page::Editor => self.show_resume(&next, window, cx),
            _ => {
                self.editor = None;
                self.editor_events = None;
                self.leave(cx);
            }
        }
    }

    /// Lets go of a résumé that was deleted, without saving it again.
    pub fn forget(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        if self.shown(cx).as_deref() == Some(id) {
            self.go_on_without(id, window, cx);
        } else {
            self.drop_tab(id);
            self.show_tabs(cx);
        }
    }

    /// Goes to the library. The tabs stay for the way back.
    pub fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.leave_editor(window, cx, |this, _, cx| this.leave(cx));
    }

    fn leave(&mut self, cx: &mut Context<Self>) {
        self.page = Page::Library;
        self.library.update(cx, LibraryView::reload);
        cx.notify();
    }

    fn saved_resume(&mut self, id: &str, cx: &mut Context<Self>) -> Option<Resume> {
        if self.shown(cx).as_deref() == Some(id)
            && let Some(editor) = self.editor.clone()
        {
            editor.update(cx, |editor, cx| editor.save(cx));
            return Some(editor.read(cx).resume().clone());
        }
        self.store.read_resume(id).ok().flatten()?.ok()
    }

    fn on_editor(
        &mut self,
        _: &Entity<Editor>,
        event: &EditorEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let library = self.library.clone();
        match event {
            EditorEvent::Show(id) => self.open(id, window, cx),
            EditorEvent::Close(id) => self.close_tab(id, window, cx),
            EditorEvent::Rename(id, title) => {
                library.update(cx, |library, cx| library.rename(id, title, window, cx));
            }
            EditorEvent::Duplicate(id) => {
                let Some(resume) = self.saved_resume(id, cx) else {
                    return;
                };
                let copy = library.update(cx, |library, cx| library.copy(&resume, window, cx));
                if let Some(copy) = copy {
                    let at = self.tabs.iter().position(|tab| tab == id);
                    self.tabs.insert(at.map_or(0, |at| at + 1), copy.clone());
                    self.open(&copy, window, cx);
                }
            }
            EditorEvent::Delete(id) => {
                if let Some(resume) = self.saved_resume(id, cx) {
                    library.update(cx, |library, cx| library.ask_delete(&resume, window, cx));
                }
            }
            EditorEvent::Move(id, target) => {
                moved(&mut self.tabs, id, target);
                self.show_tabs(cx);
            }
            EditorEvent::New => self.create(Start::Sample, None, None, window, cx),
            EditorEvent::Import(resume) => {
                library.update(cx, |library, cx| library.create(resume, window, cx));
            }
            // Only the form of a profile says this.
            EditorEvent::Edited => {}
            EditorEvent::Replaced(id) => {
                self.tabs.push(id.clone());
                library.update(cx, LibraryView::reload);
                self.show_tabs(cx);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tabs() -> Vec<String> {
        ["a", "b", "c"].map(String::from).to_vec()
    }

    #[test]
    fn a_closed_tab_gives_way_to_the_one_beside_it() {
        assert_eq!(neighbour(&tabs(), "a").as_deref(), Some("b"));
        assert_eq!(neighbour(&tabs(), "c").as_deref(), Some("b"));
        assert_eq!(neighbour(&["a".into()], "a"), None);
        assert_eq!(neighbour(&tabs(), "gone"), None);
    }

    #[test]
    fn a_tab_moves_to_the_place_of_another_one() {
        let mut order = tabs();
        moved(&mut order, "c", "a");
        assert_eq!(order, ["c", "a", "b"]);
    }
}
