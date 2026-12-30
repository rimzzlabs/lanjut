//! The strip with one tab for each open résumé, and the "+" that opens another
//! one. The window owns the list, and the strip asks it for each change.

use gpui::{
    AnyElement, AppContext as _, ClickEvent, Context, Entity, InteractiveElement as _, IntoElement,
    KeyDownEvent, MouseButton, ParentElement as _, ScrollHandle, SharedString,
    StatefulInteractiveElement as _, Styled as _, Subscription, Window, canvas, div, point,
    prelude::FluentBuilder as _, px,
};
use gpui_component::{
    ActiveTheme as _, h_flex,
    input::{InputEvent, InputState},
    spinner::Spinner,
    v_flex,
};

use super::drag::TABS;
use super::letter::LetterAct;
use super::{Editor, EditorEvent, SaveState};
use lanjut_core::search::searchable;

use crate::copy::editor::tabs as text;
use crate::menu::{self, ContextMenu, Row};
use crate::popup::Popup;
use crate::settle::places;
use crate::tours::{self, steps::Spot};
use crate::ui::{self, Look};
use crate::word::Word;
use crate::{copy, icons, limit, theme, when};

/// The list has a search field when it holds more résumés than this.
const SEARCH_FROM: usize = 7;
const CORNER: f32 = 9.6;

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
    pub(crate) renaming: Option<(String, Entity<InputState>, Subscription)>,
    pub(crate) scroll: ScrollHandle,
}

impl Tabs {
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

    pub fn start_rename(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        let Some(tab) = self.tabs.open.iter().find(|tab| tab.id == id) else {
            return;
        };
        let title = self.title_of_tab(tab);
        let input = cx.new(|cx| InputState::new(window, cx).default_value(title));
        limit::set(&input, crate::files::TITLE_MAX, window, cx);
        input.update(cx, |input, cx| {
            input.focus(window, cx);
            input.select_all(window, cx);
        });
        let events = cx.subscribe_in(&input, window, |this, _, event, window, cx| match event {
            InputEvent::PressEnter { .. } => this.finish_rename(true, window, cx),
            InputEvent::Blur if window.is_window_active() => {
                this.finish_rename(false, window, cx);
            }
            _ => {}
        });
        self.tabs.renaming = Some((id.to_owned(), input, events));
        cx.notify();
    }

    fn tab_icon(&self, active: bool, cx: &Context<Self>) -> AnyElement {
        let icon = match self.shown_state() {
            SaveState::Waiting if active => {
                return Spinner::new()
                    .color(cx.theme().muted_foreground)
                    .into_any_element();
            }
            SaveState::Landed if active => icons::icon("check").text_color(cx.theme().link),
            _ => {
                let theme = cx.theme();
                let ink = if active {
                    theme.foreground
                } else {
                    theme.muted_foreground
                };
                icons::icon("file-text").text_color(ink)
            }
        };
        icon.into_any_element()
    }

    fn tab_name(&self, tab: &OpenTab, active: bool, cx: &mut Context<Self>) -> AnyElement {
        if let Some((id, input, _)) = &self.tabs.renaming
            && *id == tab.id
        {
            return div()
                .w(px(140.0))
                .on_key_down(cx.listener(|this, event: &KeyDownEvent, _, cx| {
                    if event.keystroke.key == "escape" {
                        this.end_rename(cx);
                    }
                }))
                .child(
                    ui::field(input, text::RENAME, cx)
                        .h(px(24.0))
                        .px(px(4.0))
                        .rounded(px(6.0)),
                )
                .into_any_element();
        }
        let theme = cx.theme();
        ui::label(self.title_of_tab(tab))
            .min_w_0()
            .truncate()
            .text_color(if active {
                theme.foreground
            } else {
                theme.muted_foreground
            })
            .into_any_element()
    }

