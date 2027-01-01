//! The form of a profile: the active one, which saves itself, or a new one.

use std::time::Duration;

use gpui::{
    AnyElement, AppContext as _, Context, Entity, EventEmitter, FocusHandle, FontWeight,
    InteractiveElement as _, IntoElement, ParentElement as _, Render,
    StatefulInteractiveElement as _, Styled as _, Subscription, Task, Window, div,
    prelude::FluentBuilder as _, px,
};
use gpui_component::{ActiveTheme as _, WindowExt as _, h_flex, v_flex};
use lanjut_core::backup::Profile;
use lanjut_core::model::{Entry, Resume};
use lanjut_core::profiles::{NAME_MAX, same_named};
use lanjut_core::registry::SectionKind;
use lanjut_core::text::join_present;

use super::ask_delete;
use crate::asks;
use crate::avatar;
use crate::bar;
use crate::copy::editor::personal;
use crate::copy::{conflict, profiles as text};
use crate::drawer::{LG, aside, is_below};
use crate::edit_lock::{self, Hold};
use crate::editor::{Editor, EditorEvent};
use crate::library::LibraryView;
use crate::notice::Notice;
use crate::ui::{self, Look};
use crate::wrong::wrong;

/// The pause after the last change before it saves itself.
const PAUSE: Duration = Duration::from_millis(1500);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// The active profile. It saves a pause after each change.
    Active,
    /// A profile that is not saved yet. A button saves it.
    New,
}

/// The form is done, and its sheet can close.
pub struct Closing;

/// "Edit here", while another window edits the profile.
pub struct EditHere;

pub struct ProfileForm {
    mode: Mode,
    library: Entity<LibraryView>,
    /// The profile as it was read or written last.
    profile: Profile,
    pub fields: Entity<Editor>,
    /// The name that the person kept although another profile has it.
    kept: Option<String>,
    /// The person tried to save without a first name.
    missing: bool,
    timer: Option<Task<()>>,
    changed: bool,
    hold: Hold,
    notice: FocusHandle,
    inside: FocusHandle,
    _fields: Subscription,
    _library: Subscription,
}

impl EventEmitter<Closing> for ProfileForm {}
impl EventEmitter<EditHere> for ProfileForm {}

/// A résumé that only carries the fields of a profile.
fn carrier(profile: &Profile) -> Resume {
    let mut resume = Resume::blank("");
    resume.header = profile.header.clone();
    for section in &mut resume.sections {
        if section.kind() == Some(SectionKind::Summary) {
            let mut entry = Entry::empty(section.entry_fields());
            entry.fields.set_rich("body", profile.summary.clone());
            section.entries = vec![entry];
        }
    }
    resume
}

/// The profile with what the fields hold.
fn filled(profile: &Profile, resume: &Resume) -> Profile {
    let mut next = profile.clone();
    next.header = resume.header.clone();
    let fields = &mut next.header.fields;
    // One field shows both, so one field holds both.
    let place = join_present(&[fields.plain("city"), fields.plain("province")], ", ");
    fields.set_plain("city", &place);
    fields.set_plain("province", "");
    let name = join_present(
        &[
            fields.plain("firstName").trim(),
            fields.plain("lastName").trim(),
        ],
        " ",
    );
    next.name = name.chars().take(NAME_MAX).collect();
    let summary = resume
        .sections
        .iter()
        .find(|section| section.kind() == Some(SectionKind::Summary))
        .and_then(|section| section.entries.first())
        .and_then(|entry| entry.fields.rich("body"));
    if let Some(summary) = summary {
        next.summary = summary.clone();
    }
    next
}

impl ProfileForm {
    pub fn new(
        mode: Mode,
        library: &Entity<LibraryView>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let view = library.read(cx);
        let profile = match (mode, view.active()) {
            (Mode::Active, Some(profile)) => profile.clone(),
            _ => Profile::new(""),
        };
        let (fields, events) = Self::fields_of(&profile, library, window, cx);
        Self {
            mode,
            library: library.clone(),
            profile,
            fields,
            kept: None,
            missing: false,
            timer: None,
            changed: false,
            hold: Hold::None,
            notice: cx.focus_handle(),
            inside: cx.focus_handle(),
            _fields: events,
            _library: cx.observe_in(library, window, Self::follow),
        }
    }

