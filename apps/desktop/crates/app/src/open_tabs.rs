//! Which résumés are open. Only the one on screen is live. The others keep
//! their undo steps, as long as nobody else changes their files.

use std::sync::Arc;
use std::time::Duration;

use gpui::{AppContext as _, Context, Entity, Focusable as _, Window};
use gpui_component::{WindowExt as _, notification::Notification};
use lanjut_core::feedback::{Area, Kind};
use lanjut_core::model::Resume;
use lanjut_core::session::Session;
use lanjut_core::store::edit_lock::EditKind;
use serde_json::Value;

use crate::create::Start;
use crate::editor::{Editor, EditorEvent, OpenTab, SavedResume};
use crate::leave::Leaving;
use crate::library::LibraryView;
use crate::workspace::{Page, Workspace};
use crate::{copy, files, problems};

/// The tab that shows after `id` closes: the next one, or else the one before.
fn neighbour(tabs: &[String], id: &str) -> Option<String> {
    let at = tabs.iter().position(|tab| tab == id)?;
    let next = tabs.get(at + 1);
    next.or_else(|| tabs.get(at.checked_sub(1)?)).cloned()
}

/// Gives `id` the place of `target`. Only the visible tabs change places: a tab
/// of another profile keeps its own.
fn moved(tabs: &mut [String], visible: &[String], id: &str, target: &str) {
    let mut order = visible.to_vec();
    let place = |id: &str| order.iter().position(|tab| tab == id);
    let (Some(from), Some(to)) = (place(id), place(target)) else {
        return;
    };
    let id = order.remove(from);
    order.insert(to, id);
    let places = tabs.iter_mut().filter(|tab| visible.contains(tab));
    for (tab, next) in places.zip(order) {
        *tab = next;
    }
}

fn rename_failed(window: &mut Window, cx: &mut Context<Workspace>) {
    let note = Notification::error(copy::editor::tabs::RENAME_FAILED);
    window.push_notification(note, cx);
}

const TABS: &str = "openTabs";
/// A motion is over by then.
const PAUSE: Duration = Duration::from_millis(600);

impl Workspace {
    /// The résumé that the editor holds.
    pub(crate) fn shown(&self, cx: &Context<Self>) -> Option<String> {
        let editor = self.editor.as_ref()?;
        Some(editor.read(cx).resume().id.clone())
    }

    /// The tabs of the active profile and the one on screen. Those of the other
    /// profiles stay open and come back with their profile.
    fn visible_tabs(&self, cx: &Context<Self>) -> Vec<String> {
        let shown = self.shown(cx);
        let listed = self.library.read(cx).resumes();
        let shows = |id: &&String| {
            shown.as_ref() == Some(id) || listed.iter().any(|resume| resume.id == **id)
        };
        self.tabs.iter().filter(shows).cloned().collect()
    }

    /// The tabs come back at the next start. The window shows them already, so
    /// a failure only costs that. The write waits until the new tab is in.
    fn remember_tabs(&mut self, cx: &mut Context<Self>) {
        if self.saved_tabs == self.tabs {
            self.tabs_timer = None;
        } else if self.tabs_timer.is_none() {
            self.tabs_timer = Some(cx.spawn(async move |this, cx| {
                cx.background_executor().timer(PAUSE).await;
                this.update(cx, |this, _| this.save_tabs()).ok();
            }));
        }
    }

    /// Writes the tabs now, if they changed.
    pub(crate) fn save_tabs(&mut self) {
        self.tabs_timer = None;
        if self.saved_tabs != self.tabs {
            self.saved_tabs.clone_from(&self.tabs);
            self.store.save_setting(TABS, self.tabs.clone().into()).ok();
        }
    }

    /// The tabs of the last time, without the résumés that are gone.
    pub fn stored_tabs(
        settings: &serde_json::Map<String, Value>,
        resumes: &[Arc<Resume>],
    ) -> Vec<String> {
        let stored = settings.get(TABS).and_then(Value::as_array);
        let ids = stored.into_iter().flatten().filter_map(Value::as_str);
        let mut tabs: Vec<String> = Vec::new();
        for id in ids {
            let exists = resumes.iter().any(|resume| resume.id == id);
            if exists && !tabs.iter().any(|tab| tab == id) {
                tabs.push(id.into());
            }
        }
        tabs
    }

