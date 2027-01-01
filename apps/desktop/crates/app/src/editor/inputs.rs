//! The inputs of a form, by the field that each one shows.

use std::collections::HashMap;
use std::time::Instant;

use gpui::{AppContext as _, Context, Entity, Subscription, Window};
use gpui_component::input::{InputEvent, InputState};
use lanjut_core::edit;
use lanjut_core::model::Resume;

use super::{Editor, EditorEvent, Input};
use crate::field::Field;
use crate::field::phone::typing;
use crate::limit;
use crate::rich::{RichEvent, RichField};
use crate::word::Word;

pub type Inputs = HashMap<Field, (Input, Subscription)>;

/// Shows the text of the résumé in inputs, and drops those of what is gone.
pub fn follow(inputs: &mut Inputs, resume: &Resume, window: &mut Window, cx: &mut Context<Editor>) {
    inputs.retain(|field, (input, _)| {
        if !field.is_in(resume) {
            return false;
        }
        match input {
            Input::Line(state) => {
                // A color that is not whole yet stays while other things
                // change.
                let typing = matches!(field, Field::Color(_)) && {
                    use gpui::Focusable as _;
                    state.focus_handle(cx).is_focused(window)
                };
                if !typing
                    && !field.agrees(resume, &state.read(cx).value())
                    && let Some(text) = field.read(resume)
                {
                    state.update(cx, |state, cx| match field {
                        Field::Header("phone") => typing::show(state, text, window, cx),
                        _ => state.set_value(text, window, cx),
                    });
                }
            }
            Input::Rich(state) => {
                let doc = field.doc(resume);
                state.update(cx, |state, cx| state.show(doc, cx));
            }
        }
        true
    });
}

impl Editor {
    /// The app shows another language. The fields take their words when they are
    /// made, so they are made again. The résumé and its undo steps stay.
    pub fn read_words_again(&mut self, cx: &mut Context<Self>) {
        self.settle_code(cx);
        self.inputs.clear();
        self.document = None;
        self.date_open = None;
        self.let_go();
        self.leave_page();
        self.show_page(true, cx);
        cx.notify();
    }
}

impl Editor {
    pub(crate) fn line(
        &mut self,
        field: Field,
        placeholder: impl Into<gpui::SharedString>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Entity<InputState> {
        if let Some((Input::Line(state), _)) = self.inputs.get(&field) {
            return state.clone();
        }
        let text = field.read(self.resume()).unwrap_or_default();
        let state = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(placeholder)
                .default_value(text)
        });
        match &field {
            Field::ContactLabel(_) => limit::set(&state, lanjut_core::links::LABEL_MAX, window, cx),
            Field::Color(_) => limit::set(&state, "#rrggbb".len(), window, cx),
            Field::Header("phone") => typing::follow(&state, cx),
            _ => limit::follow(&state, cx),
        }
        let target = field.clone();
        let subscription =
            cx.subscribe_in(&state, window, move |this, state, event, window, cx| {
                match event {
                    InputEvent::Change if this.is_frozen() => {}
                    InputEvent::Change => {
                        let text = state.read(cx).value().to_string();
                        let write = |resume: &mut Resume| target.write(resume, &text);
                        let edited = this.session.edit(Instant::now(), write);
                        // A number gets its spaces, and a pasted address can move
                        // a link to its platform.
                        let shown = target.read(this.resume()).unwrap_or_default();
                        match target {
                            Field::Header("phone") => state.update(cx, |state, cx| {
                                typing::changed(state, &shown, window, cx);
                            }),
                            Field::LinkUrl(_) if !target.agrees(this.resume(), &text) => {
                                state.update(cx, |state, cx| {
                                    limit::correct(state, &shown, window, cx);
                                });
                            }
                            _ => {}
                        }
                        if edited {
                            this.changed(cx);
                            // A pasted address can move a link to its platform, and
                            // the field then shows only the rest of it.
                            if matches!(target, Field::LinkUrl(_) | Field::ContactLabel(_))
                                || this.has_page_form()
                            {
                                this.refresh_inputs(window, cx);
                            }
                        }
                    }
                    InputEvent::Blur => {
                        this.session.end_step();
                        if let Field::LinkUrl(id) = &target {
                            this.left_links.insert(id.clone());
                        }
                    }
                    InputEvent::PressEnter { .. } => cx.emit(EditorEvent::Enter),
                    _ => {}
                }
                cx.notify();
            });
        self.inputs
            .insert(field, (Input::Line(state.clone()), subscription));
        state
    }

    pub(crate) fn rich(
        &mut self,
        field: Field,
        copy: (Word, Word),
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Entity<RichField> {
        if let Some((Input::Rich(state), _)) = self.inputs.get(&field) {
            return state.clone();
        }
        let doc = field.doc(self.resume()).cloned();
        let state = cx.new(|cx| RichField::new(doc.as_ref(), copy.0, copy.1, window, cx));
        let target = field.clone();
        let subscription =
            cx.subscribe_in(
                &state,
                window,
                move |this, state, event, _, cx| match event {
                    RichEvent::Changed if this.is_frozen() => {}
                    RichEvent::Changed => {
                        let doc = state.read(cx).doc(target.doc(this.session.resume()));
                        let Field::Entry {
                            section,
                            entry,
                            key,
                            ..
                        } = &target
                        else {
                            return;
                        };
                        let changed = this.session.edit(Instant::now(), |resume| {
                            edit::set_rich(resume, (section, entry), key, doc);
                        });
                        if changed {
                            this.changed(cx);
                        }
                    }
                    RichEvent::Left => this.session.end_step(),
                    // Only a text on the page sends these.
                    RichEvent::Done | RichEvent::Next(_) | RichEvent::Link => {}
                },
            );
        self.inputs
            .insert(field, (Input::Rich(state.clone()), subscription));
        state
    }
}
