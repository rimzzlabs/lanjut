//! Where the window of an input method opens. The window of GPUI asks the text
//! field for it, past the layer. So each field that can have the focus answers
//! through `Placed`.

use std::cell::Cell;
use std::ops::Range;

use gpui::{
    App, Bounds, ClipboardItem, ElementInputHandler, Focusable as _, InputHandler, IntoElement,
    Pixels, Point, Styled as _, TextInputConfiguration, UTF16Selection, Window, canvas, deferred,
};
use gpui_component::WindowExt as _;
use gpui_component::input::AnyInputState;

use super::points::Points;

thread_local! {
    /// Whether the window of GPUI has the text field now. It wants the points of
    /// the desktop. The app itself wants its own points.
    static WITH_SYSTEM: Cell<bool> = const { Cell::new(false) };
}

pub(super) fn with_system(has: bool) {
    WITH_SYSTEM.set(has);
}

/// A text field that tells its place in the points of the one who asks.
pub struct Placed<H>(pub H);

impl<H> Placed<H> {
    fn bounds_out(bounds: Bounds<Pixels>) -> Bounds<Pixels> {
        if WITH_SYSTEM.get() {
            Points::now().bounds_out(bounds)
        } else {
            bounds
        }
    }

    fn point_in(at: Point<Pixels>) -> Point<Pixels> {
        if WITH_SYSTEM.get() {
            Points::now().point_in(at)
        } else {
            at
        }
    }
}

impl<H: InputHandler> InputHandler for Placed<H> {
    fn selected_text_range(
        &mut self,
        ignore_disabled_input: bool,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<UTF16Selection> {
        self.0
            .selected_text_range(ignore_disabled_input, window, cx)
    }

    fn marked_text_range(&mut self, window: &mut Window, cx: &mut App) -> Option<Range<usize>> {
        self.0.marked_text_range(window, cx)
    }

    fn text_for_range(
        &mut self,
        range: Range<usize>,
        adjusted: &mut Option<Range<usize>>,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<String> {
        self.0.text_for_range(range, adjusted, window, cx)
    }

    fn replace_text_in_range(
        &mut self,
        range: Option<Range<usize>>,
        text: &str,
        window: &mut Window,
        cx: &mut App,
    ) {
        self.0.replace_text_in_range(range, text, window, cx);
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        range: Option<Range<usize>>,
        text: &str,
        selected: Option<Range<usize>>,
        window: &mut Window,
        cx: &mut App,
    ) {
        self.0
            .replace_and_mark_text_in_range(range, text, selected, window, cx);
    }

    fn unmark_text(&mut self, window: &mut Window, cx: &mut App) {
        self.0.unmark_text(window, cx);
    }

    fn paste(&mut self, item: ClipboardItem, window: &mut Window, cx: &mut App) {
        self.0.paste(item, window, cx);
    }

    fn bounds_for_range(
        &mut self,
        range: Range<usize>,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<Bounds<Pixels>> {
        let bounds = self.0.bounds_for_range(range, window, cx);
        bounds.map(Self::bounds_out)
    }

    fn selection_bounds_for_range(
        &mut self,
        range: Range<usize>,
        window: &mut Window,
        cx: &mut App,
    ) -> Vec<Bounds<Pixels>> {
        let parts = self.0.selection_bounds_for_range(range, window, cx);
        parts.into_iter().map(Self::bounds_out).collect()
    }

    fn character_index_for_point(
        &mut self,
        at: Point<Pixels>,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<usize> {
        self.0
            .character_index_for_point(Self::point_in(at), window, cx)
    }

    fn set_selected_text_range(&mut self, range: Range<usize>, window: &mut Window, cx: &mut App) {
        self.0.set_selected_text_range(range, window, cx);
    }

    fn element_bounds(&mut self, window: &mut Window, cx: &mut App) -> Option<Bounds<Pixels>> {
        self.0.element_bounds(window, cx).map(Self::bounds_out)
    }

    fn text_length_utf16(&mut self, window: &mut Window, cx: &mut App) -> Option<usize> {
        self.0.text_length_utf16(window, cx)
    }

    fn apple_press_and_hold_enabled(&mut self) -> bool {
        self.0.apple_press_and_hold_enabled()
    }

    fn accepts_text_input(&mut self, window: &mut Window, cx: &mut App) -> bool {
        self.0.accepts_text_input(window, cx)
    }

    fn text_input_editable_range(
        &mut self,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<Range<usize>> {
        self.0.text_input_editable_range(window, cx)
    }

    fn prefers_ime_for_printable_keys(&mut self, window: &mut Window, cx: &mut App) -> bool {
        self.0.prefers_ime_for_printable_keys(window, cx)
    }

    fn text_input_configuration(
        &mut self,
        window: &mut Window,
        cx: &mut App,
    ) -> TextInputConfiguration {
        self.0.text_input_configuration(window, cx)
    }
}

/// Answers for a one-line field. The library registers that field by itself, and
/// GPUI takes the last one of a frame. So this draws after all the rest. It
/// belongs once in the window.
pub fn last_word() -> impl IntoElement {
    let speak = canvas(
        |_, _, _| (),
        |_, (), window, cx| {
            if crate::scale::factor() == 1.0 {
                return;
            }
            let Some(AnyInputState::Input(field)) = window.focused_input(cx) else {
                return;
            };
            let state = field.read(cx);
            let focus = state.focus_handle(cx);
            if let Some(bounds) = state.text_bounds() {
                let input = Placed(ElementInputHandler::new(bounds, field));
                window.handle_input(&focus, input, cx);
            }
        },
    );
    deferred(speak.absolute().size_0()).with_priority(usize::MAX)
}
