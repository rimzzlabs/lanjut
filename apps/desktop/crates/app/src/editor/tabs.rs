//! The strip with one tab for each open résumé, and the "+" that opens another
//! one. The window owns the list, and the strip asks it for each change.

use std::collections::HashMap;

use gpui::{
    AnyElement, AppContext as _, ClickEvent, Context, Entity, FocusHandle, InteractiveElement as _,
    IntoElement, KeyDownEvent, MouseButton, ParentElement as _, ScrollHandle, SharedString,
    StatefulInteractiveElement as _, Styled as _, Subscription, Window, canvas, div, point,
    prelude::FluentBuilder as _, px,
};
use gpui_component::{
    ActiveTheme as _, h_flex,
    input::{InputEvent, InputState},
    v_flex,
};

use super::drag::TABS;
use super::letter::LetterAct;
use super::save_icon::{SaveIcon, Sign};
use super::tab_name::Renaming;
use super::{Editor, EditorEvent, SaveState};
use lanjut_core::search::searchable;

use crate::copy::editor::tabs as text;
use crate::glow::glow;
use crate::menu::{self, ContextMenu, Row};
use crate::popup::Popup;
use crate::settle::{Places, places};
use crate::tours::{self, steps::Spot};
use crate::ui::{self, Look};
use crate::word::Word;
use crate::{copy, icons, theme, when};

/// The list has a search field when it holds more résumés than this.
const SEARCH_FROM: usize = 7;
const CORNER: f32 = 9.6;
/// The strip has a frame before its first tab.
pub(super) const FIRST_TAB: usize = 1;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpenTab {
    pub id: String,
    pub title: String,
}

/// A résumé of the active profile, for the list of the "+".
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SavedResume {
    pub id: String,
    pub title: String,
    pub edited: String,
}

#[derive(Default)]
pub struct Tabs {
    pub open: Vec<OpenTab>,
    pub saved: Vec<SavedResume>,
    pub list_open: bool,
    pub(super) search: Option<(Entity<InputState>, Subscription)>,
    pub(crate) renaming: Option<Renaming>,
    /// The tab itself, for the way back from the field of its name.
    pub(super) focus: HashMap<String, FocusHandle>,
    pub(crate) scroll: ScrollHandle,
}

impl Tabs {
    /// The row has more tabs than room.
    pub(super) fn scrolls(&self) -> bool {
        self.scroll.max_offset().x > px(CORNER)
    }

    fn is_open(&self, id: &str) -> bool {
        self.open.iter().any(|tab| tab.id == id)
    }

    /// What the list shows: the résumés without a tab, or every one that
    /// matches a search.
    pub(super) fn listed(&self, query: &str) -> Vec<&SavedResume> {
        let query = searchable(query.trim());
        self.saved
            .iter()
            .filter(|resume| {
                if query.is_empty() {
                    !self.is_open(&resume.id)
                } else {
                    searchable(&resume.title).contains(&query)
                }
            })
            .collect()
    }
}

fn shown(title: &str) -> SharedString {
    let title = title.trim();
    if title.is_empty() {
        copy::library::UNTITLED.into()
    } else {
        title.to_owned().into()
    }
}

/// The concave curve between the active tab and the page under it.
fn curve(left: bool, color: gpui::Hsla) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, (), window, _| {
            let r = px(CORNER);
            let (outer, inner) = if left {
                (bounds.left(), bounds.right())
            } else {
                (bounds.right(), bounds.left())
            };
            let (top, bottom) = (bounds.bottom() - r, bounds.bottom());
            let mut path = gpui::PathBuilder::fill();
            path.move_to(point(inner, top));
            path.curve_to(point(outer, bottom), point(inner, bottom));
            path.line_to(point(inner, bottom));
            path.close();
            if let Ok(path) = path.build() {
                window.paint_path(path, color);
            }
        },
    )
    .absolute()
    .bottom_0()
    .size(px(CORNER))
    .map(|this| {
        if left {
            this.left(px(-CORNER))
        } else {
            this.right(px(-CORNER))
        }
    })
}