    fn fields_of(
        profile: &Profile,
        library: &Entity<LibraryView>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> (Entity<Editor>, Subscription) {
        let store = library.read(cx).store.clone();
        let fields = cx.new(|cx| Editor::of_profile(store, carrier(profile), cx));
        let events = cx.subscribe_in(&fields, window, |this, _, event, window, cx| {
            match event {
                EditorEvent::Edited => this.edited(window, cx),
                // A saved profile saves itself, so only a new one has a button.
                EditorEvent::Enter if this.mode == Mode::New && this.is_dirty(cx) => {
                    this.submit(window, cx);
                }
                _ => {}
            }
        });
        (fields, events)
    }

    /// The id of the saved profile that the form edits.
    pub fn stored_id(&self) -> Option<String> {
        (self.mode == Mode::Active).then(|| self.profile.id.clone())
    }

    pub fn set_hold(&mut self, hold: Hold, window: &mut Window, cx: &mut Context<Self>) {
        if self.hold == hold {
            return;
        }
        self.hold = hold;
        self.timer = None;
        self.fields
            .update(cx, |fields, cx| fields.set_hold(hold, window, cx));
        cx.notify();
    }

    /// Shows what another window saved.
    fn follow(&mut self, _: Entity<LibraryView>, window: &mut Window, cx: &mut Context<Self>) {
        if self.mode == Mode::New {
            return;
        }
        let library = self.library.read(cx).library();
        let stored = library
            .profiles
            .iter()
            .find(|profile| profile.id == self.profile.id)
            .cloned();
        let Some(stored) = stored else {
            self.changed = false;
            self.timer = None;
            return cx.emit(Closing);
        };
        if !self.hold.is_frozen() && stored.revision() != self.profile.revision() {
            (self.fields, self._fields) = Self::fields_of(&stored, &self.library, window, cx);
            self.profile = stored;
            self.changed = false;
            self.timer = None;
        }
        cx.notify();
    }

    fn draft(&self, cx: &Context<Self>) -> Profile {
        filled(&self.profile, self.fields.read(cx).resume())
    }

    /// Typed and then cleared back to the start is no change to keep.
    fn is_dirty(&self, cx: &Context<Self>) -> bool {
        let start = filled(&self.profile, &carrier(&self.profile));
        let draft = self.draft(cx);
        draft.header != start.header || draft.summary != start.summary
    }

    /// The other profile that goes by the typed name.
    fn same(&self, draft: &Profile, cx: &Context<Self>) -> Option<String> {
        let profiles = &self.library.read(cx).library().profiles;
        same_named(profiles, &draft.name, &draft.id).map(avatar::label)
    }

    fn is_unresolved(&self, draft: &Profile, cx: &Context<Self>) -> bool {
        self.same(draft, cx).is_some() && self.kept.as_ref() != Some(&draft.name)
    }

    fn edited(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.changed = true;
        cx.notify();
        if self.mode == Mode::New {
            return;
        }
        self.timer = Some(cx.spawn_in(window, async move |this, cx| {
            cx.background_executor().timer(PAUSE).await;
            this.update_in(cx, |this, window, cx| {
                let draft = this.draft(cx);
                if !this.is_unresolved(&draft, cx) {
                    this.save(window, cx);
                }
            })
            .ok();
        }));
    }

    /// Saves what is typed. A profile needs a first name.
    fn save(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        self.timer = None;
        if self.hold.is_frozen() {
            return false;
        }
        let draft = self.draft(cx);
        let first = draft.header.fields.plain("firstName");
        self.missing = first.trim().is_empty();
        cx.notify();
        if self.missing {
            return false;
        }
        self.changed = false;
        if self.mode == Mode::New {
            let saved = self
                .library
                .update(cx, |library, cx| library.add_profile(&draft, window, cx));
            self.changed = !saved;
            return saved;
        }
        let saved = self
            .library
            .update(cx, |library, cx| library.save_details(&draft, window, cx));
        match saved {
            Some(saved) => self.profile = saved,
            None => self.changed = true,
        }
        !self.changed
    }

    /// The button of a new profile. A name that another profile has asks first.
    pub fn submit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let draft = self.draft(cx);
        if self.is_unresolved(&draft, cx) {
            let name = self.same(&draft, cx).unwrap_or_default();
            return self.ask_same(name, window, cx);
        }
        if self.save(window, cx) {
            cx.emit(Closing);
        }
    }

