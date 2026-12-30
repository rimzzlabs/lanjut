//! Below `lg` the preview of a preset rises in a drawer over the gallery: its
//! name on top, the pages, and the same controls as on the wide page.

use std::rc::Rc;

use gpui::{
    AnyElement, Context, InteractiveElement as _, IntoElement as _, ParentElement as _,
    StatefulInteractiveElement as _, Styled as _, Window, div, px,
};
use gpui_component::{
    ActiveTheme as _, h_flex,
    scroll::{ScrollableElement as _, ScrollbarAxis},
    v_flex,
};

use super::TemplatesView;
use crate::copy::templates as text;
use crate::drawer::{self, Drawer, LG};
use crate::{preview, ui};

impl TemplatesView {
    /// Follows the width of the window. The tiles behind the drawer are those
    /// of the gallery, on the sample persons.
    pub(super) fn settle_width(&mut self, window: &Window, cx: &mut Context<Self>) {
        let narrow = drawer::is_below(LG, window);
        if narrow != self.narrow {
            self.narrow = narrow;
            self.draw_tiles(cx);
        }
    }

    /// The page went away. The preset may still be open for the way back.
    pub fn leave(&mut self) {
        self.layer.leave();
    }

    /// `covered`: something else over the page has the keyboard.
    pub fn drawer(
        &mut self,
        covered: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let open = self.open.filter(|_| drawer::is_below(LG, window));
        if !covered {
            let is_open = self.open.is_some();
            self.layer.follow(is_open, open.is_some(), window, cx);
        }
        let shows = open.is_some();
        let share = self.layer.share(self.open.is_some(), shows, window, cx)?;
        // On its way out it is still the one that was open.
        self.last_open = open.or(self.last_open);
        let open = self.last_open?;
        let view = cx.weak_entity();
        let close: drawer::Close = Rc::new(move |_, cx| {
            view.update(cx, |this, cx| this.pick(None, cx)).ok();
        });
        let head = h_flex()
            .flex_none()
            .w_full()
            .px(px(16.0))
            .py(px(12.0))
            .gap(px(12.0))
            .border_b_1()
            .border_color(cx.theme().border)
            .child(
                ui::title(open.name(), 20.0)
                    .font_weight(gpui::FontWeight::EXTRA_BOLD)
                    .flex_1()
                    .min_w_0()
                    .truncate(),
            )
            .child(drawer::close_button(&close, cx));
        let pages = div()
            .relative()
            .flex_1()
            .min_h_0()
            .w_full()
            .child(
                div()
                    .id("drawer-pages")
                    .size_full()
                    .overflow_y_scroll()
                    .track_scroll(&self.page_scroll)
                    .child(div().p(px(16.0)).child(preview::sheets(&self.pages, cx))),
            )
            .scrollbar(&self.page_scroll, ScrollbarAxis::Vertical);
        let content = v_flex()
            .size_full()
            .child(head)
            .child(pages)
            .child(self.controls(open, cx));
        let label = text::preview_of(&open.name());
        let focus = &self.layer.focus;
        let drawer = Drawer {
            id: "template-drawer",
            label: label.into(),
            content: content.into_any_element(),
            close,
            open: shows,
            share,
        };
        let slide = &self.layer.slide;
        Some(drawer::from_below(drawer, focus, slide, window, cx))
    }
}
