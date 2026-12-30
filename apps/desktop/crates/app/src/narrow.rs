//! What the pages show over the whole window when it is narrow: the preview of
//! a template in a drawer, and the forms of the editor in a sheet.

use std::rc::Rc;

use gpui::{AnyElement, Context, IntoElement as _, Window};
use gpui_component::WindowExt as _;

use crate::drawer::{self, LG};
use crate::preferences;
use crate::workspace::{Page, Sheet, Workspace};

impl Workspace {
    pub(crate) fn narrow_layer(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let covered = self.sheet.is_some() || window.has_active_dialog(cx);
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

    /// The profile and the preferences are a drawer below `lg`.
    pub(crate) fn low_sheet(
        &self,
        sheet: &Sheet,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        if !drawer::is_below(LG, window) {
            return None;
        }
        let (label, content) = match sheet {
            Sheet::Profile(form) => (crate::copy::profiles::EDIT, form.clone().into_any_element()),
            Sheet::Preferences => (
                crate::copy::preferences::TITLE,
                preferences::view(self, cx).into_any_element(),
            ),
            Sheet::Create(_) | Sheet::Application(_) => return None,
        };
        let workspace = cx.weak_entity();
        let close: drawer::Close = Rc::new(move |window, cx| {
            workspace
                .update(cx, |this, cx| this.close_sheet(window, cx))
                .ok();
        });
        let focus = &self.layer_focus;
        Some(drawer::from_below(
            "low-sheet",
            label,
            content,
            focus,
            close,
            window,
            cx,
        ))
    }
}
