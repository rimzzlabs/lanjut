//! The fields of a letter in the Content tab, in the order of the page.

use gpui::{
    Anchor, AppContext as _, Context, Div, Entity, Focusable as _, IntoElement as _,
    ParentElement as _, Styled as _, Window, div, prelude::FluentBuilder as _, px,
};
use gpui_component::input::{InputEvent, InputState};
use gpui_component::{ActiveTheme as _, h_flex, v_flex};
use lanjut_core::letter_words::{LetterField, hints};

use super::super::panel::block_head;
use super::super::{Editor, EditorEvent, Input};
use super::LetterAct;
use super::calendar::{Chosen, DayCalendar};
use crate::copy::letter::{self as text, panel};
use crate::popup::Popup;
use crate::rich::{RichEvent, RichField};
use crate::ui::{self, Look};
use crate::word::Word::{self, Key, Own};
use crate::{limit, theme};

fn block(head: (&'static str, Word, Word), last: bool, cx: &Context<Editor>) -> Div {
    v_flex()
        .w_full()
        .py(px(20.0))
        .gap(px(16.0))
        .when(!last, |this| {
            this.border_b_1().border_color(cx.theme().border)
        })
        .child(block_head(head.0, head.1, head.2, None, cx))
}

impl Editor {
    /// A new letter starts in its first field.
    pub fn start_letter(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if Self::is_narrow(window) {
            return;
        }
        let first = self.letter_line(LetterField::Name, window, cx);
        first.read(cx).focus_handle(cx).focus(window, cx);
    }

    pub(crate) fn letter_line(
        &mut self,
        field: LetterField,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Entity<InputState> {
        if let Some((Input::Line(state), _)) = self.letters.inputs.get(&field) {
            return state.clone();
        }
        let value = self.resolved();
        let value = value.and_then(|letter| letter.line(field).map(str::to_owned));
        let state =
            cx.new(|cx| InputState::new(window, cx).default_value(value.unwrap_or_default()));
        limit::follow(&state, cx);
        let events = cx.subscribe_in(&state, window, move |this, state, event, window, cx| {
            match event {
                InputEvent::Change => {
                    let text = state.read(cx).value().to_string();
                    this.write_letter_line(field, &text, window, cx);
                }
                InputEvent::PressEnter { .. } => cx.emit(EditorEvent::Enter),
                _ => {}
            }
            cx.notify();
        });
        let input = (Input::Line(state.clone()), events);
        self.letters.inputs.insert(field, input);
        state
    }

    pub(crate) fn letter_body(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Entity<RichField> {
        let field = LetterField::Body;
        if let Some((Input::Rich(state), _)) = self.letters.inputs.get(&field) {
            return state.clone();
        }
        let letter = self.resolved();
        let state = cx.new(|cx| {
            let doc = letter.as_ref().map(|letter| letter.body());
            let label = Key(field.label_key());
            RichField::new(doc, label, Own(""), window, cx).marks_placeholders()
        });
        let events = cx.subscribe_in(&state, window, |this, state, event, window, cx| {
            match event {
                RichEvent::Changed => {
                    let text = state.read(cx).text().clone();
                    this.write_letter_body(&text, window, cx);
                }
                // Only a text on the page needs the others.
                RichEvent::Left | RichEvent::Done | RichEvent::Next(_) | RichEvent::Link => {}
            }
        });
        let input = (Input::Rich(state.clone()), events);
        self.letters.inputs.insert(field, input);
        state
    }

    fn letter_field(
        &mut self,
        field: LetterField,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let label = Key(field.label_key());
        let state = self.letter_line(field, window, cx);
        ui::form_field(label, ui::field(&state, label, cx))
    }

    /// Makes the calendar at the date of the letter, with the focus in it.
    pub(in crate::editor) fn open_days(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Entity<DayCalendar> {
        let value = self.resolved();
        let value = value.and_then(|letter| letter.line(LetterField::Date).map(str::to_owned));
        let days = cx.new(|cx| DayCalendar::new(&value.unwrap_or_default(), cx));
        let events = cx.subscribe_in(&days, window, |this, _, event: &Chosen, window, cx| {
            this.write_letter_line(LetterField::Date, &event.0, window, cx);
            this.letters.days_open = false;
            this.close_value(window, cx);
            cx.notify();
        });
        days.read(cx).focus.clone().focus(window, cx);
        self.letters.days = Some((days.clone(), events));
        days
    }

    pub(crate) fn show_days(&mut self, open: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.letters.days_open = open;
        if open {
            self.open_days(window, cx);
        }
        cx.notify();
    }

    fn date_field(&self, cx: &mut Context<Self>) -> Div {
        let label = Key(LetterField::Date.label_key());
        let printed = self.printed_day();
        let shown = if printed.is_empty() {
            text::NO_DATE.into()
        } else {
            printed
        };
        let button = ui::button("letter-date", Look::Ghost, cx)
            .w_full()
            .border_1()
            .border_color(cx.theme().input)
            .bg(theme::extra(cx).field)
            .accessibility_label(format!("{label}: {shown}"))
            .child(
                ui::content()
                    .w_full()
                    .justify_between()
                    .font_weight(gpui::FontWeight::NORMAL)
                    .child(shown)
                    .child(ui::quiet_icon("calendar-blank", cx)),
            );
        let (editor, content) = (cx.entity(), cx.entity());
        let popup = Popup::new("letter-days")
            .anchor(Anchor::TopRight)
            .gap(4.0)
            .open(self.letters.days_open)
            .wide()
            .focuses_itself()
            .on_open_change(move |open, window, cx| {
                editor.update(cx, |this, cx| this.show_days(open, window, cx));
            })
            .trigger(button)
            .content(move |_, cx| div().children(content.read(cx).days()));
        ui::form_field(label, popup)
    }

    pub(in crate::editor) fn days(&self) -> Option<Entity<DayCalendar>> {
        self.letters.days.as_ref().map(|(days, _)| days.clone())
    }

    /// The body, over what each of its paragraphs can say.
    fn body_field(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let state = self.letter_body(window, cx);
        let ideas = hints(&self.resume().language).iter().map(|hint| {
            h_flex()
                .items_start()
                .child(ui::muted("•", 14.0, cx).w(px(16.0)).flex_none())
                .child(ui::muted(hint.clone(), 14.0, cx).flex_1().min_w_0())
        });
        let ideas = v_flex()
            .w_full()
            .child(ui::muted(panel::IDEAS, 14.0, cx))
            .children(ideas.collect::<Vec<_>>());
        ui::form_field(Key(LetterField::Body.label_key()), state).child(ideas)
    }

    pub(in crate::editor) fn letter_form(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let fields = || v_flex().w_full().gap(px(16.0));
        let recipient = LetterField::RECIPIENT.map(|field| self.letter_field(field, window, cx));
        let to = fields().child(self.date_field(cx)).children(recipient);
        let hint = ui::muted(panel::OPTIONAL, 14.0, cx);
        let letter = fields()
            .child(
                self.letter_field(LetterField::Subject, window, cx)
                    .child(hint),
            )
            .child(self.letter_field(LetterField::Greeting, window, cx))
            .child(self.body_field(window, cx))
            .child(self.letter_field(LetterField::Closing, window, cx))
            .child(self.letter_field(LetterField::Signature, window, cx));
        let back = ui::plain("edit-resume", Look::Outline, panel::EDIT_RESUME, cx)
            .w_full()
            .on_click(cx.listener(|_, _, _, cx| {
                cx.emit(EditorEvent::Letter(LetterAct::Resume));
            }));
        v_flex()
            .w_full()
            .px(px(16.0))
            .child(block(("user", panel::TO, panel::TO_HINT), false, cx).child(to))
            .child(
                block(
                    ("envelope-simple-open", panel::LETTER, panel::LETTER_HINT),
                    false,
                    cx,
                )
                .child(letter),
            )
            .child(
                block(
                    ("identification-card", panel::FROM, panel::FROM_HINT),
                    true,
                    cx,
                )
                .child(back.into_any_element()),
            )
    }
}
