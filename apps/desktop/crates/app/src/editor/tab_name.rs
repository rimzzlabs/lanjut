//! The name of a tab, edited where it stands. The tab is the box: the letters
//! keep their look and their place, and a line under them marks the edit.

use gpui::{
    AnyElement, App, AppContext as _, Context, Entity, EntityInputHandler as _, FontWeight,
    InteractiveElement as _, IntoElement as _, KeyDownEvent, ParentElement as _, SharedString,
    Styled as _, Subscription, Window, div, prelude::FluentBuilder as _, px, relative,
};
use gpui_base::input::Enter;
use gpui_component::{
    ActiveTheme as _,
    input::{Input, InputEvent, InputState},
    notification::Notification,
    v_flex,
};

use super::tabs::OpenTab;
use super::{Editor, EditorEvent};
use crate::moving::Moving;
use crate::{copy, files, limit, motion, toast, ui};

const LINE: f32 = 20.0;
/// The box of the field reaches past the letters, so that the first one and the
/// caret at the end stay whole.
const BEFORE: f32 = 4.0;
/// The library scrolls a field when its caret is less than 10 px from the end.
const AFTER: f32 = 12.0;

pub(crate) struct Renaming {
    pub id: String,
    pub input: Entity<InputState>,
    was: SharedString,
    /// The name that broke a rule, until the person types on.
    refused: Option<String>,
    line: Moving,
    _events: Subscription,
}

impl Renaming {
    pub fn is_refused(&self, cx: &App) -> bool {
        let refused = self.refused.as_deref();
        refused.is_some_and(|refused| refused == self.input.read(cx).value().trim())
    }
}

impl Editor {
    pub fn start_rename(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        let Some(tab) = self.tabs.open.iter().find(|tab| tab.id == id) else {
            return;
        };
        let was = self.title_of_tab(tab);
        let input = cx.new(|cx| InputState::new(window, cx).default_value(was.clone()));
        limit::set(&input, files::TITLE_MAX, window, cx);
        input.update(cx, |input, cx| {
            input.focus(window, cx);
            // Backward, so a long name shows its start, as the title did.
            input.set_selected_range_with_direction(0..was.len(), true, cx);
        });
        let events = cx.subscribe_in(&input, window, |this, _, event, window, cx| match event {
            InputEvent::Change => this.show_name(cx),
            InputEvent::PressEnter { .. } => this.finish_rename(true, window, cx),
            // A window that loses the focus keeps the edit.
            InputEvent::Blur if window.is_window_active() => {
                this.finish_rename(false, window, cx);
            }
            _ => {}
        });
        let mut line = Moving::new(0.0, motion::MARK, 0.004);
        line.to(1.0);
        self.tabs.renaming = Some(Renaming {
            id: id.to_owned(),
            input,
            was,
            refused: None,
            line,
            _events: events,
        });
        self.show_name(cx);
    }

    /// Keeps the tab of the name in view while it grows.
    fn show_name(&self, cx: &mut Context<Self>) {
        let named = self.tabs.renaming.as_ref().map(|renaming| &renaming.id);
        let at = self.tabs.open.iter().position(|tab| Some(&tab.id) == named);
        if let Some(at) = at {
            self.tabs.scroll.scroll_to_item(at + super::tabs::FIRST_TAB);
        }
        cx.notify();
    }

    /// Saves the new name. An empty or an unchanged one keeps the old name. One
    /// that is too short says so: after an Enter the field stays, and when the
    /// field lost the focus the old name comes back.
    pub(crate) fn finish_rename(
        &mut self,
        by_enter: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(renaming) = &mut self.tabs.renaming else {
            return;
        };
        let title = renaming.input.read(cx).value().trim().to_owned();
        if title.is_empty() || *title == *renaming.was {
            return self.end_rename(by_enter, window, cx);
        }
        if let Some(problem) = files::title_problem(&title) {
            renaming.refused = Some(title);
            // The next one takes the place of this one.
            let note: Notification = toast::error(problem).id::<Renaming>();
            toast::show(note, window, cx);
            if !by_enter {
                self.end_rename(false, window, cx);
            }
            return cx.notify();
        }
        let id = renaming.id.clone();
        self.end_rename(by_enter, window, cx);
        cx.emit(EditorEvent::Rename(id, title));
    }

    /// `by_key`: the focus goes back to the tab.
    pub(crate) fn end_rename(&mut self, by_key: bool, window: &mut Window, cx: &mut Context<Self>) {
        let Some(renaming) = self.tabs.renaming.take() else {
            return;
        };
        if by_key && let Some(focus) = self.tabs.focus.get(&renaming.id) {
            focus.focus(window, cx);
        }
        cx.notify();
    }

    /// The field in the place of the title, while the tab is renamed.
    pub(super) fn name_field(
        &mut self,
        tab: &OpenTab,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let renaming = self.tabs.renaming.as_mut()?;
        if renaming.id != tab.id {
            return None;
        }
        let shown = renaming.line.frame(window, cx).clamp(0.0, 1.0);
        let (typed, theme) = (renaming.input.read(cx).value(), cx.theme());
        let line = if renaming.is_refused(cx) {
            theme.danger
        } else {
            theme.muted_foreground
        };
        let ink = if renaming.id == self.session.resume().id {
            theme.foreground
        } else {
            theme.muted_foreground
        };
        // Both names lie under the field, unseen. The tab is as wide as the
        // wider one, so it keeps its width when the field opens.
        let sizer = |text: SharedString| {
            ui::label(text)
                .invisible()
                .h(px(LINE))
                .line_height(px(LINE))
                .whitespace_nowrap()
        };
        let pasted = renaming.input.clone();
        let field = Input::new(&renaming.input)
            .on_paste(move |text, window, cx| limit::paste(&pasted, text, window, cx))
            .aria_label(copy::rename::label())
            .appearance(false)
            .text_size(px(14.0))
            .line_height(px(LINE))
            .font_weight(FontWeight::MEDIUM)
            .text_color(ink)
            .p(px(0.0))
            .pl(px(BEFORE));
        let view = div()
            .relative()
            .min_w_0()
            .h(px(LINE))
            // The Enter that ends a word of an input method does not save.
            .capture_action(cx.listener(|this, _: &Enter, window, cx| {
                let input = this.tabs.renaming.as_ref().map(|name| name.input.clone());
                let composes = input.is_some_and(|input| {
                    input.update(cx, |input, cx| {
                        let composes = input.marked_text_range(window, cx).is_some();
                        if composes {
                            input.unmark_text(window, cx);
                        }
                        composes
                    })
                });
                if composes {
                    cx.stop_propagation();
                }
            }))
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                if event.keystroke.key == "escape" {
                    cx.stop_propagation();
                    this.end_rename(true, window, cx);
                }
            }))
            .child(
                v_flex()
                    .min_w_0()
                    .overflow_hidden()
                    .child(sizer(renaming.was.clone()))
                    .child(sizer(typed).mt(px(-LINE))),
            )
            .child(
                div()
                    .absolute()
                    .top_0()
                    .left(px(-BEFORE))
                    .right(px(-AFTER))
                    .h(px(LINE))
                    .child(gpui::Styled::h(field, relative(1.0))),
            )
            .child(
                div()
                    .absolute()
                    .left_0()
                    .right_0()
                    .bottom(px(-1.0))
                    .h(px(1.0))
                    .bg(line)
                    .when(shown < 1.0, |this| this.opacity(shown)),
            );
        Some(view.into_any_element())
    }
}
