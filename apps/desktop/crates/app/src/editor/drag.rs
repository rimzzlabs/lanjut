//! Rows that a person drags to another place. The others make room at once,
//! and the résumé changes when the row lands.

use gpui::{
    AppContext as _, Context, Div, DragMoveEvent, InteractiveElement, IntoElement, KeyDownEvent,
    ParentElement as _, Render, SharedString, Stateful, StatefulInteractiveElement as _,
    Styled as _, Window, div, px,
};
use gpui_component::ActiveTheme as _;
use lanjut_core::sections;

use super::entries::Place;
use super::{Editor, EditorEvent};
use crate::copy::editor as text;
use crate::word::Word;
use crate::{theme, ui};

/// The list of the sections, and the one of the tabs. Every other list has the
/// id of its section.
pub const SECTIONS: &str = "sections";
pub const TABS: &str = "tabs";

/// A row on its way, and what shows at the pointer.
#[derive(Clone)]
pub struct Row {
    list: String,
    id: String,
    label: SharedString,
}

impl Render for Row {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .px(px(12.0))
            .py(px(8.0))
            .max_w(px(240.0))
            .truncate()
            .rounded(px(ui::RADIUS_MD))
            .bg(theme::card(cx))
            .border_1()
            .border_color(cx.theme().border)
            .shadow(vec![ui::shadow(4.0, 12.0, -2.0, 0.15)])
            .text_size(px(14.0))
            .text_color(cx.theme().foreground)
            .child(self.label.clone())
    }
}

/// The ids after `dragged` lands in the place of `over`.
fn landed(mut ids: Vec<String>, dragged: &str, over: &str) -> Vec<String> {
    let place = |id: &str| ids.iter().position(|other| other == id);
    if let (Some(from), Some(to)) = (place(dragged), place(over)) {
        let id = ids.remove(from);
        ids.insert(to, id);
    }
    ids
}

impl Editor {
    fn is_moving(&self, cx: &Context<Self>) -> bool {
        self.carried || cx.has_active_drag()
    }

    /// The order to draw a list in while one of its rows is on its way.
    pub(super) fn drawn_order(&self, ids: Vec<String>, cx: &Context<Self>) -> Vec<String> {
        match &self.drop {
            Some((dragged, over)) if self.is_moving(cx) => landed(ids, dragged, over),
            _ => ids,
        }
    }

    pub(super) fn is_dragged(&self, id: &str, cx: &Context<Self>) -> bool {
        self.is_moving(cx) && self.drop.as_ref().is_some_and(|(dragged, _)| dragged == id)
    }

    /// Lets a handle, or a whole row, start the move of a row.
    pub(super) fn drags(
        handle: Stateful<Div>,
        list: &str,
        id: &str,
        label: impl Into<SharedString>,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let row = Row {
            list: list.into(),
            id: id.into(),
            label: label.into(),
        };
        let editor = cx.entity();
        handle.on_drag(row, move |row, _, _, cx| {
            editor.update(cx, |this, _| {
                this.carried = false;
                this.drop = Some((row.id.clone(), row.id.clone()));
            });
            cx.new(|_| row.clone())
        })
    }

    /// Takes note when a dragged row of the same list is over this one.
    pub(super) fn makes_room<E: InteractiveElement>(
        row: E,
        list: &str,
        id: &str,
        cx: &Context<Self>,
    ) -> E {
        let (list, id) = (list.to_owned(), id.to_owned());
        row.on_drag_move(cx.listener(move |this, event: &DragMoveEvent<Row>, _, cx| {
            if !event.bounds.contains(&event.event.position) {
                return;
            }
            let row = event.drag(cx);
            if row.list != list || row.id == id {
                return;
            }
            let next = Some((row.id.clone(), id.clone()));
            if this.drop != next {
                this.drop = next;
                cx.notify();
            }
        }))
    }

    /// Ends the move when the row lands anywhere in its list.
    pub(super) fn takes_drops<E: InteractiveElement>(list: E, cx: &Context<Self>) -> E {
        list.on_drop(cx.listener(|this, row: &Row, window, cx| {
            this.land(&row.list, &row.id, window, cx);
        }))
    }

