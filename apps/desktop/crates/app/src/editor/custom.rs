//! The dialog that names a custom section.

use std::cell::Cell;
use std::rc::Rc;

use gpui::{AppContext as _, Context, ParentElement as _, Styled as _, Window, px};
use gpui_component::{
    Disableable as _, WindowExt as _, dialog::DialogFooter, input::InputState, v_flex,
};
use lanjut_core::edit;

use super::{Editor, Part};
use crate::copy::editor::custom as text;
use crate::ui::{self, Look};
use crate::{copy, limit, theme};

const LONGEST: usize = 50;

/// What is wrong with the name of a section.
fn problem(name: &str) -> Option<String> {
    match name.trim().chars().count() {
        0 => Some(text::REQUIRED.into()),
        1..=LONGEST => None,
        _ => Some(copy::rename::too_long(LONGEST)),
    }
}

impl Editor {
    pub(crate) fn name_section(
        &mut self,
        id: Option<&str>,
        name: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(id) = id {
            return self.change(window, cx, |resume| {
                if let Some(section) = resume.sections.iter_mut().find(|other| other.id == id) {
                    section.title = name.into();
                }
            });
        }
        let mut added = None;
        self.change(window, cx, |resume| {
            added = Some(edit::add_custom_section(resume, false, name));
        });
        self.show_part(added.map(Part::Section), cx);
    }

    /// Asks for the name of a new section, or for another name of a section.
    pub fn ask_section_name(
        &mut self,
        section: Option<(&str, &str)>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let id = section.map(|(id, _)| id.to_owned());
        let before = section.map_or("", |(_, title)| title).to_owned();
        let input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(text::NAME_PLACEHOLDER)
                .default_value(before.clone())
        });
        limit::set(&input, LONGEST, window, cx);
        input.update(cx, |input, cx| input.focus(window, cx));
        let (title, hint) = if id.is_some() {
            (text::RENAME_TITLE, text::RENAME_HINT)
        } else {
            (text::ADD_TITLE, text::ADD_HINT)
        };
        let editor = cx.entity();
        // It says what is wrong once the person typed, or pressed Enter.
        let tried = Rc::new(Cell::new(false));
        window.open_dialog(cx, move |dialog, _, cx| {
            let (state, editor, id) = (input.clone(), editor.clone(), id.clone());
            let asked = tried.clone();
            let name = input.read(cx).value();
            if name != before {
                tried.set(true);
            }
            let wrong = problem(&name);
            let is_wrong = wrong.is_some();
            let wrong = wrong.filter(|_| tried.get());
            // Gives whether the dialog can close.
            let submit = Rc::new(move |window: &mut Window, cx: &mut gpui::App| {
                let name = state.read(cx).value().trim().to_owned();
                if problem(&name).is_some() {
                    asked.set(true);
                    cx.refresh_windows();
                    return false;
                }
                editor.update(cx, |this, cx| {
                    this.name_section(id.as_deref(), &name, window, cx);
                });
                true
            });
            let confirm = submit.clone();
            dialog
                .w(px(448.0))
                .bg(theme::card(cx))
                .title(title)
                .child(
                    v_flex()
                        .gap(px(20.0))
                        .child(ui::muted(hint, 14.0, cx))
                        .child(ui::form_field(
                            text::NAME,
                            v_flex()
                                .gap(px(8.0))
                                .child(ui::field(&input, text::NAME, cx))
                                .children(wrong.map(|wrong| ui::error(wrong, cx))),
                        )),
                )
                .on_ok(move |_, window, cx| confirm(window, cx))
                .footer(
                    DialogFooter::new()
                        .child(
                            ui::plain("cancel", Look::Outline, text::CANCEL, cx)
                                .on_click(|_, window, cx| window.close_dialog(cx)),
                        )
                        .child(
                            ui::labeled("confirm", Look::Primary, "floppy-disk", text::SAVE, cx)
                                .disabled(is_wrong)
                                .on_click(move |_, window, cx| {
                                    if submit(window, cx) {
                                        window.close_dialog(cx);
                                    }
                                }),
                        ),
                )
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_section_name_has_1_to_50_characters() {
        assert_eq!(problem("  ").unwrap(), "Enter a section name.");
        assert!(problem(&"é".repeat(50)).is_none());
        let long = problem(&"x".repeat(51)).unwrap();
        assert_eq!(long, "Keep it to 50 characters or fewer.");
    }
}
