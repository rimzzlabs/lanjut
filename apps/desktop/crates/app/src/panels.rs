//! The sheets that come over the page from the right: a new résumé, the
//! preferences, a profile, and an application. The preferences and a profile
//! are a drawer in a narrow window.

use std::rc::Rc;

use gpui::{AnyElement, Context, IntoElement as _, Window};

use crate::copy;
use crate::drawer::{self, Close, Drawer, LG};
use crate::titlebar::{self, STRIP};
use crate::word::Word;
use crate::workspace::{Sheet, Workspace};
use crate::{flight, preferences};

/// The width of the sheet of a new résumé in a window of `room`. In a small
/// window it takes all of it. Else it leaves the buttons of macOS free, which
/// take `corner` at the left.
fn create_width(room: f32, corner: f32) -> f32 {
    if room < LG {
        room
    } else {
        (room * 0.96).min(1344.0).min(room - corner)
    }
}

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
        let room = f32::from(crate::visible::room(window).width);
        let label = sheet.label().into();
        let is_low = matches!(sheet, Sheet::Profile(_) | Sheet::Preferences);
        let (width, content) = match sheet {
            Sheet::Create(sheet) => (
                create_width(room, titlebar::corner(window).0),
                sheet.into_any_element(),
            ),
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sheet_of_a_new_resume_leaves_the_buttons_of_macos_free() {
        let free = |is_mac, is_full| {
            let corner = titlebar::corner_of(is_mac, is_full).0;
            [1024.0, 1280.0, 1400.0, 2000.0].map(|room| (room - create_width(room, corner)).round())
        };
        assert_eq!(free(true, false), [80.0, 80.0, 80.0, 656.0]);
        // There macOS hides its buttons, and Windows has them at the right.
        for (is_mac, is_full) in [(true, true), (false, false), (false, true)] {
            assert_eq!(free(is_mac, is_full), [41.0, 51.0, 56.0, 656.0]);
        }
    }
}