impl Editor {
    pub fn set_tabs(
        &mut self,
        open: Vec<OpenTab>,
        saved: Vec<SavedResume>,
        cx: &mut Context<Self>,
    ) {
        let mut old = std::mem::take(&mut self.tabs.focus);
        for tab in &open {
            let focus = old.remove(&tab.id);
            let focus = focus.unwrap_or_else(|| cx.focus_handle().tab_index(0).tab_stop(true));
            self.tabs.focus.insert(tab.id.clone(), focus);
        }
        self.tabs.open = open;
        self.tabs.saved = saved;
        cx.notify();
    }

    pub(super) fn title_of_tab(&self, tab: &OpenTab) -> SharedString {
        if tab.id == self.resume().id {
            shown(&self.resume().title)
        } else {
            shown(&tab.title)
        }
    }

    fn tab_icon(&self, active: bool) -> SaveIcon {
        let sign = match self.shown_state() {
            _ if !active => Sign::Quiet,
            SaveState::Rest => Sign::Rest,
            SaveState::Waiting => Sign::Saves,
            SaveState::Landed => Sign::Landed,
            SaveState::Failed(_) => Sign::Failed,
        };
        SaveIcon { sign }
    }

    fn tab_name(&self, tab: &OpenTab) -> AnyElement {
        ui::label(self.title_of_tab(tab))
            .line_height(px(20.0))
            .min_w_0()
            .truncate()
            .into_any_element()
    }