    /// Gives the strip its tabs, and its list of the saved résumés.
    pub fn show_tabs(&mut self, cx: &mut Context<Self>) {
        self.remember_tabs(cx);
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
        let tabs = self.visible_tabs(cx).into_iter().map(|id| OpenTab {
            title: title(&id),
            id,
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
        self.show_letters(cx);
    }

    /// Saves what waits, before a page takes the place of the editor. Work
    /// that cannot be saved stays open behind that page.
    pub fn settle(&self, cx: &mut Context<Self>) {
        if let Some(editor) = &self.editor {
            editor.update(cx, |editor, cx| editor.save(cx));
        }
    }

    pub fn open(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        // The way back to work that is still open, with what is not saved.
        let waits = |editor: &Entity<Editor>| {
            let editor = editor.read(cx);
            editor.resume().id == id && editor.unsaved(cx).is_some()
        };
        if self.editor.as_ref().is_some_and(waits) {
            self.page = Page::Editor;
            self.settle(cx);
            self.ask_which(window, cx);
            return cx.notify();
        }
        let id = id.to_owned();
        self.leave_editor(Leaving::Switch, window, cx, move |this, window, cx| {
            this.show_resume(&id, window, cx);
        });
    }

    /// Goes to a letter of any résumé, with the résumé under it.
    pub fn show_letter_of(
        &mut self,
        resume: &str,
        letter: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.close_sheet(window, cx);
        let (resume, letter) = (resume.to_owned(), letter.to_owned());
        self.leave_editor(Leaving::Switch, window, cx, move |this, window, cx| {
            this.show_resume(&resume, window, cx);
            if this.shown(cx).as_ref() == Some(&resume) {
                this.show_letter(&letter, false, window, cx);
            }
        });
    }

    /// Gives a résumé another name, as one undo step of its tab. A name that
    /// was not saved goes away again.
    pub fn rename(&mut self, id: &str, title: &str, window: &mut Window, cx: &mut Context<Self>) {
        let editor = self.editor.clone().filter(|editor| {
            // The name of a frozen résumé goes to the file, as from the library.
            let editor = editor.read(cx);
            editor.resume().id == id && !editor.is_frozen()
        });
        if let Some(editor) = editor {
            let named = editor.update(cx, |editor, cx| editor.rename(title, window, cx));
            if !named {
                rename_failed(window, cx);
            }
        } else {
            let written = self
                .library
                .update(cx, |library, _| library.write_title(id, title));
            match written {
                Ok((before, resume)) => {
                    if let Some(session) = self.parked.get_mut(id)
                        && !session.renamed(before, resume)
                    {
                        self.parked.remove(id);
                    }
                }
                Err(_) => rename_failed(window, cx),
            }
        }
        self.library.update(cx, LibraryView::reload);
        self.show_tabs(cx);
    }

    /// Saves the work on screen as a résumé of its own, with a tab beside the
    /// original. That one stays with the version of the other window.
    pub fn keep_copy(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(editor) = self.editor.clone() else {
            return;
        };
        let (id, saved) = {
            let session = &editor.read(cx).session;
            let title = copy::library::copy_of(&session.resume().title);
            let saved = session.save_as_copy(&self.store, &title);
            (session.resume().id.clone(), saved)
        };
        match saved {
            Ok(session) => {
                let copy = session.resume().id.clone();
                self.keep_letter_with(&editor, &copy, window, cx);
                editor.update(cx, |editor, cx| editor.open(session, cx));
                let at = self.tabs.iter().position(|tab| *tab == id);
                self.tabs
                    .insert(at.map_or(self.tabs.len(), |at| at + 1), copy);
            }
            Err(error) => {
                files::failed(copy::save::FAILED, problems::save_error(&error), window, cx);
            }
        }
        self.library.update(cx, LibraryView::reload);
        self.follow_locks(window, cx);
        self.show_tabs(cx);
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
        // The lock comes first, so nobody writes after this read.
        self.hold(EditKind::Resume, id);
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
            // The letter that showed is saved, and the tab is of the résumé.
            editor.update(cx, |editor, cx| editor.close_letter(cx));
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
        self.follow_locks(window, cx);
        self.library.update(cx, LibraryView::reload);
        self.show_tabs(cx);
        if let Some(editor) = &self.editor {
            editor.focus_handle(cx).focus(window, cx);
        }
        cx.notify();
    }

    /// Follows what something other than the editor wrote to the open files.
    /// The undo steps stay when only the profile changed.
    pub fn follow_disk(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(editor) = &self.editor {
            editor.update(cx, |editor, cx| editor.settle_code(cx));
        }
        self.library.update(cx, LibraryView::reload);
        let store = self.store.clone();
        self.parked.retain(|id, session| {
            let stored = store.read_resume(id).ok().flatten();
            matches!(stored, Some(Ok(stored)) if session.moved(&stored))
        });
        if let Some(editor) = self.editor.clone() {
            let id = editor.read(cx).resume().id.clone();
            let idle = editor.read(cx).unsaved_resume(cx).is_none();
            match self.store.read_resume(&id) {
                Ok(Some(Ok(stored))) if idle => editor.update(cx, |editor, cx| {
                    // What is frozen stays as it was, until "Edit here".
                    if !editor.is_frozen() && !editor.session.moved(&stored) {
                        editor.open(Session::stored(stored), cx);
                    }
                }),
                Ok(None) if self.page == Page::Editor => {
                    editor.update(cx, Editor::was_deleted);
                }
                Ok(None) if idle => self.forget(&id, window, cx),
                _ => {}
            }
            editor.update(cx, |editor, cx| editor.follow_letter(cx));
        }
        self.show_tabs(cx);
        cx.notify();
    }

    fn close_tab(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        if self.shown(cx).as_deref() != Some(id) {
            self.drop_tab(id);
            return self.show_tabs(cx);
        }
        let id = id.to_owned();
        self.leave_editor(Leaving::Close, window, cx, move |this, window, cx| {
            this.go_on_without(&id, window, cx);
        });
    }

    fn drop_tab(&mut self, id: &str) {
        self.tabs.retain(|tab| tab != id);
        self.parked.remove(id);
    }

    /// Takes the tab on screen away, and shows the one beside it.
    fn go_on_without(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        let next = neighbour(&self.visible_tabs(cx), id);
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
    pub fn close(&mut self, _: &mut Window, cx: &mut Context<Self>) {
        self.settle(cx);
        self.leave(cx);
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
            if !editor.read(cx).is_frozen() {
                return Some(editor.read(cx).resume().clone());
            }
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
            EditorEvent::Rename(id, title) => self.rename(id, title, window, cx),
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
                let visible = self.visible_tabs(cx);
                moved(&mut self.tabs, &visible, id, target);
                self.show_tabs(cx);
            }
            EditorEvent::New => self.create(Start::Sample, None, None, window, cx),
            EditorEvent::Import(imported) => {
                library.update(cx, |library, cx| {
                    library.create(&imported.resume, &imported.leftovers, window, cx);
                });
            }
            EditorEvent::ReportImport => {
                self.show_feedback_about(Some((Kind::Bug, Area::Import)), window, cx);
            }
            EditorEvent::EditHere => {
                if let Some(id) = self.shown(cx) {
                    self.edit_here(EditKind::Resume, &id, window, cx);
                }
            }
            // Only the form of a profile says this.
            EditorEvent::Edited | EditorEvent::Enter => {}
            EditorEvent::Conflict => self.ask_which(window, cx),
            EditorEvent::Letter(act) => self.on_letter(act, window, cx),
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
        moved(&mut order, &tabs(), "c", "a");
        assert_eq!(order, ["c", "a", "b"]);
        // `a` is of another profile, so it keeps its place.
        let visible = ["c", "b"].map(String::from);
        moved(&mut order, &visible, "b", "c");
        assert_eq!(order, ["b", "a", "c"]);
    }

    #[test]
    fn the_tabs_of_the_last_time_come_back_without_what_is_gone() {
        let resumes: Vec<_> = ["a", "b"]
            .map(|id| {
                let mut resume = lanjut_core::model::sample("en", id);
                resume.id = id.into();
                Arc::new(resume)
            })
            .into();
        let read = |tabs: Value| {
            let settings = [(TABS.to_owned(), tabs)].into_iter().collect();
            Workspace::stored_tabs(&settings, &resumes)
        };
        assert_eq!(
            read(serde_json::json!(["b", "gone", "a", 1, "b"])),
            ["b", "a"]
        );
        assert!(read(Value::Null).is_empty());
    }
}
