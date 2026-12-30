//! The sheets that come over the page from the right: a new résumé, the
//! preferences, a profile, and an application.

use gpui::{
    AnyElement, Context, InteractiveElement as _, IntoElement as _, ParentElement as _,
    StatefulInteractiveElement as _, Styled as _, Window, div, px,
};
use gpui_component::{FocusTrapElement as _, h_flex, v_flex};

use crate::drawer::LG;
use crate::shell::BAR;
use crate::workspace::{Sheet, Workspace};
use crate::{preferences, theme, ui};

impl Workspace {
    pub(crate) fn sheet_layer(
        &self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let sheet = self.sheet.clone()?;
        if let Some(low) = self.low_sheet(&sheet, window, cx) {
            return Some(low);
        }
        let room = f32::from(window.viewport_size().width);
        let share = if room < LG { 1.0 } else { 0.96 };
        let (width, content) = match sheet {
            Sheet::Create(sheet) => ((room * share).min(1344.0), sheet.into_any_element()),
            Sheet::Profile(form) => ((room * 0.94).min(704.0), form.into_any_element()),
            Sheet::Application(form) => (room.min(576.0), form.into_any_element()),
            Sheet::Preferences => (
                (room * 0.96).min(704.0),
                preferences::view(self, cx).into_any_element(),
            ),
        };
        let panel = v_flex()
            .size_full()
            .bg(theme::card(cx))
            .shadow(vec![ui::shadow(10.0, 24.0, -4.0, 0.2)])
            .on_key_down(cx.listener(|this, event: &gpui::KeyDownEvent, window, cx| {
                if event.keystroke.key == "escape" {
                    this.close_sheet(window, cx);
                }
            }))
            .child(content)
            .focus_trap("sheet", &self.layer_focus);
        Some(
            h_flex()
                .absolute()
                .inset_0()
                // Below the bar, where the buttons of the window are.
                .pt(px(BAR + 1.0))
                .occlude()
                .bg(gpui::black().opacity(if theme::extra(cx).dark { 0.4 } else { 0.12 }))
                .child(
                    div()
                        .id("sheet-backdrop")
                        .flex_1()
                        .h_full()
                        .on_click(cx.listener(|this, _, window, cx| this.close_sheet(window, cx))),
                )
                .child(div().w(px(width)).h_full().flex_none().child(panel))
                .into_any_element(),
        )
    }
}
