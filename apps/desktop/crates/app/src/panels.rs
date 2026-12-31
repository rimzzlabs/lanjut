//! The sheets that come over the page from the right: a new résumé, the
//! preferences, a profile, and an application. The preferences and a profile
//! are a drawer in a narrow window.

use std::rc::Rc;

use gpui::{AnyElement, Context, IntoElement as _, Window};

use crate::copy;
use crate::drawer::{self, Close, Drawer, LG};
use crate::titlebar::STRIP;
use crate::word::Word;
use crate::workspace::{Sheet, Workspace};
use crate::{flight, preferences};

impl Sheet {
    const fn label(&self) -> Word {
        match self {
            Self::Create(_) => copy::create::TITLE,
            Self::Preferences => copy::preferences::TITLE,
            Self::Profile(_) => copy::profiles::EDIT,
            Self::Application(_) => copy::shell::TRACKER,
        }
    }
}

impl Workspace {
    /// The sheet that is open, or the last one while it goes.
    pub(crate) fn sheet_layer(
        &mut self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let open = self.sheet.is_some();
        if open {
            self.last_sheet.clone_from(&self.sheet);
        }
        // The page of a new résumé flies out of its sheet, and is all that the
        // eye follows then.
        let flies = !open && flight::is_busy(cx);
        let Some(share) = self.slide.frame(open, flies, window, cx) else {
            self.last_sheet = None;
            return None;
        };
        let sheet = self.last_sheet.clone()?;
        let workspace = cx.weak_entity();
        let close: Close = Rc::new(move |window, cx| {
            workspace
                .update(cx, |this, cx| this.close_sheet(window, cx))
                .ok();
        });
        let room = f32::from(window.viewport_size().width);
        let share_of = if room < LG { 1.0 } else { 0.96 };
        let label = sheet.label().into();
        let is_low = matches!(sheet, Sheet::Profile(_) | Sheet::Preferences);
        let (width, content) = match sheet {
            Sheet::Create(sheet) => ((room * share_of).min(1344.0), sheet.into_any_element()),
            Sheet::Profile(form) => ((room * 0.94).min(704.0), form.into_any_element()),
            Sheet::Application(form) => (room.min(576.0), form.into_any_element()),
            Sheet::Preferences => (
                (room * 0.96).min(704.0),
                preferences::view(self, (room < LG).then_some(room), cx).into_any_element(),
            ),
        };
        let low = is_low && drawer::is_below(LG, window);
        let drawer = Drawer {
            id: if low { "low-sheet" } else { "sheet" },
            label,
            content,
            close,
            open,
            share,
        };
        let focus = &self.layer_focus;
        Some(if low {
            drawer::from_below(drawer, focus, &self.slide, window, cx)
        } else {
            // Below the strip, where the buttons of the window are.
            drawer::from_right(drawer, (width, STRIP), focus, cx)
        })
    }
}
