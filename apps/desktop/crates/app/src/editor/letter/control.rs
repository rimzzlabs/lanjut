//! The menu at the end of the strip: the résumé, its cover letters, and what a
//! person can do with them. Without a letter it is one button that adds one.

use std::rc::Rc;

use gpui::{
    Anchor, AnyElement, App, Context, FontWeight, IntoElement as _, ParentElement as _,
    SharedString, Styled as _, WeakEntity, Window, div, prelude::FluentBuilder as _, px,
};
use gpui_component::{ActiveTheme as _, h_flex, v_flex};
use lanjut_core::words::fill;

use super::super::{Editor, EditorEvent};
use super::{LetterAct, LetterRow};
use crate::bar::{self, Says};
use crate::copy::{letter as text, library};
use crate::menu::{self, Menu, Row, Tool};
use crate::ui::{self, Look};
use crate::{icons, moving};

pub(super) const RESUME_ICON: &str = "file-text";
pub(super) const LETTER_ICON: &str = "envelope-simple";
/// The most room that the rule and the button take.
const WIDEST: f32 = 216.0;

/// What the button shows: the icon, the name, and a caret when it opens a menu.
fn label(icon: &'static str, name: SharedString, caret: bool, cx: &App) -> gpui::Div {
    h_flex()
        .min_w_0()
        .gap(px(6.0))
        .text_size(px(14.0))
        .font_weight(FontWeight::MEDIUM)
        .child(ui::quiet_icon(icon, cx))
        .child(div().min_w_0().truncate().child(name))
        .when(caret, |this| {
            this.child(
                icons::icon("caret-down")
                    .size(px(12.0))
                    .flex_none()
                    .text_color(cx.theme().muted_foreground),
            )
        })
}

/// What the control shows for a name. A letter without a name of its own has
/// words of the app, and the person's own words stay.
fn short(name: &str) -> SharedString {
    let words = [text::ADD, text::RESUME, text::TITLE];
    let known = words.into_iter().find(|word| **word == *name);
    known.map_or_else(|| name.to_owned().into(), |word| Says::from(word).shown)
}

impl Editor {
    pub fn set_letters(&mut self, rows: Vec<LetterRow>, unreadable: usize, cx: &mut Context<Self>) {
        self.letters.rows = rows;
        self.letters.unreadable = unreadable;
        cx.notify();
    }

    /// The name of the letter on screen, with the edits of a moment ago.
    pub fn letter_name(&self) -> String {
        let Some(letter) = self.letter() else {
            return String::new();
        };
        if let Some(name) = letter.name() {
            return name.into();
        }
        let mut rows = self.letters.rows.iter();
        let row = rows.find(|row| row.id == letter.id && !row.is_own);
        row.map_or_else(|| text::TITLE.into(), |row| row.name.clone())
    }

    fn name_of(&self, row: &LetterRow) -> String {
        if self.letter().is_some_and(|letter| letter.id == row.id) {
            self.letter_name()
        } else {
            row.name.clone()
        }
    }

