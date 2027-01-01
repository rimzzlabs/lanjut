//! The rows of a menu as they show.

use gpui::{Div, Stateful};

use crate::over::Over;
use crate::popup::noted;
use crate::theme;

use super::*;

fn line(item: &Item, on: bool, more: bool, cx: &App) -> gpui::Div {
    let theme = cx.theme();
    let ink = if item.danger {
        theme.danger
    } else {
        theme.foreground
    };
    let ground = if item.danger {
        theme.danger.opacity(0.1)
    } else {
        theme.accent
    };
    h_flex()
        .w_full()
        .min_h(px(32.0))
        .flex_none()
        .px(px(8.0))
        .gap(px(8.0))
        .rounded(px(9.6))
        .text_size(px(14.0))
        .line_height(px(20.0))
        .text_color(ink)
        .when(on, |this| this.bg(ground))
        .when(item.off, |this| this.opacity(0.5))
        .children(item.icon.as_ref().map(|icon| icon(ink)))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .when(item.check == Check::Off && item.end.is_none(), |this| {
                    this.pr(px(24.0))
                })
                .child(item.label.clone()),
        )
        .children(item.end.clone().map(|end| {
            ui::muted(end, 14.0, cx)
                .pl(px(16.0))
                .when(item.check == Check::Off, |this| this.pr(px(24.0)))
        }))
        .when(item.check == Check::On, |this| {
            this.child(ui::plain_icon("check", cx))
        })
        .when(more, |this| this.child(ui::plain_icon("caret-left", cx)))
}

pub(super) fn surface(
    state: &Entity<State>,
    rows: &Rc<Vec<Row>>,
    (least, most): Width,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let scroll = state.read(cx).scroll.clone();
    let drawn: Vec<_> = (0..rows.len())
        .map(|index| row(state, rows, index, window, cx))
        .collect();
    ui::popover(cx)
        .rounded(px(ui::RADIUS_MD))
        .id("surface")
        .role(gpui::Role::Menu)
        .children(noted("surface-of-menu".into(), true, cx))
        .child(
            v_flex()
                .id("rows")
                .min_w(px(least))
                .when_some(most, |this, most| this.max_w(px(most)))
                .p(px(4.0))
                .max_h(px(320.0))
                .overflow_y_scroll()
                .track_scroll(&scroll)
                .children(drawn),
        )
}

fn row(
    state: &Entity<State>,
    rows: &Rc<Vec<Row>>,
    index: usize,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let (item, inner) = match &rows[index] {
        Row::Note(text) => {
            return ui::muted(text.clone(), 12.0, cx)
                .flex_none()
                .whitespace_normal()
                .px(px(8.0))
                .py(px(6.0))
                .into_any_element();
        }
        Row::Label(label) | Row::Inset(label) => {
            let inset = matches!(&rows[index], Row::Inset(_));
            return ui::muted(label.clone(), 12.0, cx)
                .flex_none()
                .pl(px(if inset { 32.0 } else { 8.0 }))
                .pr(px(8.0))
                .py(px(6.0))
                .font_weight(FontWeight::MEDIUM)
                .into_any_element();
        }
        Row::Line => {
            return ui::separator(cx)
                .w_auto()
                .mx(px(-4.0))
                .my(px(4.0))
                .into_any_element();
        }
        Row::Item(item) => (item, None),
        Row::Menu(item, inner) => (item, Some(inner)),
    };
    let (at, open) = {
        let state = state.read(cx);
        (state.at, state.inner == Some(index))
    };
    let role = if item.check == Check::None {
        gpui::Role::MenuItem
    } else {
        gpui::Role::MenuItemRadio
    };
    let (points, clicks, all) = (state.clone(), state.clone(), rows.clone());
    let body = line(item, at == Some(index) || open, inner.is_some(), cx)
        .id(index)
        .role(role)
        .aria_label(item.label.clone())
        .aria_selected(item.check == Check::On)
        .when(!item.off, |this| {
            this.on_mouse_move(move |_, _, cx| {
                let state = points.read(cx);
                let inner = matches!(all[index], Row::Menu(..)).then_some(index);
                if state.at != Some(index) || state.inner != inner {
                    points.update(cx, |state, cx| {
                        state.at = Some(index);
                        state.inner = inner;
                        state.inner_at = None;
                        cx.notify();
                    });
                }
            })
            .map(|this| {
                let all = rows.clone();
                let_go(this, state, move |state, window, cx| {
                    if let Row::Item(item) = &all[index] {
                        run(state, item, window, cx);
                    }
                })
            })
            .on_click({
                let all = rows.clone();
                move |_, window, cx| {
                    if let Row::Item(item) = &all[index] {
                        run(&clicks, item, window, cx);
                    }
                }
            })
        });
    let Some(inner) = inner else {
        if !item.tools.iter().any(|tool| tool.shows) {
            return body.into_any_element();
        }
        let shows = at == Some(index);
        let buttons = item.tools.iter().enumerate();
        let buttons = buttons.filter(|(_, tool)| tool.shows);
        let buttons = buttons.map(|(which, _)| tool(state, rows, (index, which), cx));
        let buttons: Vec<_> = buttons.collect();
        return div()
            .relative()
            .child(body.pr(px(56.0)))
            .when(shows, |this| {
                this.child(
                    h_flex()
                        .absolute()
                        .top_0()
                        .bottom_0()
                        .right(px(4.0))
                        .children(buttons),
                )
            })
            .into_any_element();
    };
    let shown = motion::fade(("inner", index), open, motion::POP, window, cx);
    div()
        .relative()
        .child(body)
        .when(open || shown > 0.0, |this| {
            let menu = beside(state, rows, (index, inner), cx);
            // Over the list, which cuts off what leaves its edge.
            let menu = anchored()
                .anchor(Anchor::TopRight)
                .snap_to_window_with_margin(crate::visible::margin(8.0, window))
                .child(motion::pop(menu, shown, Side::Right, cx));
            this.child(
                div()
                    .absolute()
                    .left(px(-10.0))
                    .top(px(-4.0))
                    .child(deferred(menu).with_priority(gpui_base::POPUP_PRIORITY + 1)),
            )
        })
        .into_any_element()
}

