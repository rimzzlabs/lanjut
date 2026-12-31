//! What the pages show over the whole window when it is narrow: the preview of
//! a template in a drawer, and the forms of the editor in a sheet.

use gpui::{AnyElement, Context, Window};
use gpui_component::WindowExt as _;

use crate::workspace::{Page, Workspace};

impl Workspace {
    pub(crate) fn narrow_layer(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let covered =
            self.sheet.is_some() || self.feedback_sheet.open || window.has_active_dialog(cx);
        if let Some(editor) = self.editor.as_ref().filter(|_| self.page != Page::Editor) {
            editor.update(cx, |editor, _| editor.leave_forms());
        }
        if let Some(templates) = &self.templates
            && self.page != Page::Templates
        {
            templates.update(cx, |templates, _| templates.leave());
        }
        match (self.page, &self.editor, &self.templates) {
            (Page::Editor, Some(editor), _) => {
                editor.update(cx, |editor, cx| editor.forms_sheet(covered, window, cx))
            }
            (Page::Templates, _, Some(templates)) => {
                templates.update(cx, |templates, cx| templates.drawer(covered, window, cx))
            }
            _ => None,
        }
    }
}
