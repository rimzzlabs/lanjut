//! The library with no résumé, and the thanks under every library.

use gpui::{
    App, Context, FontWeight, IntoElement, ParentElement as _, Styled as _, div,
    prelude::FluentBuilder as _, px,
};
use gpui_component::{ActiveTheme as _, Disableable as _, h_flex, v_flex};

use crate::copy::library as text;
use crate::dashes::dashes;
use crate::library::{LibraryEvent, LibraryView};
use crate::tours::{self, steps::Spot};
use crate::ui::{self, Look};
use crate::word::Word::Key;
use crate::{links, theme};

/// The corner of the place that takes a dropped backup.
const RADIUS: f32 = 28.8;

/// Two blank pages, fanned: the picture of an empty library. They are paths,
/// because GPUI does not turn an element.
fn fanned_pages() -> impl IntoElement {
    // Each line of a page: its place and its size as shares of the width.
    const LINES: [(f32, f32, f32, f32); 14] = [
        (0.09, 0.1, 0.35, 0.035),
        (0.09, 0.16, 0.23, 0.02),
        (0.62, 0.1, 0.29, 0.02),
        (0.66, 0.135, 0.25, 0.02),
        (0.09, 0.28, 0.23, 0.025),
        (0.09, 0.33, 0.82, 0.018),
        (0.09, 0.373, 0.77, 0.018),
        (0.09, 0.416, 0.57, 0.018),
        (0.09, 0.53, 0.28, 0.025),
        (0.09, 0.58, 0.37, 0.018),
        (0.09, 0.623, 0.75, 0.018),
        (0.09, 0.666, 0.7, 0.018),
        (0.09, 0.78, 0.2, 0.025),
        (0.09, 0.83, 0.65, 0.018),
    ];
    let draw = |bounds: gpui::Bounds<gpui::Pixels>, left: f32, top: f32, width: f32, turn: f32| {
        let height = width * 297.0 / 210.0;
        let (sin, cos) = turn.to_radians().sin_cos();
        let (middle_x, middle_y) = (left + width / 2.0, top + height / 2.0);
        // A box inside the page, turned around the middle of the page.
        move |x: f32, y: f32, w: f32, h: f32, builder: gpui::PathBuilder| {
            let mut path = builder;
            let at = |x: f32, y: f32| {
                let (dx, dy) = (x - width / 2.0, y - height / 2.0);
                let turned = gpui::point(
                    px(dx.mul_add(cos, -(dy * sin)) + middle_x),
                    px(dx.mul_add(sin, dy * cos) + middle_y),
                );
                bounds.origin + turned
            };
            path.move_to(at(x, y));
            path.line_to(at(x + w, y));
            path.line_to(at(x + w, y + h));
            path.line_to(at(x, y + h));
            path.close();
            path.build().ok()
        }
    };
    gpui::canvas(
        |_, _, _| (),
        move |bounds, (), window, _| {
            for (left, top, width, turn) in [(8.0, 8.0, 72.0, -8.0), (36.0, 0.0, 80.0, 4.0)] {
                let height = width * 297.0 / 210.0;
                let shape = draw(bounds, left, top, width, turn);
                let fill = gpui::PathBuilder::fill;
                // The shadow, as a few faint pages that grow.
                for grow in [3.0, 2.0, 1.0] {
                    let shade = shape(
                        -grow,
                        1.0 - grow + 2.0,
                        2.0f32.mul_add(grow, width),
                        2.0f32.mul_add(grow, height),
                        fill(),
                    );
                    if let Some(path) = shade {
                        window.paint_path(path, gpui::black().opacity(0.035));
                    }
                }
                if let Some(path) = shape(0.0, 0.0, width, height, fill()) {
                    window.paint_path(path, gpui::white());
                }
                let edge = gpui::PathBuilder::stroke(px(1.0));
                if let Some(path) = shape(0.0, 0.0, width, height, edge) {
                    window.paint_path(path, gpui::black().opacity(0.1));
                }
                for (x, y, w, h) in LINES {
                    let tone = if h > 0.02 { 0.9 } else { 0.94 };
                    let [x, w, h] = [x, w, h].map(|share| share * width);
                    if let Some(path) = shape(x, y * height, w, h, fill()) {
                        window.paint_path(path, gpui::hsla(0.0, 0.0, tone, 1.0));
                    }
                }
            }
        },
    )
    .w(px(128.0))
    .h(px(112.0))
}

