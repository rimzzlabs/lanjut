//! How a long text looks in a form: its tools, its box, and its words.

use gpui::{
    Context, InteractiveElement as _, IntoElement, MouseButton, ParentElement as _, Render,
    StatefulInteractiveElement as _, Styled as _, Window, div, prelude::FluentBuilder as _, px,
};
use gpui_component::{ActiveTheme as _, v_flex};

use super::element::RichElement;
use super::{FIELD, Nest, RichField, Unnest};
use crate::editor::{Redo, Undo};
use crate::{theme, ui};

impl RichField {
    fn body(&self, window: &Window, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let focused = self.focus.is_focused(window);
        let theme = cx.theme();
        let line = if self.wrong {
            theme.danger
        } else if focused {
            theme.ring
        } else {
            theme.input
        };
        let field = div()
            .id("rich-text")
            .aria_label(self.label.clone())
            .key_context(FIELD)
            .track_focus(&self.focus)
            .on_action(cx.listener(|this, _: &Undo, window, cx| this.undo(window, cx)))
            .on_action(cx.listener(|this, _: &Redo, window, cx| this.redo(window, cx)))
            .on_action(cx.listener(|this, _: &Nest, window, cx| this.nest(true, window, cx)))
            .on_action(cx.listener(|this, _: &Unnest, window, cx| this.nest(false, window, cx)))
            .cursor_text()
            .w_full()
            .min_h(px(96.0))
            .max_h(px(224.0))
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .px(px(12.0))
            .py(px(8.0))
            .rounded(px(ui::RADIUS_MD))
            .border_1()
            .border_color(line)
            .bg(theme::extra(cx).field)
            .on_key_down(cx.listener(Self::on_key))
            .on_mouse_down(MouseButton::Left, cx.listener(Self::on_mouse_down))
            .on_mouse_move(cx.listener(Self::on_drag))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, window, cx| this.clicked(window, cx)),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|this, _, _, _| this.dragging = false),
            )
            .when(self.text.is_blank(), |this| {
                this.child(
                    div()
                        .h(px(0.0))
                        .child(ui::muted(self.placeholder.clone(), 14.0, cx)),
                )
            })
            .child(RichElement { field: cx.entity() });
        #[cfg(target_os = "macos")]
        let field = self.hears_menu(field, cx);
        field
    }
}

impl Render for RichField {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.page.is_some() {
            return self.bare(window, cx).into_any_element();
        }
        // Not a shadow, which would show through the ground of the field.
        let color = if self.wrong {
            Some(cx.theme().danger.opacity(0.2))
        } else {
            let focused = self.focus.is_focused(window);
            focused.then(|| cx.theme().ring.opacity(0.5))
        };
        let ring = color.map(|color| {
            div()
                .absolute()
                .inset(px(-3.0))
                .rounded(px(ui::RADIUS_MD + 3.0))
                .border_3()
                .border_color(color)
        });
        v_flex()
            .w_full()
            .gap(px(6.0))
            .child(self.toolbar(window, cx))
            .child(
                div()
                    .relative()
                    .w_full()
                    .child(self.body(window, cx))
                    .children(ring),
            )
            .children(self.bubble(window, cx))
            .into_any_element()
    }
}
