//! The code mode: the open résumé as Markdown, YAML, or JSON. No form shows
//! in it, so the text is the only writer. Each key shows at once, and another
//! thread reads the text into the résumé. A text with an error stays here as a
//! draft, and never reaches the résumé.

mod colors;
mod indent;
mod view;
pub mod words;

use std::time::Instant;

use gpui::{
    App, AppContext as _, Context, Entity, Focusable as _, Global, HighlightStyle, Subscription,
    Task, Window,
};
use gpui_component::{
    WindowExt as _,
    input::{InputEvent, TextDecoration, TextareaState},
};
use lanjut_core::code_edit::{CodeEdit, CodeFormat, apply_code, code_text};
use lanjut_core::interchange::ReadError;
use lanjut_core::readiness::Target;
use serde_json::{Map, Value, json};

use self::colors::Kind;
use self::indent::{indent, outdent};
use super::Editor;
use crate::asks;
use crate::bar;
use crate::ui::Look;
use crate::workspace::Workspace;
use crate::{copy, files, theme};

/// The key in the settings file. It holds the switch, the format, and the
/// view. The mode itself is not in it, so the app starts with the forms.
pub const SETTING: &str = "developerMode";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum View {
    Code,
    Split,
    Preview,
}

impl View {
    const fn id(self) -> &'static str {
        match self {
            Self::Code => "code",
            Self::Split => "split",
            Self::Preview => "preview",
        }
    }
}

pub const FORMATS: [CodeFormat; 3] = [CodeFormat::Markdown, CodeFormat::Yaml, CodeFormat::Json];

/// The font of a text that is code.
pub(crate) const MONO: &str = "Cascadia Mono";
const fn format_id(format: CodeFormat) -> &'static str {
    match format {
        CodeFormat::Markdown => "markdown",
        CodeFormat::Yaml => "yaml",
        CodeFormat::Json => "json",
    }
}

const fn format_name(format: CodeFormat) -> &'static str {
    match format {
        CodeFormat::Markdown => "Markdown",
        CodeFormat::Yaml => "YAML",
        CodeFormat::Json => "JSON",
    }
}

/// What holds for every résumé of the window.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Developer {
    /// Off until the person turns it on in the preferences.
    pub enabled: bool,
    pub format: CodeFormat,
    pub view: View,
    /// The editor is on Code, and not on Form.
    coding: bool,
}

impl Global for Developer {}

impl Default for Developer {
    fn default() -> Self {
        Self {
            enabled: false,
            format: CodeFormat::Markdown,
            view: View::Split,
            coding: false,
        }
    }
}

impl Developer {
    pub fn of(cx: &App) -> Self {
        cx.try_global::<Self>().copied().unwrap_or_default()
    }

    /// A value that this version does not know gives the default.
    fn parse(value: Option<&Value>) -> Self {
        let default = Self::default();
        let Some(value) = value else {
            return default;
        };
        let views = [View::Code, View::Split, View::Preview];
        let format = FORMATS
            .into_iter()
            .find(|format| value["format"] == format_id(*format));
        let view = views.into_iter().find(|view| value["view"] == view.id());
        Self {
            enabled: value["enabled"] == true,
            format: format.unwrap_or(default.format),
            view: view.unwrap_or(default.view),
            coding: false,
        }
    }

    fn stored(self) -> Value {
        json!({
            "enabled": self.enabled,
            "format": format_id(self.format),
            "view": self.view.id(),
        })
    }
}

/// Takes the preference from the settings, at the start of the window.
pub fn load(settings: &Map<String, Value>, cx: &mut App) {
    cx.set_global(Developer::parse(settings.get(SETTING)));
}

/// Why a text was not applied, in one line, and how many more reasons it has.
struct Failure {
    why: String,
    more: usize,
}

impl From<ReadError> for Failure {
    fn from(error: ReadError) -> Self {
        match error {
            ReadError::Syntax(why) => Self {
                // A line that ends in a colon points at an excerpt under it.
                why: why
                    .lines()
                    .next()
                    .unwrap_or_default()
                    .trim_end()
                    .trim_end_matches(':')
                    .into(),
                more: 0,
            },
            ReadError::Schema(issues) => Self {
                why: issues.first().map_or_else(String::new, |issue| {
                    format!("{}: {}", issue.path, issue.message)
                }),
                more: issues.len().saturating_sub(1),
            },
        }
    }
}

