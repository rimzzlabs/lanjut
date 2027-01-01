//! Backspace and Delete at the edge of a line, where a list can change.

use gpui::{Context, Window};

use super::RichField;

impl RichField {
    /// Backspace at the start of a line, or Delete at its end: the line and the
    /// one beside it. False where the caret is in the words.
    pub(super) fn erase_edge(
        &mut self,
        back: bool,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let head = self.head();
        let line = self.text.line_range(head);
        let edge = if back { line.start } else { line.end };
        if !self.selection.is_empty() || head != edge {
            return false;
        }
        let caret = if back {
            self.text.back(head)
        } else {
            self.text.delete_forward(head)
        };
        if let Some(caret) = caret {
            self.selection = caret..caret;
            self.reversed = false;
            self.changed(window, cx);
        }
        true
    }
}