    /// Puts the row `id` where it is over now.
    fn land(&mut self, list: &str, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.carried = false;
        cx.notify();
        let Some((dragged, over)) = self.drop.take() else {
            return;
        };
        if dragged == over || dragged != id {
            return;
        }
        match list {
            TABS => cx.emit(EditorEvent::Move(dragged, over)),
            SECTIONS => self.change(window, cx, |resume| {
                sections::move_to(resume, &dragged, &over);
            }),
            section => self.change(window, cx, |resume| {
                sections::move_entry(resume, section, &dragged, &over);
            }),
        }
    }

    /// The rows of a list that can take another place.
    fn movable(&self, list: &str) -> Vec<String> {
        let sections = &self.resume().sections;
        if list == SECTIONS {
            let movable = sections
                .iter()
                .filter(|section| sections::is_movable(section));
            return movable.map(|section| section.id.clone()).collect();
        }
        let section = sections.iter().find(|section| section.id == list);
        let entries = section.map_or(&[][..], |section| &section.entries);
        entries.iter().map(|entry| entry.id.clone()).collect()
    }

    /// Space or Enter picks a row up and puts it down, the arrows move it, and
    /// Escape brings it back.
    pub(crate) fn on_grip_key(
        &mut self,
        list: &str,
        id: &str,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let own = self.drop.as_ref().filter(|(dragged, _)| dragged == id);
        let over = own.filter(|_| self.carried).map(|(_, over)| over.clone());
        match (event.keystroke.key.as_str(), over) {
            ("space" | "enter", None) => {
                self.carried = true;
                self.drop = Some((id.to_owned(), id.to_owned()));
            }
            // A Tab puts the row down too, and then goes on.
            ("tab", Some(_)) => return self.land(list, id, window, cx),
            ("space" | "enter", Some(_)) => self.land(list, id, window, cx),
            ("escape", Some(_)) => self.put_back(cx),
            (key @ ("up" | "down"), Some(over)) => {
                let ids = self.movable(list);
                let at = ids.iter().position(|other| *other == over);
                let to = at.and_then(|at| {
                    if key == "up" {
                        at.checked_sub(1)
                    } else {
                        Some(at + 1)
                    }
                });
                if let Some(next) = to.and_then(|to| ids.get(to)) {
                    self.drop = Some((id.to_owned(), next.clone()));
                    self.scroll_to(id, false, cx);
                }
            }
            _ => return,
        }
        cx.stop_propagation();
        cx.notify();
    }

    pub(crate) fn holds_a_row(&self) -> bool {
        self.carried || self.drop.is_some()
    }

    /// Forgets the row that is on its way, because its list goes or freezes.
    pub(super) fn let_go(&mut self) {
        self.carried = false;
        self.drop = None;
    }

    /// Lets go of a row that the keyboard holds, and moves nothing.
    fn put_back(&mut self, cx: &mut Context<Self>) {
        if std::mem::take(&mut self.carried) {
            self.drop = None;
            cx.notify();
        }
    }

    /// Lets the keyboard move the row of this handle.
    pub(super) fn takes_keys(
        handle: Stateful<Div>,
        list: &str,
        id: &str,
        label: Word,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let (list, id) = (list.to_owned(), id.to_owned());
        handle
            .role(gpui::Role::Button)
            .aria_label(label)
            .tab_index(0)
            .focus_visible(|this| this.opacity(1.0).shadow(ui::focus_ring(cx)))
            .on_key_down(cx.listener(move |this, event, window, cx| {
                this.on_grip_key(&list, &id, event, window, cx);
            }))
            .on_mouse_down_out(cx.listener(|this, _, _, cx| this.put_back(cx)))
    }

    /// The grip of a row, as a 24px square.
    pub(super) fn grip(
        place: Place<'_>,
        label: impl Into<SharedString>,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let (list, id) = (place.section, place.entry);
        let handle = div()
            .id(SharedString::from(format!("grip-{id}")))
            .size(px(32.0))
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(ui::RADIUS_MD))
            .cursor_grab()
            .child(ui::quiet_icon("dots-six-vertical", cx));
        let handle = Self::takes_keys(handle, list, id, text::reorder(place.kind), cx);
        Self::drags(handle, list, id, label, cx)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_row_takes_the_place_that_it_is_over() {
        let ids = || ["a", "b", "c"].map(String::from).to_vec();
        assert_eq!(landed(ids(), "a", "c"), ["b", "c", "a"]);
        assert_eq!(landed(ids(), "c", "a"), ["c", "a", "b"]);
        assert_eq!(landed(ids(), "a", "gone"), ["a", "b", "c"]);
    }
}