impl LibraryView {
    /// The profile that the empty library names. It has no résumé, but another
    /// one has.
    pub(crate) fn empty_profile(&self) -> Option<String> {
        (!self.library().resumes.is_empty()).then(|| self.profile_name())
    }

    /// Whether the files on this device are all unreadable, so "No résumés
    /// yet" would be a lie.
    pub(crate) const fn holds_only_bad_files(&self) -> bool {
        let library = self.library();
        library.resumes.is_empty() && !library.bad_files.is_empty()
    }

    pub(crate) fn empty(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        if self.holds_only_bad_files() {
            let actions = Self::ways_to_start(cx);
            return v_flex().py(px(48.0)).items_center().child(actions);
        }
        let named = self.empty_profile();
        let body = if named.is_some() {
            text::EMPTY_PROFILE
        } else {
            text::EMPTY_BODY
        };
        v_flex()
            .flex_1()
            .py(px(64.0))
            .items_center()
            .justify_center()
            .child(fanned_pages())
            .child(ui::title(text::empty_title(named.as_deref()), 24.0).mt(px(24.0)))
            .child(ui::empty_body(body, cx).mt(px(8.0)).max_w(px(448.0)))
            .child(Self::ways_to_start(cx).mt(px(24.0)))
            // Only a device with nothing on it has nothing to mix a backup with.
            .when(self.is_new(), |this| {
                this.relative()
                    .rounded(px(RADIUS))
                    .px(px(2.0))
                    .py(px(66.0))
                    .when(cx.has_active_drag(), |this| {
                        let ink = cx.theme().primary;
                        this.bg(ink.opacity(0.05))
                            .child(dashes(RADIUS, 2.0, ink.opacity(0.6)))
                    })
                    .child(self.restore_offer(cx).mt(px(24.0)))
            })
    }

    /// The quiet offer to a person who used Lanjut on another device.
    fn restore_offer(&self, cx: &mut Context<Self>) -> gpui::Div {
        let row = h_flex()
            .h(px(36.0))
            .gap(px(6.0))
            .justify_center()
            .text_size(px(14.0));
        if cx.has_active_drag() {
            return row
                .font_weight(FontWeight::MEDIUM)
                .text_color(cx.theme().link)
                .child(text::RESTORE_HINT);
        }
        row.child(ui::muted(text::RESTORE_TITLE, 14.0, cx)).child(
            ui::labeled(
                "restore-empty",
                Look::Link,
                "tray-arrow-up",
                Key("platform.emptyState.restoreButton"),
                cx,
            )
            .px(px(0.0))
            .disabled(self.busy())
            .takes_focus()
            .on_click(cx.listener(|this, _, window, cx| this.ask_import(window, cx))),
        )
    }

    /// The two ways into a first résumé.
    fn ways_to_start(cx: &mut Context<Self>) -> gpui::Div {
        h_flex()
            .gap(px(8.0))
            .child(tours::marked(
                Spot::Create,
                ui::labeled(
                    "start-sample",
                    Look::Primary,
                    "file-text",
                    text::START_SAMPLE,
                    cx,
                )
                .takes_focus()
                .h(px(40.0))
                .on_click(cx.listener(|_, _, _, cx| cx.emit(LibraryEvent::Create(None)))),
            ))
            .child(
                ui::labeled(
                    "browse-templates",
                    Look::Outline,
                    "squares-four",
                    text::BROWSE,
                    cx,
                )
                .h(px(40.0))
                .on_click(cx.listener(|_, _, _, cx| cx.emit(LibraryEvent::Templates))),
            )
    }

    pub(crate) fn thanks(cx: &App) -> impl IntoElement + use<> {
        v_flex()
            .pt(px(32.0))
            .gap(px(12.0))
            .child(ui::title(text::THANKS, 16.0))
            .child(
                h_flex()
                    .p(px(20.0))
                    .gap(px(20.0))
                    .justify_between()
                    .rounded(px(ui::RADIUS_XL))
                    .bg(theme::card(cx))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .child(ui::muted(text::THANKS_BODY, 14.0, cx).max_w(px(576.0))),
                    )
                    .child(
                        ui::labeled(
                            "contribute",
                            Look::Outline,
                            "github-mark",
                            text::CONTRIBUTE,
                            cx,
                        )
                        .on_click(|_, _, cx| cx.open_url(links::CONTRIBUTING)),
                    ),
            )
    }
}