    /// Runs as the sheet closes. What the person typed is kept.
    pub fn leave(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.changed || !self.is_dirty(cx) {
            return;
        }
        if self.mode == Mode::Active {
            self.save(window, cx);
            return;
        }
        let mut draft = self.draft(cx);
        if draft.name.is_empty() {
            draft.name = text::NEW.into();
        }
        self.changed = false;
        self.library.update(cx, |library, cx| {
            library.add_profile(&draft, window, cx);
        });
    }

    fn keep_name(&mut self, cx: &Context<Self>) {
        self.kept = Some(self.draft(cx).name);
    }

    fn ask_same(&self, name: String, window: &mut Window, cx: &mut Context<Self>) {
        let view = cx.entity();
        window.open_dialog(cx, move |dialog, window, cx| {
            let view = view.clone();
            asks::question(dialog, text::same_title(&name))
                .hint(text::SAME_CONFIRM)
                .button(
                    bar::plain("change-name", Look::Outline, text::SAME_CHANGE, cx)
                        .on_click(|_, window, cx| window.close_dialog(cx)),
                )
                .button(
                    bar::plain("save-anyway", Look::Primary, text::SAME_SAVE, cx).on_click(
                        move |_, window, cx| {
                            window.close_dialog(cx);
                            view.update(cx, |this, cx| {
                                this.keep_name(cx);
                                this.submit(window, cx);
                            });
                        },
                    ),
                )
                .show(window, cx)
        });
    }

    fn same_alert(&self, draft: &Profile, cx: &mut Context<Self>) -> Option<AnyElement> {
        let name = self.same(draft, cx)?;
        let kept = !self.is_unresolved(draft, cx);
        let body = if kept {
            text::SAME_KEPT
        } else {
            text::SAME_HINT
        };
        let notice = Notice::warning("same-name", body).title(text::same_title(&name));
        if kept {
            return Some(notice.into_any_element());
        }
        let keep = ui::small(ui::plain("keep-name", Look::Outline, text::SAME_KEEP, cx))
            .text_color(cx.theme().muted_foreground)
            .on_click(cx.listener(|this, _, window, cx| {
                this.keep_name(cx);
                if this.mode == Mode::Active {
                    this.save(window, cx);
                }
                cx.notify();
            }));
        Some(notice.action(keep).into_any_element())
    }

    fn delete_box(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        h_flex()
            .w_full()
            .p(px(15.0))
            .gap(px(12.0))
            .justify_between()
            .rounded(px(ui::RADIUS_XL))
            .border_1()
            .border_color(cx.theme().danger.opacity(0.3))
            .child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .gap(px(2.0))
                    .child(ui::label(text::DELETE))
                    .child(ui::muted(text::DELETE_HINT, 14.0, cx)),
            )
            .child(
                bar::labeled("delete-profile", Look::Danger, "trash", text::DELETE, cx)
                    .takes_focus()
                    .flex_none()
                    .on_click(cx.listener(|this, _, window, cx| {
                        let ids = [this.profile.id.clone()];
                        let library = this.library.clone();
                        ask_delete(&library, &ids, window, cx);
                    })),
            )
    }
}

