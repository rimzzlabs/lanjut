//! One window edits a résumé or a profile at a time. Another copy of the app
//! that has the item open shows it under a notice, until its person presses
//! "Edit here". The rules and the files are in `store::edit_lock`.

use std::time::Duration;

use gpui::{
    AnyElement, App, Context, FocusHandle, InteractiveElement as _, IntoElement,
    ParentElement as _, Styled as _, Window, div, prelude::FluentBuilder as _, px,
};
use gpui_component::{ActiveTheme as _, h_flex, spinner::Spinner, v_flex};
use lanjut_core::session::Session;
use lanjut_core::store::changes::{Change, StoredKind};
use lanjut_core::store::edit_lock::{EditKind, LockEvent, Status};

use crate::copy::conflict as text;
use crate::editor::Editor;
use crate::icons;
use crate::theme;
use crate::ui::{self, Look};
use crate::workspace::{Page, Sheet, Workspace};

const TICK: Duration = Duration::from_millis(200);

/// What the person sees over an item that another window edits.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Hold {
    #[default]
    None,
    Frozen,
    /// "Edit here" was pressed, and the other window saves now.
    Taking,
}

impl Hold {
    pub fn is_frozen(self) -> bool {
        self != Self::None
    }
}

impl From<Option<Status>> for Hold {
    fn from(status: Option<Status>) -> Self {
        match status {
            Some(Status::Frozen) => Self::Frozen,
            Some(Status::Taking) => Self::Taking,
            Some(Status::Editing) | None => Self::None,
        }
    }
}

/// Covers a frozen part. No click comes through it.
pub fn cover(cx: &App) -> gpui::Div {
    div()
        .absolute()
        .inset_0()
        .occlude()
        .bg(cx.theme().background.opacity(0.7))
}

/// The cover with the notice and its button.
pub fn notice(
    hold: Hold,
    item: &'static str,
    focus: &FocusHandle,
    take: impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static,
    cx: &App,
) -> AnyElement {
    let is_taking = hold == Hold::Taking;
    let icon = if is_taking {
        Spinner::new()
            .color(cx.theme().primary_foreground)
            .into_any_element()
    } else {
        icons::icon("cursor-click")
            .text_color(cx.theme().primary_foreground)
            .into_any_element()
    };
    let button = ui::button("edit-here", Look::Primary, cx)
        .accessibility_label(text::EDIT_HERE)
        .child(icon)
        .child(ui::label(text::EDIT_HERE))
        .on_click(take);
    cover(cx)
        .flex()
        .items_center()
        .justify_center()
        .p(px(24.0))
        .child(
            v_flex()
                .w_full()
                .max_w(px(448.0))
                .p(px(32.0))
                .gap(px(24.0))
                .items_center()
                .rounded(px(ui::RADIUS_XL))
                .border_1()
                .border_color(cx.theme().border)
                .bg(theme::card(cx))
                .shadow(vec![ui::shadow(10.0, 24.0, -4.0, 0.2)])
                .child(
                    v_flex()
                        .items_center()
                        .gap(px(8.0))
                        .child(
                            h_flex()
                                .size(px(40.0))
                                .mb(px(8.0))
                                .justify_center()
                                .rounded(px(ui::RADIUS_LG))
                                .bg(cx.theme().muted)
                                .child(
                                    icons::icon("browsers")
                                        .size(px(24.0))
                                        .text_color(cx.theme().foreground),
                                ),
                        )
                        .child(
                            ui::label(text::frozen(item))
                                .text_size(px(18.0))
                                .text_center()
                                .whitespace_normal(),
                        )
                        .child(
                            ui::muted(text::FROZEN, 14.0, cx)
                                .text_center()
                                .whitespace_normal(),
                        ),
                )
                .child(
                    div()
                        .track_focus(focus)
                        .child(button)
                        .when(is_taking, |this| {
                            this.relative()
                                .opacity(0.5)
                                .child(div().absolute().inset_0().occlude())
                        }),
                ),
        )
        .into_any_element()
}

impl Workspace {
    /// Looks at the locks and at the disk for as long as the window is open.
    pub fn watch_windows(window: &mut Window, cx: &mut Context<Self>) {
        cx.spawn_in(window, async move |this, cx| {
            loop {
                cx.background_executor().timer(TICK).await;
                let done = this.update_in(cx, |this, window, cx| this.look_around(window, cx));
                if done.is_err() {
                    return;
                }
            }
        })
        .detach();
    }

    /// The items that this window shows for editing. Work that is not saved
    /// keeps its lock behind another page.
    fn wanted(&self, cx: &Context<Self>) -> Vec<(EditKind, String)> {
        let mut wanted = Vec::new();
        if let Some(editor) = &self.editor {
            let editor = editor.read(cx);
            if self.page == Page::Editor || editor.unsaved(cx).is_some() {
                wanted.push((EditKind::Resume, editor.resume().id.clone()));
            }
        }
        if let Some(Sheet::Profile(form)) = &self.sheet
            && let Some(id) = form.read(cx).stored_id()
        {
            wanted.push((EditKind::Profile, id));
        }
        wanted
    }

    /// Asks for the lock of an item that shows next. Read the item after it.
    pub fn hold(&mut self, kind: EditKind, id: &str) {
        let item = (kind, id.to_owned());
        if !self.held.contains(&item) {
            self.locks.open(kind, id);
            self.held.push(item);
        }
    }

