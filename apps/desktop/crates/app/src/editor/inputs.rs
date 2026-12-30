//! The inputs of a form, by the field that each one shows.

use std::collections::HashMap;

use gpui::{Context, Subscription, Window};
use lanjut_core::model::Resume;

use super::{Editor, Input};
use crate::field::Field;

pub type Inputs = HashMap<Field, (Input, Subscription)>;

/// Shows the text of the résumé in inputs, and drops those of what is gone.
pub fn follow(inputs: &mut Inputs, resume: &Resume, window: &mut Window, cx: &mut Context<Editor>) {
    inputs.retain(|field, (input, _)| {
        let Some(text) = field.read(resume) else {
            return false;
        };
        match input {
            Input::Line(state) => {
                // A color that is not whole yet stays while other things
                // change.
                let typing = matches!(field, Field::Color(_)) && {
                    use gpui::Focusable as _;
                    state.focus_handle(cx).is_focused(window)
                };
                if !typing && !field.agrees(resume, &state.read(cx).value()) {
                    state.update(cx, |state, cx| state.set_value(text, window, cx));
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