    fn tab_view(&self, index: usize, tab: &OpenTab, cx: &mut Context<Self>) -> AnyElement {
        let active = tab.id == self.resume().id;
        let title = self.title_of_tab(tab);
        let group = SharedString::from(format!("tab-{}", tab.id));
        let ink = cx.theme().foreground;
        let fill = cx.theme().muted;
        let close = {
            let id = tab.id.clone();
            div()
                .id("close")
                .role(gpui::Role::Button)
                .aria_label(text::close(&title))
                .size(px(20.0))
                .flex_none()
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(5.6))
                .cursor_pointer()
                .hover(|this| this.bg(ink.opacity(0.1)))
                .when(!active, |this| {
                    this.opacity(0.0)
                        .group_hover(group.clone(), |this| this.opacity(1.0))
                })
                .child(icons::icon("x").size(px(12.0)).text_color(ink))
                .on_click(cx.listener(move |_, _, _, cx| {
                    cx.stop_propagation();
                    cx.emit(EditorEvent::Close(id.clone()));
                }))
        };
        let (shows, closes, keyed) = (tab.id.clone(), tab.id.clone(), tab.id.clone());
        let body = h_flex()
            .id(group.clone())
            .group(group)
            .role(gpui::Role::Tab)
            .aria_label(title.clone())
            .aria_selected(active)
            .tab_index(0)
            .relative()
            .flex_none()
            .h(px(36.0))
            .max_w(px(224.0))
            .pl(px(12.0))
            .pr(px(8.0))
            .gap(px(8.0))
            .cursor_pointer()
            .when(active, |this| {
                this.bg(fill)
                    .rounded_t(px(CORNER))
                    .child(curve(true, fill))
                    .child(curve(false, fill))
            })
            .when(!active, |this| {
                this.child(
                    div()
                        .absolute()
                        .left_0()
                        .right_0()
                        .top(px(2.0))
                        .bottom(px(2.0))
                        .rounded(px(CORNER))
                        .group_hover(format!("tab-{}", tab.id), move |this| {
                            this.bg(ink.opacity(0.06))
                        }),
                )
            })
            .when(self.is_dragged(&tab.id, cx), |this| this.opacity(0.5))
            .child(self.tab_icon(active, cx))
            .child(self.tab_name(tab, active, cx))
            .child(close)
            .on_click(cx.listener(move |this, event: &ClickEvent, window, cx| {
                if event.click_count() == 2 {
                    this.start_rename(&shows, window, cx);
                } else if shows != this.resume().id {
                    cx.emit(EditorEvent::Show(shows.clone()));
                } else if this.shows_letter() {
                    cx.emit(EditorEvent::Letter(LetterAct::Resume));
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
        let body = Self::drags(body, TABS, &tab.id, title, cx);
        let body = Self::makes_room(body, TABS, &tab.id, cx);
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
                    .h(px(32.0))
                    .px(px(8.0))
                    .rounded(px(CORNER))
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.show_list(false, window, cx);
                        cx.emit(EditorEvent::New);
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
        let list = Popup::new("open-list");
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
                    .size(px(28.0))
                    .px(px(0.0))
                    .rounded(px(CORNER))
                    .accessibility_label(text::ADD)
                    .tooltip(text::ADD)
                    .child(ui::quiet_icon("plus", cx)),
            )
            .content(move |_, cx| content.update(cx, |this, cx| this.saved_list(cx))),
        )
    }

    pub(super) fn strip(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let places = places("tab-places", false, window, cx);
        let ends = self::places("strip-places", false, window, cx);
        let ids = self.tabs.open.iter().map(|tab| tab.id.clone()).collect();
        let tabs: Vec<_> = self
            .drawn_order(ids, cx)
            .iter()
            .filter_map(|id| self.tabs.open.iter().find(|tab| tab.id == *id).cloned())
            .enumerate()
            .map(|(index, tab)| {
                let view = div().flex_none().child(self.tab_view(index, &tab, cx));
                places.item(tab.id, view, window, cx)
            })
            .collect();
        let scrolls = self.tabs.scroll.max_offset().x > px(CORNER);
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
            .children(tabs);
        h_flex()
            .w_full()
            .relative()
            .child(tours::mark(Spot::Tabs))
            .child(ends.frame(false))
            .h(px(40.0))
            .flex_none()
            .items_end()
            .pr(px(8.0))
            .bg(theme::extra(cx).strip)
            // A click in the strip must not take the focus from a field.
            .on_mouse_down(MouseButton::Middle, |_, _, _| {})
            .children(self.mode_switch(cx))
            .child(Self::takes_drops(list, cx))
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
