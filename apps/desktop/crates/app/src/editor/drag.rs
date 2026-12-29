//! Rows that a person drags to another place. The others make room at once,
//! and the résumé changes when the row lands.

use gpui::{
    AppContext as _, Context, Div, DragMoveEvent, InteractiveElement, IntoElement,
    ParentElement as _, Render, SharedString, Stateful, StatefulInteractiveElement as _,
    Styled as _, Window, div, px,
};
use gpui_component::ActiveTheme as _;
use lanjut_core::sections;

use super::{Editor, EditorEvent};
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
    /// The order to draw a list in while one of its rows is on its way.
    pub(super) fn drawn_order(&self, ids: Vec<String>, cx: &Context<Self>) -> Vec<String> {
        match &self.drop {
            Some((dragged, over)) if cx.has_active_drag() => landed(ids, dragged, over),
            _ => ids,
        }
    }

    pub(super) fn is_dragged(&self, id: &str, cx: &Context<Self>) -> bool {
        cx.has_active_drag() && self.drop.as_ref().is_some_and(|(dragged, _)| dragged == id)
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
            let Some((dragged, over)) = this.drop.take() else {
                return;
            };
            cx.notify();
            if dragged == over || dragged != row.id {
                return;
            }
            match row.list.as_str() {
                TABS => cx.emit(EditorEvent::Move(dragged, over)),
                SECTIONS => this.change(window, cx, |resume| {
                    sections::move_to(resume, &dragged, &over);
                }),
                section => this.change(window, cx, |resume| {
                    sections::move_entry(resume, section, &dragged, &over);
                }),
            }
        }))
    }

    /// The grip of a row, as a 24px square.
    pub(super) fn grip(
        list: &str,
        id: &str,
        label: impl Into<SharedString>,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let handle = div()
            .id(SharedString::from(format!("grip-{id}")))
            .size(px(32.0))
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .cursor_grab()
            .child(ui::quiet_icon("dots-six-vertical", cx));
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