    /// The rows of the menu.
    fn document_rows(&self, editor: WeakEntity<Self>) -> Vec<Row> {
        let act = move |act: LetterAct| -> menu::Run {
            let editor = editor.clone();
            Rc::new(move |_: &mut Window, cx: &mut App| {
                editor
                    .update(cx, |_, cx| cx.emit(EditorEvent::Letter(act.clone())))
                    .ok();
            })
        };
        let item = |name: SharedString, icon: &'static str, what: LetterAct| {
            let run = act(what);
            menu::item(name, move |window, cx| run(window, cx)).icon(icon)
        };
        let frozen = self.is_frozen();
        let current = self.letter().map(|letter| letter.id.clone());
        let resume = item(text::RESUME.into(), RESUME_ICON, LetterAct::Resume);
        let mut rows = vec![resume.checked(current.is_none()).into()];
        if !self.letters.rows.is_empty() {
            rows.push(Row::Inset(text::LETTERS.into()));
        }
        for row in &self.letters.rows {
            let name = self.name_of(row);
            let on = current.as_ref() == Some(&row.id);
            let show = LetterAct::Show(row.id.clone());
            let (rename, delete) = (
                act(LetterAct::Rename(row.id.clone())),
                act(LetterAct::Delete(row.id.clone())),
            );
            let tools = vec![
                Tool {
                    icon: "pencil-simple",
                    tip: library::RENAME.into(),
                    name: text::rename(&name).into(),
                    keys: &["f2"],
                    danger: false,
                    shows: !on,
                    run: rename,
                },
                Tool {
                    icon: "trash",
                    tip: library::DELETE.into(),
                    name: text::delete(&name).into(),
                    keys: &["delete", "backspace"],
                    danger: true,
                    shows: !on,
                    run: delete,
                },
            ];
            let letter = item(name.into(), LETTER_ICON, show);
            rows.push(letter.checked(on).tools(tools, frozen).into());
        }
        rows.push(Row::Line);
        let new = item(text::NEW.into(), "plus", LetterAct::New);
        rows.push(new.disabled(frozen).into());
        if let Some(id) = current {
            let copy = item(text::DUPLICATE.into(), "copy", LetterAct::Duplicate);
            let rename = LetterAct::Rename(id.clone());
            let rename = item(library::RENAME.into(), "pencil-simple", rename);
            let delete = item(library::DELETE.into(), "trash", LetterAct::Delete(id));
            rows.extend([
                copy.disabled(frozen).into(),
                rename.disabled(frozen).into(),
                delete.danger().disabled(frozen).into(),
            ]);
        }
        if self.letters.unreadable > 0 {
            let count = self.letters.unreadable;
            rows.push(Row::Line);
            rows.push(Row::Note(
                fill("letter.menu.unreadable", &[("count", &count)]).into(),
            ));
        }
        rows
    }

    /// The control. It is as wide as its longest name, so that the tabs beside
    /// it keep their width on each document.
    pub(in crate::editor) fn document_menu(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let has_letters = !self.letters.rows.is_empty() || self.shows_letter();
        let (icon, name): (_, SharedString) = match (has_letters, self.shows_letter()) {
            (false, _) => (LETTER_ICON, short(&text::ADD)),
            (true, false) => (RESUME_ICON, short(&text::RESUME)),
            (true, true) => (LETTER_ICON, short(&self.letter_name())),
        };
        let mut names = vec![(icon, name.clone())];
        if has_letters {
            names.push((RESUME_ICON, short(&text::RESUME)));
            let rows = self.letters.rows.iter();
            names.extend(rows.map(|row| (LETTER_ICON, short(&self.name_of(row)))));
        }
        names.sort();
        names.dedup();
        let sizers = names.into_iter().map(|(icon, name)| {
            // The rule and its gap, and the sides of the button.
            div()
                .h(px(0.0))
                .max_w_full()
                .overflow_hidden()
                .opacity(0.0)
                .pl(px(17.0))
                .pr(px(8.0))
                .child(label(icon, name, has_letters, cx))
        });
        let sizers: Vec<_> = sizers.collect();
        let key = (self.document_key(), has_letters);
        let shown = moving::entrance("document-name", &key, false, window, cx).opacity();
        let button = ui::button("document", Look::Ghost, cx)
            .h(px(28.0))
            .px(px(8.0))
            .max_w(px(WIDEST - 9.0))
            .rounded(px(8.0))
            .over(cx.theme().foreground.opacity(0.06))
            .child(label(icon, name.clone(), has_letters, cx).opacity(shown));
        let whole: SharedString = match (has_letters, self.shows_letter()) {
            (false, _) => text::ADD.into(),
            (true, false) => text::RESUME.into(),
            (true, true) => self.letter_name().into(),
        };
        let button = button
            .children(bar::note(&"document".into(), (8.0, 8.0), cx))
            .when(whole != name, |this| this.tooltip(whole.clone()));
        let control = if has_letters {
            let editor = cx.entity();
            let button = button.accessibility_label(format!("{}: {whole}", text::LABEL));
            Menu::new("document-menu", button, move |cx| {
                editor.read(cx).document_rows(editor.downgrade())
            })
            .anchor(Anchor::TopRight, 4.0)
            .least(256.0)
            .most(320.0)
            .into_any_element()
        } else {
            ui::enabled(button, !self.is_frozen())
                .accessibility_label(whole)
                .on_click(cx.listener(|_, _, _, cx| {
                    cx.emit(EditorEvent::Letter(LetterAct::New));
                }))
                .into_any_element()
        };
        v_flex()
            .flex_none()
            .ml(px(8.0))
            .max_w(px(WIDEST))
            .items_end()
            .children(sizers)
            .child(
                h_flex()
                    .items_end()
                    .gap(px(8.0))
                    .child(
                        div()
                            .flex_none()
                            .w(px(1.0))
                            .h(px(16.0))
                            .mb(px(10.0))
                            .bg(cx.theme().foreground.opacity(0.12)),
                    )
                    .child(div().mb(px(4.0)).child(control)),
            )
            .into_any_element()
    }
}
