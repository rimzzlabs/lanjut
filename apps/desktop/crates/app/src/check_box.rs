//! The check box of the web: 16 px, with a small corner, and its words beside
//! it. The one of the component library is smaller, and so are its words.

use std::rc::Rc;

use gpui::{
    App, ElementId, InteractiveElement as _, IntoElement, MouseButton, ParentElement as _,
    RenderOnce, Role, SharedString, StatefulInteractiveElement as _, Styled as _, Toggled, Window,
    div, prelude::FluentBuilder as _, px,
};
use gpui_component::{ActiveTheme as _, h_flex};

use crate::ui::outline::{Line, line};
use crate::{icons, motion, theme, ui};

type OnChange = Rc<dyn Fn(bool, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct CheckBox {
    id: ElementId,
    name: SharedString,
    /// The name shows beside it, and not only a screen reader says it.
    shows: bool,
    on: bool,
    is_off: bool,
    change: Option<OnChange>,
}

impl CheckBox {
    pub fn new(id: impl Into<ElementId>, name: impl Into<SharedString>, on: bool) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            shows: false,
            on,
            is_off: false,
            change: None,
        }
    }

    pub const fn labeled(mut self) -> Self {
        self.shows = true;
        self
    }

    pub const fn disabled(mut self, is_off: bool) -> Self {
        self.is_off = is_off;
        self
    }

    pub fn on_change(mut self, change: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.change = Some(Rc::new(change));
        self
    }
}

impl RenderOnce for CheckBox {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let focus = window.use_keyed_state((self.id.clone(), "focus"), cx, |_, cx| {
            cx.focus_handle().tab_stop(true)
        });
        let focus = focus.read(cx).clone();
        let is_marked = focus.is_focused(window) && window.last_input_was_keyboard();
        let key = (self.id.clone(), "on");
        let share = motion::fade(key, self.on, motion::TOUCH, window, cx);
        let theme = cx.theme();
        let rest = if theme::extra(cx).dark {
            theme.input.opacity(0.3)
        } else {
            gpui::transparent_black()
        };
        let mark = icons::icon("check").size(px(14.0));
        let square = div()
            .size(px(16.0))
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(4.0))
            .border_1()
            .border_color(theme::mixed(theme.input, theme.primary, share))
            .bg(theme::mixed(rest, theme.primary, share))
            .map(|this| {
                if is_marked {
                    this.border_color(theme.ring)
                } else if self.on {
                    this.shadow(vec![ui::shadow(1.0, 2.0, 0.0, 0.05)])
                } else {
                    // A shadow would show through the box, which has no ground.
                    this
                }
            })
            .child(mark.text_color(gpui::white().opacity(share)));
        let square = div()
            .relative()
            .flex_none()
            .child(square)
            .when(is_marked, |this| this.child(line(Line::Soft(4.0), cx)));
        let (on, change) = (self.on, self.change.filter(|_| !self.is_off));
        h_flex()
            .id(self.id)
            .role(Role::CheckBox)
            .aria_label(self.name.clone())
            .aria_toggled(if on { Toggled::True } else { Toggled::False })
            .gap(px(8.0))
            .when(!self.is_off, |this| this.track_focus(&focus))
            // A press with the mouse leaves the focus where it is.
            .on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default())
            .when_some(change, |this, change| {
                this.cursor_pointer()
                    .on_click(move |_, window, cx| change(!on, window, cx))
            })
            .child(square)
            .when(self.shows, |this| {
                this.child(
                    ui::label(self.name)
                        .min_w_0()
                        .font_weight(gpui::FontWeight::NORMAL),
                )
            })
    }
}