/// The text of the person, while it is about the résumé as it is now.
struct Draft {
    text: String,
    /// What the last read gave: the blocks that are left out, or an error.
    /// Nothing until the first read of a new text comes back.
    read: Option<Result<Option<gpui::SharedString>, Failure>>,
}

/// A text with an error, on its way over a rename.
pub(super) struct Unread(Draft);

struct Field {
    state: Entity<TextareaState>,
    _typing: Subscription,
    _keys: Subscription,
}

#[derive(Default)]
pub struct Code {
    field: Option<Field>,
    draft: Option<Draft>,
    /// The read of the latest text. A newer text takes its place.
    reading: Option<Task<()>>,
    /// Counts the versions of the résumé, so a draft and the text in the field
    /// are known to be about the one on screen.
    version: usize,
    shown: Option<(usize, CodeFormat)>,
    /// Whether the colors in the field are the ones of the dark theme.
    dark: bool,
    /// The last key was Escape, so the next Tab leaves the field.
    leaving: bool,
}

impl Code {
    /// The résumé changed, and not through the text. The code shows it again.
    pub fn outdated(&mut self) {
        self.version += 1;
        self.draft = None;
        self.reading = None;
    }

    /// Whether the code holds a text that never reached the résumé.
    pub fn has_error(&self) -> bool {
        let read = self.draft.as_ref().and_then(|draft| draft.read.as_ref());
        matches!(read, Some(Err(_)))
    }

    /// Whether the line under the text says that a part of it has no effect.
    pub fn has_note(&self) -> bool {
        let read = self.draft.as_ref().and_then(|draft| draft.read.as_ref());
        matches!(read, Some(Ok(Some(_))))
    }

    /// The text to keep over a rename. A text that was applied goes, because
    /// YAML and JSON hold the old name.
    pub(super) fn keep_error(&mut self) -> Option<Unread> {
        let kept = self.has_error().then(|| self.draft.take()).flatten();
        kept.map(Unread)
    }

    pub(super) fn restore(&mut self, text: Option<Unread>) {
        self.draft = text.map(|text| text.0);
    }

    pub const fn is_read(&self) -> bool {
        self.reading.is_none()
    }

    /// The field, for the tests of the menu bar.
    #[cfg(all(test, target_os = "macos"))]
    pub fn input(&self) -> Option<Entity<TextareaState>> {
        self.field.as_ref().map(|field| field.state.clone())
    }
}

/// Gives the text of a field its syntax colors.
pub(super) fn paint(
    state: &mut TextareaState,
    format: CodeFormat,
    cx: &mut Context<TextareaState>,
) {
    let text = state.value();
    let color = |kind| match kind {
        Kind::Quiet => gpui_component::ActiveTheme::theme(&**cx).muted_foreground,
        kind => view::ink(kind, theme::extra(cx).dark),
    };
    let spans = colors::spans(&text, format).into_iter();
    let colored = spans.map(|(range, kind)| {
        let style = HighlightStyle {
            color: Some(color(kind)),
            ..HighlightStyle::default()
        };
        TextDecoration::new(range, style)
    });
    let colored = colored.collect();
    state.set_decorations(colored, cx);
}

impl Editor {
    /// Whether the code shows, and not the forms. A letter has no code.
    pub fn is_coding(&self, cx: &App) -> bool {
        !self.shows_letter() && self.is_code_mode(cx)
    }

    /// Whether the résumé shows as code, also while a letter is over it.
    pub(super) fn is_code_mode(&self, cx: &App) -> bool {
        let mode = Developer::of(cx);
        !self.of_profile && mode.enabled && mode.coding
    }