    /// Opens the locks of what shows, and lets the others go. Call it before
    /// the person can edit something new.
    pub fn follow_locks(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let wanted = self.wanted(cx);
        for (kind, id) in &wanted {
            self.hold(*kind, id);
        }
        let gone: Vec<_> = self
            .held
            .extract_if(.., |held| !wanted.contains(held))
            .collect();
        for (kind, id) in gone {
            self.locks.close(kind, &id);
        }
        self.show_holds(window, cx);
    }

    fn show_holds(&self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(editor) = &self.editor {
            let status = self
                .locks
                .status(EditKind::Resume, &editor.read(cx).resume().id);
            editor.update(cx, |editor, cx| editor.set_hold(status.into(), window, cx));
        }
        if let Some(Sheet::Profile(form)) = &self.sheet
            && let Some(id) = form.read(cx).stored_id()
        {
            let status = self.locks.status(EditKind::Profile, &id);
            form.update(cx, |form, cx| form.set_hold(status.into(), window, cx));
        }
    }

    /// "Edit here".
    pub fn edit_here(
        &mut self,
        kind: EditKind,
        id: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.locks.take_over(kind, id);
        self.show_holds(window, cx);
    }

    /// One look at what the other windows want and wrote.
    pub fn look_around(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.follow_locks(window, cx);
        let events = self.locks.poll();
        // Every item that goes is frozen by now, so all of them are saved
        // before the first hold shows.
        for event in &events {
            if let LockEvent::LetGo(kind, id) = event {
                self.save_held(*kind, id, window, cx);
            }
        }
        for event in events {
            match event {
                LockEvent::LetGo(kind, id) => {
                    self.locks.let_go(kind, &id);
                    self.show_holds(window, cx);
                    self.ask_about_rest(kind, &id, cx);
                }
                LockEvent::Lost(kind, id) => {
                    self.show_holds(window, cx);
                    self.ask_about_rest(kind, &id, cx);
                }
                LockEvent::Took(kind, id) => {
                    self.read_again(kind, &id, cx);
                    self.locks.begin(kind, &id);
                    self.show_holds(window, cx);
                }
            }
        }
        let changes = self.changes.poll();
        if changes.iter().any(|change| !self.knows(change, cx)) {
            self.follow_disk(window, cx);
        }
    }

    fn save_held(&self, kind: EditKind, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        match (kind, &self.editor, &self.sheet) {
            (EditKind::Resume, Some(editor), _) if editor.read(cx).resume().id == id => {
                editor.update(cx, |editor, cx| editor.save(cx));
            }
            (EditKind::Profile, _, Some(Sheet::Profile(form))) => {
                form.update(cx, |form, cx| form.leave(window, cx));
            }
            _ => {}
        }
    }

    /// Work that did not land stays on the screen, and the person picks.
    fn ask_about_rest(&self, kind: EditKind, id: &str, cx: &mut Context<Self>) {
        if let (EditKind::Resume, Some(editor)) = (kind, &self.editor)
            && editor.read(cx).resume().id == id
        {
            editor.update(cx, |editor, cx| editor.lost_with_work(cx));
        }
    }

    /// Shows what the other window saved, before the person edits here. Work of
    /// this window stays, and its save meets the revision check.
    fn read_again(&mut self, kind: EditKind, id: &str, cx: &mut Context<Self>) {
        if kind == EditKind::Profile {
            // The form looks at the library once its hold is gone.
            return self.library.update(cx, |library, cx| library.reload(cx));
        }
        let Some(editor) = self.editor.clone() else {
            return;
        };
        if editor.read(cx).resume().id != id {
            return;
        }
        if editor.read(cx).unsaved_resume(cx).is_some() {
            return editor.update(cx, Editor::follow_letter);
        }
        match self.store.read_resume(id) {
            Ok(Some(Ok(stored))) => editor.update(cx, |editor, cx| {
                if editor.session.revision() != Some(stored.revision.unwrap_or(0)) {
                    editor.open(Session::stored(stored), cx);
                }
            }),
            Ok(None) => editor.update(cx, |editor, cx| editor.was_deleted(cx)),
            _ => {}
        }
        editor.update(cx, Editor::follow_letter);
        self.library.update(cx, |library, cx| library.reload(cx));
        self.show_tabs(cx);
    }

    /// Whether this window shows that revision already, as after its own save.
    fn knows(&self, change: &Change, cx: &Context<Self>) -> bool {
        let library = self.library.read(cx).library();
        let id = &change.id;
        let revision = |found: Option<Option<u64>>| found.map(|revision| revision.unwrap_or(0));
        let known = match change.kind {
            StoredKind::Resume => {
                let open = self.editor.as_ref().map(|editor| &editor.read(cx).session);
                if let Some(open) = open.filter(|open| open.resume().id == *id)
                    && open.revision() == change.revision
                {
                    return true;
                }
                let found = library.resumes.iter().find(|resume| resume.id == *id);
                revision(found.map(|resume| resume.revision))
            }
            StoredKind::Letter => {
                let found = library.letters.iter().find(|letter| letter.id == *id);
                revision(found.map(|letter| letter.revision))
            }
            StoredKind::Profile => {
                let found = library.profiles.iter().find(|profile| profile.id == *id);
                found.map(|profile| profile.revision())
            }
            StoredKind::Application => {
                let mut all = library
                    .profiles
                    .iter()
                    .flat_map(lanjut_core::application::applications_of);
                revision(all.find(|item| item.id == *id).map(|item| item.revision))
            }
        };
        known == change.revision
    }
}