/// Chooses the row that a person comes to with the button of the mouse still
/// down from the press that opened the menu.
fn let_go(
    row: Stateful<Div>,
    state: &Entity<State>,
    act: impl Fn(&Entity<State>, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let (presses, ups) = (state.clone(), state.clone());
    row.on_mouse_down(MouseButton::Left, move |_, _, cx| {
        presses.update(cx, |state, _| state.held = None);
    })
    .on_mouse_up(MouseButton::Left, move |_, window, cx| {
        if ups.update(cx, |state, _| state.lets_go()) {
            act(&ups, window, cx);
        }
    })
}

/// A small button at the end of a row.
fn tool(
    state: &Entity<State>,
    rows: &Rc<Vec<Row>>,
    (index, which): (usize, usize),
    cx: &App,
) -> AnyElement {
    let Row::Item(item) = &rows[index] else {
        return div().into_any_element();
    };
    let (tool, off) = (&item.tools[which], item.tools_off);
    let theme = cx.theme();
    let (quiet, icon) = (theme.muted_foreground, tool.icon);
    let (ink, ground) = if tool.danger {
        (theme.danger, theme.danger.opacity(0.1))
    } else {
        (theme.foreground, theme.foreground.opacity(0.1))
    };
    let (state, all, tip) = (state.clone(), rows.clone(), tool.tip.clone());
    div()
        .id((tool.icon, index))
        .role(gpui::Role::MenuItem)
        .aria_label(tool.name.clone())
        .size(px(24.0))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(8.0))
        .tooltip(move |window, cx| {
            gpui_component::tooltip::Tooltip::new(tip.clone()).build(window, cx)
        })
        .child(Over::new(move |share, _| {
            let icon = crate::icons::icon(icon);
            let ground_box = h_flex().size(px(24.0)).justify_center().rounded(px(8.0));
            if off {
                return ground_box.child(icon.text_color(quiet.opacity(0.5)));
            }
            ground_box
                .bg(ground.opacity(share))
                .child(icon.text_color(theme::mixed(quiet, ink, share)))
        }))
        // It takes the press also while it is off. The press else opens the row.
        .on_click(move |_, window, cx| {
            cx.stop_propagation();
            if let Row::Item(item) = &all[index]
                && !item.tools_off
            {
                run_tool(&state, &item.tools[which], window, cx);
            }
        })
        .into_any_element()
}

/// The rows beside a row.
fn beside(
    state: &Entity<State>,
    rows: &Rc<Vec<Row>>,
    (outer, inner): (usize, &[Row]),
    cx: &App,
) -> impl IntoElement + use<> {
    let at = state.read(cx).inner_at;
    let place = state.read(cx).beside.clone();
    let drawn = inner.iter().enumerate().filter_map(|(index, row)| {
        let Row::Item(item) = row else {
            return None;
        };
        let (points, clicks, all) = (state.clone(), state.clone(), rows.clone());
        let body = line(item, at == Some(index), false, cx)
            .id(index)
            .role(gpui::Role::MenuItemRadio)
            .aria_label(item.label.clone())
            .aria_selected(item.check == Check::On)
            .on_mouse_move(move |_, _, cx| {
                cx.stop_propagation();
                if points.read(cx).inner_at != Some(index) {
                    points.update(cx, |state, cx| {
                        state.inner_at = Some(index);
                        cx.notify();
                    });
                }
            })
            .map(|this| {
                let all = rows.clone();
                let_go(this, state, move |state, window, cx| {
                    if let Row::Menu(_, inner) = &all[outer]
                        && let Row::Item(item) = &inner[index]
                    {
                        run(state, item, window, cx);
                    }
                })
            })
            .on_click(move |_, window, cx| {
                cx.stop_propagation();
                if let Row::Menu(_, inner) = &all[outer]
                    && let Row::Item(item) = &inner[index]
                {
                    run(&clicks, item, window, cx);
                }
            });
        Some(body)
    });
    ui::popover(cx)
        .rounded(px(ui::RADIUS_MD))
        // The rows of the list around it have the same numbers.
        .id("beside")
        .occlude()
        .on_prepaint(move |bounds, _, _| place.set(bounds))
        .min_w(px(96.0))
        .p(px(4.0))
        .children(drawn)
}