    /// The field of the code, with the text that belongs in it now.
    fn code_field(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Entity<TextareaState> {
        let format = Developer::of(cx).format;
        let state = match &self.code.field {
            Some(field) => field.state.clone(),
            None => self.new_code_field(window, cx),
        };
        let now = (self.code.version, format);
        let dark = theme::extra(cx).dark;
        let is_new = self.code.shown != Some(now);
        if is_new {
            let text = match &self.code.draft {
                Some(draft) => draft.text.clone(),
                None => code_text(self.resume(), format),
            };
            if state.read(cx).value() != text {
                state.update(cx, |state, cx| state.set_value(text, window, cx));
            }
            self.code.shown = Some(now);
        }
        if is_new || self.code.dark != dark {
            self.code.dark = dark;
            state.update(cx, |state, cx| paint(state, format, cx));
        }
        state
    }

    fn new_code_field(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Entity<TextareaState> {
        let state = cx.new(|cx| TextareaState::new(window, cx));
        let typing = cx.subscribe(&state, |this, state, event: &InputEvent, cx| match event {
            InputEvent::Change => {
                let text = state.read(cx).value().to_string();
                this.edit_code(text, cx);
                let format = Developer::of(cx).format;
                state.update(cx, |state, cx| paint(state, format, cx));
            }
            InputEvent::Blur => this.session.end_step(),
            _ => {}
        });
        // It hears a key after the field took it, so Tab still sees the key
        // before it.
        let keys = cx.observe_keystrokes(|this, event, _, _| {
            this.code.leaving = event.keystroke.key == "escape";
        });
        self.code.field = Some(Field {
            state: state.clone(),
            _typing: typing,
            _keys: keys,
        });
        self.code.shown = None;
        state
    }

    /// Takes a change of the text. It shows already, with the result of the
    /// last read, until the read of this one comes back.
    fn edit_code(&mut self, text: String, cx: &mut Context<Self>) {
        let format = Developer::of(cx).format;
        // The résumé changed under the field since its last frame. The field
        // shows the résumé again, and never writes the old one over it.
        if self.is_frozen()
            || !self.is_coding(cx)
            || self.code.shown != Some((self.code.version, format))
        {
            return cx.notify();
        }
        let read = self.code.draft.take().and_then(|draft| draft.read);
        self.code.draft = Some(Draft {
            text: text.clone(),
            read,
        });
        let resume = self.resume().clone();
        let work = cx
            .background_executor()
            .spawn(async move { apply_code(&resume, &text, format) });
        self.code.reading = Some(cx.spawn(async move |this, cx| {
            let edit = work.await;
            this.update(cx, |this, cx| this.finish_read(edit, cx)).ok();
        }));
        cx.notify();
    }

    fn finish_read(&mut self, edit: Result<CodeEdit, ReadError>, cx: &mut Context<Self>) {
        self.code.reading = None;
        let Some(mut draft) = self.code.draft.take() else {
            return;
        };
        let (next, read) = match edit {
            Ok(edit) => {
                let note = match edit.ignored {
                    0 => edit.fixed.map(|fixed| words::fixed(&fixed)),
                    count => Some(words::ignored(count)),
                };
                (edit.resume, Ok(note.map(Into::into)))
            }
            Err(error) => (None, Err(error.into())),
        };
        draft.read = Some(read);
        if let Some(next) = next
            && self.session.edit(Instant::now(), |resume| *resume = next)
        {
            self.changed(cx);
            // The text in the field is what this version was read from.
            let format = Developer::of(cx).format;
            self.code.shown = Some((self.code.version, format));
        }
        self.code.draft = Some(draft);
        cx.notify();
    }

    /// Reads a text that still waits, here and now. It runs before anything
    /// that saves, leaves, or changes the résumé, so no key gets lost.
    pub fn settle_code(&mut self, cx: &mut Context<Self>) {
        if self.code.reading.take().is_none() {
            return;
        }
        let Some(draft) = &self.code.draft else {
            return;
        };
        let edit = apply_code(self.resume(), &draft.text, Developer::of(cx).format);
        self.finish_read(edit, cx);
    }

    /// Runs something that takes the text away. A text with an error was never
    /// applied, so the person confirms its loss first.
    fn after_code(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
        go: impl Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static,
    ) {
        self.settle_code(cx);
        if !self.code.has_error() {
            return go(self, window, cx);
        }
        let editor = cx.entity();
        let go = std::rc::Rc::new(go);
        window.open_dialog(cx, move |dialog, window, cx| {
            let (editor, go) = (editor.clone(), go.clone());
            let keep = bar::plain("keep", Look::Outline, words::KEEP, cx)
                .on_click(|_, window, cx| window.close_dialog(cx));
            let discard = bar::plain("discard", Look::Danger, words::DISCARD, cx).on_click(
                move |_, window, cx| {
                    window.close_dialog(cx);
                    editor.update(cx, |this, cx| {
                        this.code.outdated();
                        go(this, window, cx);
                    });
                },
            );
            asks::question(dialog, words::DISCARD_TITLE)
                .hint(words::DISCARD_HINT)
                .button(keep)
                .button(discard)
                .show(window, cx)
        });
    }

    pub fn show_code(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.session.end_step();
        self.date_open = None;
        set(cx, |mode| mode.coding = true);
        // The forms come back with what the code made of the résumé.
        self.inputs.clear();
        window.refresh();
        cx.notify();
    }

    pub fn show_form(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.after_code(window, cx, |this, window, cx| {
            this.session.end_step();
            this.inputs.clear();
            set(cx, |mode| mode.coding = false);
            window.refresh();
            cx.notify();
        });
    }

    pub fn set_code_format(
        &mut self,
        format: CodeFormat,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if Developer::of(cx).format == format {
            return;
        }
        self.after_code(window, cx, move |this, window, cx| {
            this.code.outdated();
            set(cx, |mode| mode.format = format);
            this.remember_mode(window, cx);
        });
    }

    pub fn set_code_view(&mut self, view: View, window: &mut Window, cx: &mut Context<Self>) {
        set(cx, |mode| mode.view = view);
        self.remember_mode(window, cx);
    }

    /// The window shows it already, so a failure only costs the next start.
    fn remember_mode(&self, window: &mut Window, cx: &mut Context<Self>) {
        let value = Developer::of(cx).stored();
        if let Err(error) = self.store.save_setting(SETTING, value) {
            files::failed(copy::save::FAILED, error.to_string(), window, cx);
        }
        cx.notify();
    }

    /// Shows where a check of the readiness is fixed. From the code it goes to
    /// the forms first, where the field is.
    pub fn jump_to_form(&mut self, target: Target, window: &mut Window, cx: &mut Context<Self>) {
        // The forms are in a sheet when the window is narrow.
        if !self.is_coding(cx) {
            self.forms_open = Self::is_narrow(window);
            return self.jump(target, cx);
        }
        self.show_readiness(false, cx);
        self.after_code(window, cx, move |this, window, cx| {
            this.show_form(window, cx);
            this.forms_open = Self::is_narrow(window);
            this.jump(target, cx);
        });
    }

    /// Tab and Shift+Tab change the indent, as one undo step of the field.
    /// After Escape they leave it, so the keyboard can always get out.
    fn indent_code(&mut self, less: bool, window: &mut Window, cx: &mut Context<Self>) {
        if self.code.leaving {
            return if less {
                window.focus_prev(cx);
            } else {
                window.focus_next(cx);
            };
        }
        let Some(field) = &self.code.field else {
            return;
        };
        field.state.clone().update(cx, |state, cx| {
            let (text, selected) = (state.value(), state.selected_range());
            let edit = if less {
                outdent(&text, selected)
            } else {
                Some(indent(&text, selected))
            };
            if let Some(edit) = edit {
                state.set_selected_range(edit.range, cx);
                state.replace(edit.insert, window, cx);
                state.set_selected_range(edit.select, cx);
            }
        });
    }

    pub(crate) fn code_state(&self) -> Option<Entity<TextareaState>> {
        self.code.field.as_ref().map(|field| field.state.clone())
    }

    /// Puts the keyboard in the code.
    pub(crate) fn focus_code(&self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(field) = &self.code.field {
            field.state.focus_handle(cx).focus(window, cx);
        }
    }
}

fn set(cx: &mut App, change: impl FnOnce(&mut Developer)) {
    let mut mode = Developer::of(cx);
    change(&mut mode);
    cx.set_global(mode);
}

impl Workspace {
    /// Turns the Form and Code switch of the editor on or off.
    pub fn set_developer_mode(&mut self, on: bool, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(editor) = &self.editor {
            editor.update(cx, |editor, cx| {
                editor.settle_code(cx);
                editor.inputs.clear();
                cx.notify();
            });
        }
        set(cx, |mode| mode.enabled = on);
        self.remember(SETTING, Developer::of(cx).stored(), window, cx);
        cx.notify();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_settings_hold_the_format_and_the_view_but_not_the_mode() {
        let mode = Developer {
            enabled: true,
            format: CodeFormat::Yaml,
            view: View::Preview,
            coding: true,
        };
        let read = Developer::parse(Some(&mode.stored()));
        assert_eq!(
            read,
            Developer {
                coding: false,
                ..mode
            }
        );
    }

    #[test]
    fn a_setting_that_nobody_knows_gives_the_default() {
        assert!(!Developer::parse(None).enabled);
        let odd = json!({"enabled": "yes", "format": 3, "view": "film"});
        assert_eq!(Developer::parse(Some(&odd)), Developer::default());
        assert_eq!(Developer::parse(Some(&json!([]))), Developer::default());
    }

    #[test]
    fn a_failure_is_one_line() {
        let failure = Failure::from(ReadError::Syntax("no key at line 2:\n  a b\n  ^".into()));
        assert_eq!(failure.why, "no key at line 2");
        assert_eq!(Failure::from(ReadError::Schema(Vec::new())).why, "");
    }
}