impl Render for ProfileForm {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let draft = self.draft(cx);
        let first = draft.header.fields.plain("firstName");
        let missing = (self.missing && first.trim().is_empty()).then_some(text::NAME_REQUIRED);
        let alert = self.same_alert(&draft, cx).filter(|_| missing.is_none());
        let under = alert.or_else(|| Some(wrong("no-name", missing, 28.0).into_any_element()));
        let dirty = self.is_dirty(cx);
        let several = self.library.read(cx).library().profiles.len() > 1;
        let fields = self
            .fields
            .update(cx, |fields, cx| fields.profile_fields(under, window, cx));
        let (title, hint) = match self.mode {
            Mode::Active => (text::PROFILE, text::PROFILE_HINT),
            Mode::New => (text::NEW, text::NEW_HINT),
        };
        let low = is_below(LG, window);
        let form = div()
            .id("profile-form")
            .size_full()
            .overflow_y_scroll()
            .child(
                v_flex()
                    .px(px(if low { 16.0 } else { 47.5 }))
                    .pt(px(if low { 16.0 } else { 48.0 }))
                    .pb(px(32.0))
                    .gap(px(32.0))
                    .child(ui::heading(title, ui::muted(hint, 14.0, cx)))
                    .child(
                        v_flex()
                            .gap(px(12.0))
                            .child(
                                div()
                                    .text_size(px(16.0))
                                    .line_height(px(24.0))
                                    .font_weight(FontWeight::MEDIUM)
                                    .child(personal::INFORMATION),
                            )
                            .child(fields),
                    )
                    .when(self.mode == Mode::New, |this| {
                        this.child(
                            h_flex().justify_end().child(
                                ui::enabled(
                                    bar::plain("add-profile", Look::Primary, text::CREATE, cx)
                                        .takes_focus(),
                                    dirty,
                                )
                                .on_click(cx.listener(
                                    |this, _, window, cx| {
                                        this.submit(window, cx);
                                    },
                                )),
                            ),
                        )
                    })
                    .when(self.mode == Mode::Active && several, |this| {
                        this.child(self.delete_box(cx))
                    }),
            );
        let frozen = self.hold.is_frozen();
        if frozen && self.inside.contains_focused(window, cx) {
            self.notice.focus(window, cx);
        }
        let notice = frozen.then(|| {
            let take = cx.listener(|_, _, _, cx| cx.emit(EditHere));
            edit_lock::notice(self.hold, conflict::PROFILE, &self.notice, take, cx)
        });
        let form = div()
            .size_full()
            .when(frozen, |this| this.track_focus(&self.inside))
            .child(form);
        div()
            .relative()
            .size_full()
            .child(form)
            .children(notice)
            .children((!low).then(|| {
                div().absolute().top(px(17.0)).right(px(aside(17.0))).child(
                    ui::icon_button(
                        "close-sheet",
                        "x",
                        crate::copy::preferences::CLOSE,
                        30.0,
                        cx,
                    )
                    .on_click(cx.listener(|_, _, _, cx| cx.emit(Closing))),
                )
            }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_profile_goes_through_the_form_unchanged() {
        let mut profile = Profile::new("Ada");
        profile.header.fields.set_plain("firstName", "Ada");
        profile.summary = lanjut_core::markdown::from_markdown("**One** line");
        assert_eq!(filled(&profile, &carrier(&profile)), profile);
    }

    #[test]
    fn the_person_names_the_profile_and_one_field_holds_the_place() {
        let mut profile = Profile::new("Old");
        for (key, value) in [
            ("firstName", " Ada "),
            ("lastName", "Lovelace"),
            ("city", "London"),
            ("province", "England"),
        ] {
            profile.header.fields.set_plain(key, value);
        }
        let next = filled(&profile, &carrier(&profile));
        assert_eq!(next.name, "Ada Lovelace");
        assert_eq!(next.header.fields.plain("city"), "London, England");
        assert_eq!(next.header.fields.plain("province"), "");
    }
}
