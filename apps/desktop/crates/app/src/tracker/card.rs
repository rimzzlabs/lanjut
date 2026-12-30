//! One application in the list: who, the role, what was sent, how far it went,
//! and how long ago.

use gpui::{
    AnyElement, App, FontWeight, InteractiveElement as _, IntoElement, ParentElement as _,
    SharedString, StatefulInteractiveElement as _, Styled as _, Window, div,
    prelude::FluentBuilder as _, px,
};
use gpui_component::{ActiveTheme as _, h_flex, tooltip::Tooltip, v_flex};
use lanjut_core::application::{Application, Stage, is_web_address};

use super::stage_icon;
use crate::copy::tracker as text;
use crate::word::Word;
use crate::{icons, theme, ui, when};

const STEPS: usize = 4;

/// The first letter of a company. The web app draws the icon of its website,
/// but this app makes no request for one.
pub fn mark(application: &Application, size: f32, cx: &App) -> gpui::Div {
    ui::brand(
        application.company_initial(),
        if size > 40.0 { 16.0 } else { 14.0 },
    )
    .size(px(size))
    .flex()
    .flex_none()
    .items_center()
    .justify_center()
    .rounded(px(ui::RADIUS_LG))
    .bg(cx.theme().muted)
    .border_1()
    .border_color(cx.theme().foreground.opacity(0.08))
    .text_color(cx.theme().muted_foreground)
}

fn reached(stage: Stage) -> usize {
    match stage {
        Stage::Saved => 1,
        Stage::Applied => 2,
        Stage::Interview => 3,
        Stage::Offer => STEPS,
        Stage::Rejected => 0,
    }
}

fn track(application: &Application, cx: &App) -> impl IntoElement + use<> {
    let stage = application.stage;
    let name = text::stage(stage);
    let (closed, steps) = (stage == Stage::Rejected, reached(stage));
    let label = if closed {
        name.into()
    } else {
        text::progress(steps, &name)
    };
    let ink = if closed {
        cx.theme().danger
    } else {
        cx.theme().muted_foreground
    };
    let since = application.stage_since().to_owned();
    let day = when::long_date(&since);
    h_flex()
        .gap(px(12.0))
        .child(
            h_flex()
                .id("track")
                .role(gpui::Role::Image)
                .aria_label(label)
                .w(px(96.0))
                .flex_none()
                .gap(px(4.0))
                .children((0..STEPS).map(|step| {
                    div().h(px(6.0)).flex_1().rounded_full().bg(if closed {
                        cx.theme().danger.opacity(0.35)
                    } else if step < steps {
                        cx.theme().primary
                    } else {
                        cx.theme().foreground.opacity(0.1)
                    })
                })),
        )
        .child(
            h_flex()
                .id("since")
                .min_w_0()
                .gap(px(6.0))
                .child(icons::icon(stage_icon(stage)).text_color(ink))
                .child(
                    ui::muted(text::since(&name, &when::since(&since)), 14.0, cx)
                        .text_color(ink)
                        .truncate(),
                )
                .when_some(day, |this, day| {
                    this.tooltip(move |window, cx| Tooltip::new(day.clone()).build(window, cx))
                }),
        )
}

fn page_link(
    id: &'static str,
    icon: &'static str,
    label: Word,
    address: Option<&str>,
    cx: &App,
) -> Option<AnyElement> {
    let address = address
        .filter(|address| is_web_address(address))?
        .to_owned();
    let button = ui::icon_button(id, icon, label, 32.0, cx)
        .quiet()
        .on_click(move |_, _, cx| {
            cx.stop_propagation();
            cx.open_url(&address);
        });
    Some(button.into_any_element())
}

const RADIUS: f32 = 28.8;

/// A click anywhere on the card opens it. The links in it open their pages.
pub fn card<F: Fn(&mut Window, &mut App) + 'static>(
    application: &Application,
    resume: Option<String>,
    open: F,
    cx: &App,
) -> gpui::Stateful<gpui::Div> {
    let theme = cx.theme();
    let (edge, over) = (
        theme.foreground.opacity(0.08),
        theme.foreground.opacity(0.15),
    );
    let ground = theme.muted.opacity(0.3);
    let focus = theme.ring;
    let company = SharedString::from(application.company.clone());
    let links = [
        page_link(
            "posting",
            "briefcase",
            text::OPEN_POSTING,
            application.posting_url.as_deref(),
            cx,
        ),
        page_link(
            "portal",
            "compass",
            text::OPEN_PORTAL,
            application.portal_url.as_deref(),
            cx,
        ),
    ];
    v_flex()
        .id(SharedString::from(format!(
            "application-{}",
            application.id
        )))
        .role(gpui::Role::Button)
        .aria_label(text::open(&application.role, &application.company))
        .tab_index(0)
        .min_w_0()
        .h_full()
        .gap(px(20.0))
        // The web draws the line around the card. Here it takes a pixel of it.
        .p(px(19.0))
        .rounded(px(RADIUS))
        .bg(theme::card(cx))
        .border_1()
        .border_color(edge)
        .cursor_pointer()
        .relative()
        .child(crate::glow::glow("glow", ground).edge(over).radius(RADIUS))
        .focus_visible(move |this| this.border_color(focus))
        .on_click(move |_, window, cx| open(window, cx))
        .child(
            h_flex()
                .gap(px(12.0))
                .child(mark(application, 36.0, cx))
                .child(
                    ui::muted(company, 14.0, cx)
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .font_weight(FontWeight::MEDIUM),
                )
                .child(
                    h_flex()
                        .my(px(-4.0))
                        .mr(px(-8.0))
                        .children(links.into_iter().flatten()),
                ),
        )
        .child(
            v_flex()
                .min_w_0()
                .gap(px(6.0))
                .child(
                    ui::title(application.role.clone(), 20.0)
                        .line_height(px(25.0))
                        .line_clamp(2),
                )
                .children(resume.map(|title| {
                    h_flex()
                        .min_w_0()
                        .gap(px(6.0))
                        .child(ui::quiet_icon("file-text", cx))
                        .child(ui::muted(title, 14.0, cx).truncate())
                })),
        )
        .child(div().mt_auto().child(track(application, cx)))
}
