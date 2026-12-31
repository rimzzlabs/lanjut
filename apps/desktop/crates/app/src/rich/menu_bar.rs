//! What the Edit menu of macOS does in a rich text field. Its keys come here
//! only when the field did not take them itself.

use gpui::{Context, Div, InteractiveElement as _, Stateful, Window};
use gpui_component::input::{Copy, Cut, Paste, Redo, SelectAll, Undo};

use super::RichField;

impl RichField {
    pub(super) fn hears_menu(&self, field: Stateful<Div>, cx: &Context<Self>) -> Stateful<Div> {
        let field = field
            .on_action(Self::edits(cx, |this, _: &Paste, window, cx| {
                this.paste(false, window, cx);
            }))
            .on_action(Self::edits(cx, |this, _: &SelectAll, window, cx| {
                this.select_all(window, cx);
            }));
        let field = if self.selection.is_empty() {
            field
        } else {
            field
                .on_action(Self::edits(cx, |this, _: &Cut, window, cx| {
                    this.cut(window, cx);
                }))
                .on_action(Self::edits(cx, |this, _: &Copy, _, cx| this.copy(cx)))
        };
        // The steps of a text on the page are those of the résumé.
        if self.page.is_some() {
            return field;
        }
        field
            .on_action(cx.listener(|this, _: &Undo, window, cx| this.undo(window, cx)))
            .on_action(cx.listener(|this, _: &Redo, window, cx| this.redo(window, cx)))
    }

    /// As with the keys, nothing happens while an input method composes.
    fn edits<A: 'static>(
        cx: &Context<Self>,
        act: impl Fn(&mut Self, &A, &mut Window, &mut Context<Self>) + 'static,
    ) -> impl Fn(&A, &mut Window, &mut gpui::App) + 'static {
        cx.listener(move |this, action, window, cx| {
            if this.marked.is_none() {
                this.rule = None;
                this.column = None;
                act(this, action, window, cx);
            }
        })
    }
}
