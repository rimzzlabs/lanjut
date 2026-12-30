//! Asks which version to keep when another window saved or deleted a résumé or
//! a profile first. It has no cancel: until the person picks, no save lands.

use std::rc::Rc;

use gpui::{App, ParentElement as _, Styled as _, Window, px};
use gpui_component::{WindowExt as _, dialog::DialogFooter, v_flex};

use crate::copy::conflict as text;
use crate::theme;
use crate::ui::{self, Look};

/// What a button of the dialog does.
pub type Act = Rc<dyn Fn(&mut Window, &mut App)>;

pub struct Choice {
    pub label: crate::word::Word,
    pub act: Act,
}

/// The two ways that a save is refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Changed,
    Deleted,
}

/// Shows the question. The second choice is the main one.
pub fn ask(
    kind: Kind,
    item: &'static str,
    choices: [Choice; 2],
    window: &mut Window,
    cx: &mut App,
) {
    let choices = Rc::new(choices);
    window.open_dialog(cx, move |dialog, _, cx| {
        let (title, body) = match kind {
            Kind::Changed => (text::changed(item), text::CHANGED),
            Kind::Deleted => (text::deleted(item), text::DELETED),
        };
        let mut footer = DialogFooter::new();
        for (index, choice) in choices.iter().enumerate() {
            let look = if index == 0 {
                Look::Outline
            } else {
                Look::Primary
            };
            let act = choice.act.clone();
            footer = footer.child(ui::plain(choice.label, look, choice.label, cx).on_click(
                move |_, window, cx| {
                    window.close_dialog(cx);
                    act(window, cx);
                },
            ));
        }
        dialog
            .w(px(512.0))
            .bg(theme::card(cx))
            .title(title)
            .close_button(false)
            .overlay_closable(false)
            .keyboard(false)
            .child(v_flex().child(ui::muted(body, 14.0, cx)))
            .footer(footer)
    });
}
