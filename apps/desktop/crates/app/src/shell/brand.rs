//! The head of the sidebar: the mark, the name, and the tagline.

use gpui::{
    App, InteractiveElement as _, IntoElement, ParentElement as _, Styled as _, Window, div, img,
    prelude::FluentBuilder as _, px,
};
use gpui_component::{ActiveTheme as _, h_flex, v_flex};

use super::{EDGE, HEAD, MARK, NAME, RAIL, TAGLINE};
use crate::copy::{self, shell as text};
use crate::splash::{self, Part};
use crate::workspace::Workspace;
use crate::{titlebar, ui};

fn mix(from: f32, to: f32, share: f32) -> f32 {
    (to - from).mul_add(share, from)
}

impl Workspace {
    pub(super) fn brand(&self, cx: &App) -> impl IntoElement + use<> {
        titlebar::moves(h_flex().id("brand"))
            .h(px(HEAD))
            .flex_none()
            .overflow_hidden()
            // Open, the mark is on the line of the icons and the labels. Folded,
            // it is in the middle. Nothing is free on the right, or the narrowest
            // sidebar cuts the German tagline.
            .pl(px(mix((RAIL - MARK) / 2.0, EDGE, self.unfolded.value())))
            .gap(px(8.0))
            .child(
                splash::home(Part::Mark, img(self.logo.clone()).size(px(MARK)), cx)
                    .flex_none()
                    .debug_selector(|| "brand-mark".into()),
            )
            .when_some(self.names(), |this, shown| {
                this.child(
                    v_flex()
                        .min_w_0()
                        .opacity(shown)
                        .child(splash::home(
                            Part::Name,
                            ui::brand(copy::APP, NAME).line_height(px(20.0)),
                            cx,
                        ))
                        .child(splash::home(
                            Part::Tagline,
                            ui::muted(text::TAGLINE, TAGLINE, cx)
                                .line_height(px(16.0))
                                .truncate(),
                            cx,
                        )),
                )
            })
    }

    /// The buttons of macOS are wider than a folded sidebar. The bar of the page
    /// then goes on over it, so that they stand on one ground.
    pub fn bar_over_sidebar(&self, window: &Window, cx: &App) -> Option<gpui::Div> {
        let (width, height) = titlebar::corner(window);
        let space = self.sidebar_space(window);
        let shown = titlebar::over_sidebar(width, space);
        (shown > 0.0).then(|| {
            div()
                .absolute()
                .top_0()
                .left_0()
                .w(px(space + 1.0))
                .h(px(height + 1.0))
                .border_b_1()
                .border_color(cx.theme().border)
                .bg(cx.theme().background)
                .opacity(shown)
        })
    }
}
