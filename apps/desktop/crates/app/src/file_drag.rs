//! A file that a person drags over the window.

use gpui::{App, InputEvent as _, MouseButton, MouseMoveEvent, Window};

/// Lets the place under a dragged file see it. After a key, GPUI finds nothing
/// under the pointer until the mouse moves, and a drag from another program is
/// no such move: the drop would be lost. The workspace calls it as it draws.
pub fn wake(window: &mut Window, cx: &mut App) {
    if cx.has_active_drag() && window.last_input_was_keyboard() {
        window.defer(cx, |window, cx| {
            if cx.has_active_drag() {
                let moved = MouseMoveEvent {
                    position: window.mouse_position(),
                    pressed_button: Some(MouseButton::Left),
                    modifiers: window.modifiers(),
                };
                window.dispatch_event(moved.to_platform_input(), cx);
            }
        });
    }
}