    fn tab_view(
        &mut self,
        index: usize,
        tab: &OpenTab,
        places: &Places,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let field = self.name_field(tab, window, cx);
        let active = tab.id == self.resume().id;
        let lifted = self.is_dragged(&tab.id) || places.is_lifted(&tab.id);
        let title = self.title_of_tab(tab);
        let group = SharedString::from(format!("tab-{}", tab.id));
        let ink = cx.theme().foreground;
        let fill = cx.theme().muted;
        let (shows, closes, keyed) = (tab.id.clone(), tab.id.clone(), tab.id.clone());
        let body = h_flex()
            .id(group.clone())
            .group(group)
            .role(gpui::Role::Tab)
            .aria_label(title.clone())
            .aria_selected(active)
            .relative()
            .flex_none()
            .h(px(36.0))
            .max_w(px(224.0))
            .pl(px(12.0))
            .pr(px(32.0))
            .gap(px(8.0))
            .when(active, |this| {
                this.bg(fill)
                    .rounded_t(px(CORNER))
                    .child(curve(true, fill))
                    .child(curve(false, fill))
            })
            .when(!active, |this| {
                this.child(glow("glow", ink.opacity(0.06)).radius(CORNER).room(2.0))
            })
            // Over the others it has a ground of its own.
            .when(!active && lifted, |this| {
                this.child(
                    div()
                        .absolute()
                        .left_0()
                        .right_0()
                        .top(px(2.0))
                        .bottom(px(2.0))
                        .rounded(px(CORNER))
                        .bg(theme::extra(cx).strip.blend(ink.opacity(0.06))),
                )
            })
            .child(self.tab_icon(active));
        // While the name is edited, the tab does nothing else.
        if let Some(field) = field {
            return body.child(field).into_any_element();
        }
        let (over, hovered) = crate::glow::over(tab.id.clone(), window, cx);
        let share = if active || lifted { 1.0 } else { over };
        let close = {
            let id = tab.id.clone();
            div()
                .id("close")
                .role(gpui::Role::Button)
                .aria_label(text::close(&title))
                .absolute()
                .right(px(6.0))
                .size(px(24.0))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(5.6))
                .cursor_pointer()
                .when(!active, |this| this.opacity(over))
                .child(glow("close-glow", ink.opacity(0.1)).radius(5.6))
                .child(icons::icon("x").size(px(12.0)).text_color(ink))
                .on_click(cx.listener(move |_, _, _, cx| {
                    cx.stop_propagation();
                    cx.emit(EditorEvent::Close(id.clone()));
                }))
        };
        let focus = self.tabs.focus.get(&tab.id);
        let body = body
            .when_some(focus, |this, focus| this.track_focus(focus))
            .cursor_pointer()
            .on_hover(crate::glow::note(hovered))
            .text_color(theme::mixed(cx.theme().muted_foreground, ink, share))
            .child(self.tab_name(tab))
            .child(close)
            .on_click(cx.listener(move |this, event: &ClickEvent, window, cx| {
                if shows == this.resume().id {
                    if event.click_count() == 2 {
                        this.start_rename(&shows, window, cx);
                    } else if this.shows_letter() {
                        cx.emit(EditorEvent::Letter(LetterAct::Resume));
                    }
                } else if event.click_count() < 2 {
                    // The second click of two comes here only when unsaved
                    // work stopped the move. Then no name opens.
                    cx.emit(EditorEvent::Show(shows.clone()));
                }
            }))
            .on_key_down(cx.listener(move |this, event: &KeyDownEvent, window, cx| {
                this.on_tab_key(&keyed, event, window, cx);
            }))
            .on_aux_click(cx.listener(move |_, event: &ClickEvent, _, cx| {
                if event.is_middle_click() {
                    cx.emit(EditorEvent::Close(closes.clone()));
                }
            }));
        // No tab moves while one of the names is edited.
        let body = if self.tabs.renaming.is_none() {
            Self::drags(body, TABS, &tab.id, places, cx)
        } else {
            body
        };
        self.with_menu(index, tab, body, cx)
    }

    fn with_menu(
        &self,
        index: usize,
        tab: &OpenTab,
        body: gpui::Stateful<gpui::Div>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let (editor, id) = (cx.entity(), tab.id.clone());
        let before = index.checked_sub(1).and_then(|at| self.tabs.open.get(at));
        let before = before.map(|tab| tab.id.clone());
        let after = self.tabs.open.get(index + 1).map(|tab| tab.id.clone());
        let menu = SharedString::from(format!("tab-menu-{}", tab.id));
        ContextMenu::new(menu, body, move |_| {
            let item = |label: Word, icon: &'static str, event: Option<EditorEvent>| {
                let editor = editor.clone();
                let off = event.is_none();
                let event = std::cell::Cell::new(event);
                menu::item(label, move |_, cx| {
                    if let Some(event) = event.take() {
                        editor.update(cx, |_, cx| cx.emit(event));
                    }
                })
                .icon(icon)
                .disabled(off)
            };
            let moves =
                |to: &Option<String>| to.clone().map(|to| EditorEvent::Move(id.clone(), to));
            let (renames, named) = (editor.clone(), id.clone());
            let rename = menu::item(text::RENAME, move |window, cx| {
                renames.update(cx, |this, cx| this.start_rename(&named, window, cx));
            });
            let copy = Some(EditorEvent::Duplicate(id.clone()));
            let delete = Some(EditorEvent::Delete(id.clone()));
            vec![
                rename.icon("pencil-simple").into(),
                item(text::DUPLICATE, "copy", copy).into(),
                Row::Line,
                item(text::LEFT, "arrow-left", moves(&before)).into(),
                item(text::RIGHT, "arrow-right", moves(&after)).into(),
                Row::Line,
                item(text::CLOSE, "x", Some(EditorEvent::Close(id.clone()))).into(),
                item(text::DELETE, "trash", delete).danger().into(),
            ]
        })
        .into_any_element()
    }

    /// Opens or closes the list of the "+". With nothing to list, the "+"
    /// makes a new résumé at once.
    pub fn show_list(&mut self, open: bool, window: &mut Window, cx: &mut Context<Self>) {
        if open && self.tabs.listed("").is_empty() {
            return cx.emit(EditorEvent::New);
        }
        self.tabs.list_open = open;
        self.tabs.search = None;
        if open && self.tabs.listed("").len() > SEARCH_FROM {
            let input = cx.new(|cx| InputState::new(window, cx).placeholder(text::SEARCH));
            input.update(cx, |input, cx| input.focus(window, cx));
            let events = cx.subscribe(&input, |_, _, _: &InputEvent, cx| cx.notify());
            self.tabs.search = Some((input, events));
        }
        cx.notify();
    }

    fn saved_list(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let search = self.tabs.search.as_ref().map(|(input, _)| input);
        let query = search.map_or_else(String::new, |input| input.read(cx).value().to_string());
        let rows: Vec<_> = self
            .tabs
            .listed(&query)
            .into_iter()
            .map(|resume| {
                let id = resume.id.clone();
                ui::button(SharedString::from(id.clone()), Look::Ghost, cx)
                    .w_full()
                    .h(px(44.0))
                    .px(px(8.0))
                    .rounded(px(CORNER))
                    .row()
                    .over(cx.theme().accent)
                    .accessibility_label(shown(&resume.title))
                    .child(
                        ui::content()
                            .w_full()
                            .gap(px(8.0))
                            .font_weight(gpui::FontWeight::NORMAL)
                            .child(ui::quiet_icon("file-text", cx))
                            .child(
                                v_flex()
                                    .flex_1()
                                    .min_w_0()
                                    .child(div().truncate().child(shown(&resume.title)))
                                    .child(ui::muted(
                                        text::edited(&when::short_since(&resume.edited)),
                                        12.0,
                                        cx,
                                    )),
                            )
                            .when(self.tabs.is_open(&resume.id), |this| {
                                this.child(ui::muted(text::OPEN, 12.0, cx))
                            }),
                    )
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.show_list(false, window, cx);
                        cx.emit(EditorEvent::Show(id.clone()));
                    }))
            })
            .collect();
        let none = rows.is_empty();
        ui::popover(cx)
            .w(px(224.0))
            .p(px(4.0))
            .capture_key_down(cx.listener(Self::on_list_key))
            .children(search.map(|input| {
                div().pb(px(4.0)).child(
                    ui::field(input, text::SEARCH, cx)
                        .h(px(32.0))
                        .prefix(ui::quiet_icon("magnifying-glass", cx)),
                )
            }))
            .child(
                ui::menu_row("new-resume", ui::quiet_icon("plus", cx), text::NEW, cx)
                    .font_weight(gpui::FontWeight::NORMAL)
                    .h(px(32.0))
                    .px(px(8.0))
                    .rounded(px(CORNER))
                    .row()
                    .over(cx.theme().accent)
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.show_list(false, window, cx);
                        // After the list gave the focus back to its button,
                        // which the sheet then keeps for its own end.
                        let this = cx.entity();
                        crate::after::draw(window, cx, move |_, cx| {
                            this.update(cx, |_, cx| cx.emit(EditorEvent::New));
                        });
                    })),
            )
            .child(ui::separator(cx).my(px(4.0)))
            .child(
                v_flex()
                    .id("saved")
                    .max_h(px(242.0))
                    .overflow_y_scroll()
                    .children(rows),
            )
            .when(none, |this| {
                this.child(
                    ui::muted(text::no_match(&query), 14.0, cx)
                        .px(px(8.0))
                        .py(px(6.0)),
                )
            })
    }

    fn add_tab(&self, cx: &mut Context<Self>) -> gpui::Div {
        let (editor, content, keys) = (cx.entity(), cx.entity(), cx.entity());
        let list = Popup::new("open-list").starts_at_first();
        // The search takes the focus. A short list has none.
        let list = if self.tabs.search.is_some() {
            list.focuses_itself()
        } else {
            list
        };
        div().mb(px(4.0)).flex_none().child(
            list.on_key(move |event, window, cx| {
                keys.update(cx, |this, cx| this.on_list_key(event, window, cx));
            })
            .open(self.tabs.list_open)
            .on_open_change(move |open, window, cx| {
                editor.update(cx, |this, cx| this.show_list(open, window, cx));
            })
            .trigger(
                ui::button("add-tab", Look::Ghost, cx)
                    .takes_focus()
                    .size(px(28.0))
                    .px(px(0.0))
                    .rounded(px(CORNER))
                    .accessibility_label(text::ADD)
                    .tooltip(text::ADD)
                    .quiet()
                    .over(cx.theme().foreground.opacity(0.06))
                    .child(ui::InkIcon("plus")),
            )
            .content(move |_, cx| content.update(cx, |this, cx| this.saved_list(cx))),
        )
    }

    pub(super) fn strip(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        self.carry_on(true, window, cx);
        // What is beside a name that grows goes with it, and does not glide.
        let names = self.tabs.renaming.is_some();
        let places = places("tab-places", names, window, cx);
        let ends = self::places("strip-places", names, window, cx);
        let ids = self.tabs.open.iter().map(|tab| tab.id.clone()).collect();
        let order = self.drawn_order(ids);
        let find = |id: &String| self.tabs.open.iter().find(|tab| tab.id == *id).cloned();
        let order: Vec<_> = order.iter().filter_map(find).collect();
        let tabs: Vec<_> = order
            .into_iter()
            .enumerate()
            .map(|(index, tab)| {
                let view = div()
                    .flex_none()
                    .child(self.tab_view(index, &tab, &places, window, cx));
                places.item(tab.id, view, window, cx)
            })
            .collect();
        let scrolls = self.tabs.scrolls();
        let list = h_flex()
            .id("tabs")
            .relative()
            .child(places.frame(true))
            .role(gpui::Role::TabList)
            .min_w_0()
            .h_full()
            .items_end()
            .gap(px(4.0))
            .pl(px(10.0))
            .pr(px(9.0))
            // With room for every tab nothing cuts off one that glides in from
            // the right.
            .when(scrolls, |this| this.overflow_x_scroll())
            .track_scroll(&self.tabs.scroll)
            .children(tabs)
            .child(places.top());
        // The tour shows the tabs alone, and a mark in the list would scroll.
        let mark = div().absolute().left_0().right_0().bottom_0().h(px(36.0));
        let list = h_flex()
            .relative()
            .min_w_0()
            .h_full()
            .child(list)
            .child(mark.child(tours::mark(Spot::Tabs)));
        h_flex()
            .w_full()
            .relative()
            .child(ends.frame(false))
            .h(px(40.0))
            .flex_none()
            .items_end()
            .pr(px(8.0))
            .bg(theme::extra(cx).strip)
            // A click in the strip must not take the focus from a field.
            .on_mouse_down(MouseButton::Middle, |_, _, _| {})
            .children(self.mode_switch(cx))
            .child(list)
            .child(ends.item("add", self.add_tab(cx), window, cx))
            .child(div().flex_1())
            .child(self.document_menu(window, cx))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_list_leaves_out_open_resumes_until_a_search() {
        let saved = |id: &str, title: &str| SavedResume {
            id: id.into(),
            title: title.into(),
            edited: String::new(),
        };
        let tabs = Tabs {
            open: vec![OpenTab {
                id: "a".into(),
                title: "Engineer".into(),
            }],
            saved: vec![saved("a", "Engineer"), saved("b", "Designer")],
            ..Tabs::default()
        };
        let ids = |query| -> Vec<_> {
            let listed = tabs.listed(query).into_iter();
            listed.map(|resume| resume.id.as_str()).collect()
        };
        assert_eq!(ids(""), ["b"]);
        assert_eq!(ids("ENGIN"), ["a"]);
        assert!(ids("nobody").is_empty());
    }
}
