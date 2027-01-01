//! How many pages the letter prints, in the floating bar. It stands in the room
//! of the readiness of the résumé, so the bar and its buttons stay where they
//! are.

use gpui::{
    Anchor, AnyElement, Context, IntoElement as _, ParentElement as _, Styled as _, div, px,
};
use gpui_component::h_flex;

use super::super::Editor;
use crate::copy::letter as text;
use crate::popup::Popup;
use crate::ui::{self, Look};

impl Editor {
    pub(in crate::editor) fn letter_length(&self, cx: &mut Context<Self>) -> AnyElement {
        let pages = self.letter_pages(cx);
        let label = text::pages(pages);
        let row = || h_flex().child(ui::muted(label.clone(), 14.0, cx).whitespace_nowrap());
        // A letter that goes past one page is still fine, and a note says so.
        if pages <= 1 {
            return row().px(px(10.0)).into_any_element();
        }
        let (editor, title) = (cx.entity(), label.clone());
        Popup::new("letter-length")
            .anchor(Anchor::BottomLeft)
            .gap(10.0)
            .open(self.readiness_open)
            .on_open_change(move |open, _, cx| {
                editor.update(cx, |this, cx| this.show_readiness(open, cx));
            })
            .trigger(
                ui::button("letter-length-button", Look::Ghost, cx)
                    .h(px(32.0))
                    .rounded_full()
                    .accessibility_label(label.clone())
                    .child(
                        ui::content()
                            .child(row())
                            .child(ui::quiet_icon("caret-up", cx)),
                    ),
            )
            .content(move |_, cx| {
                ui::popover(cx)
                    .w(px(288.0))
                    .p(px(16.0))
                    .gap(px(4.0))
                    .child(ui::label(title.clone()))
                    .child(div().child(ui::muted(text::PAGES_HINT, 14.0, cx)))
            })
            .into_any_element()
    }

    /// The pages that a file has. The page in use can be longer for a moment.
    fn letter_pages(&self, cx: &Context<Self>) -> usize {
        self.preview().read(cx).drawn().printed
    }
}
