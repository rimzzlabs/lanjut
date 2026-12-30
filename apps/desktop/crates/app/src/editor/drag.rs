//! Rows that a person drags to another place. The row itself moves, and never
//! out of its list. The others make room at once, and the résumé changes when
//! the row lands.

use gpui::{
    Context, CursorStyle, Div, InteractiveElement, KeyDownEvent, MouseButton, ParentElement as _,
    Pixels, Point, SharedString, Stateful, StatefulInteractiveElement as _, Styled as _, Window,
    div, point, px,
};
use lanjut_core::sections;

use super::entries::Place;
use super::reorder::{self, RowView, Span};
use super::{Editor, EditorEvent};
use gpui_component::ActiveTheme as _;

use crate::copy::editor as text;
use crate::glow::glow;
use crate::grab::{self, End, Start};
use crate::moving::{self, Clock};
use crate::settle::Places;
use crate::ui;
use crate::word::Word;

/// The list of the sections, and the one of the tabs. Every other list has the
/// id of its section.
pub const SECTIONS: &str = "sections";
pub const TABS: &str = "tabs";

/// The height of a section that is on its way: it shows its head only.
const HEAD: f32 = super::content::ROW;

/// A row that the pointer holds.
pub(super) struct Pull {
    list: String,
    id: String,
    places: Places,
    /// Where the pointer took it, from the start of the list.
    from: Point<Pixels>,
    /// Where the pointer is in the window.
    at: Point<Pixels>,
    /// The places of the rows before the move, in their order.
    spots: Vec<(String, Span)>,
    clock: Clock,
    /// The part of the list that shows moves by itself at its ends.
    scrolled: f32,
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
    const fn is_moving(&self) -> bool {
        self.carried || self.pull.is_some()
    }

    /// The order to draw a list in while one of its rows is on its way.
    pub(crate) fn drawn_order(&self, ids: Vec<String>) -> Vec<String> {
        match &self.drop {
            Some((dragged, over)) if self.is_moving() => landed(ids, dragged, over),
            _ => ids,
        }
    }

    pub(super) fn is_dragged(&self, id: &str) -> bool {
        self.is_moving() && self.drop.as_ref().is_some_and(|(dragged, _)| dragged == id)
    }

    /// Lets a handle, or a whole row, start the move of a row.
    pub(super) fn drags(
        handle: Stateful<Div>,
        list: &str,
        id: &str,
        places: &Places,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let (list, id, places) = (list.to_owned(), id.to_owned(), places.clone());
        handle.on_mouse_down(
            MouseButton::Left,
            cx.listener(move |_, _, window, cx| {
                let (list, id, places) = (list.clone(), id.clone(), places.clone());
                let from = window.mouse_position();
                let starts = if list == TABS {
                    Start::Sideways(5.0)
                } else {
                    Start::Anywhere(8.0)
                };
                let (moves, ends) = (cx.entity(), cx.entity());
                let begun = std::cell::Cell::new(false);
                grab::start(
                    CursorStyle::ClosedHand,
                    starts,
                    move |at, _, cx| {
                        moves.update(cx, |this, cx| {
                            if !begun.replace(true) {
                                this.take(&list, &id, &places, from);
                            }
                            this.pull_to(at);
                            cx.notify();
                        });
                    },
                    move |how, window, cx| {
                        ends.update(cx, |this, cx| this.end_pull(how, window, cx));
                    },
                    window,
                    cx,
                );
            }),
        )
    }

    fn take(&mut self, list: &str, id: &str, places: &Places, from: Point<Pixels>) {
        let ids = if list == TABS {
            self.tabs.open.iter().map(|tab| tab.id.clone()).collect()
        } else {
            self.movable(list)
        };
        let mut spots: Vec<_> = places
            .spots()
            .into_iter()
            .filter(|spot| ids.iter().any(|id| *id == spot.key.as_ref()))
            .map(|spot| {
                let span = if list == TABS {
                    (spot.at.left(), spot.at.right())
                } else {
                    (spot.at.top(), spot.at.bottom())
                };
                (
                    spot.key.to_string(),
                    Span::new(span.0.into(), span.1.into()),
                )
            })
            .collect();
        spots.sort_by(|a, b| a.1.start.total_cmp(&b.1.start));
        if list == SECTIONS {
            reorder::fold(&mut spots, id, HEAD);
        }
        self.let_go();
        places.hold(id);
        self.drop = Some((id.to_owned(), id.to_owned()));
        self.pull = Some(Pull {
            list: list.to_owned(),
            id: id.to_owned(),
            places: places.clone(),
            from: places.inside(from),
            at: from,
            spots,
            clock: Clock::default(),
            scrolled: 0.0,
        });
    }

    fn pull_to(&mut self, at: Point<Pixels>) {
        if let Some(pull) = &mut self.pull {
            pull.at = at;
        }
        self.stay_under();
    }

    /// Brings the row to the pointer, as far as its list goes, and finds the
    /// place that it takes.
    fn stay_under(&mut self) {
        let Some(pull) = &self.pull else {
            return;
        };
        let Some((_, own)) = pull.spots.iter().find(|(id, _)| *id == pull.id) else {
            return;
        };
        let way = pull.places.inside(pull.at) - pull.from;
        let is_tab = pull.list == TABS;
        let by = if is_tab {
            let scroll = &self.tabs.scroll;
            let view = f32::from(scroll.bounds().size.width);
            let more = f32::from(scroll.max_offset().x);
            let row = RowView {
                view,
                row: view + if self.tabs.scrolls() { more } else { 0.0 },
                scrolled: -f32::from(scroll.offset().x),
            };
            let start = pull.places.inside(scroll.bounds().origin).x.into();
            reorder::keep_in_row(way.x.into(), *own, start, row)
        } else {
            reorder::keep_in_list(way.y.into(), *own, &pull.spots)
        };
        let is_free = by == f32::from(if is_tab { way.x } else { way.y });
        let now = Span::new(own.start + by, own.end + by);
        let over = reorder::under_drag(&pull.spots, &pull.id, now);
        pull.places.pull(
            if is_tab {
                point(px(by), px(0.0))
            } else {
                point(px(0.0), px(by))
            },
            is_free,
        );
        self.drop = over.map(|over| (pull.id.clone(), over));
    }

    /// The list goes on by itself while the pointer is at one of its ends. Each
    /// frame of a list calls it.
    pub(super) fn carry_on(&mut self, is_tabs: bool, window: &Window, cx: &Context<Self>) {
        let Some(pull) = &mut self.pull else {
            return;
        };
        if (pull.list == TABS) != is_tabs {
            return;
        }
        let gone = is_tabs && !self.tabs.open.iter().any(|tab| tab.id == pull.id);
        if gone {
            return self.let_go();
        }
        let passed = pull
            .clock
            .tick(cx.background_executor().now())
            .as_secs_f32();
        let (now, before) = (passed, std::mem::replace(&mut pull.scrolled, passed));
        let at = pull.at;
        let (scroll, zone, fast) = if is_tabs {
            (&self.tabs.scroll, 0.15, 400.0)
        } else {
            (&self.panel_scroll, 0.2, 900.0)
        };
        let view = scroll.bounds();
        let (at, start, end) = if is_tabs {
            (at.x, view.left(), view.right())
        } else {
            (at.y, view.top(), view.bottom())
        };
        let speed = reorder::pace(at.into(), Span::new(start.into(), end.into()), zone);
        if speed == 0.0 || (is_tabs && !self.tabs.scrolls()) {
            return self.stay_under();
        }
        let old = scroll.offset();
        let step = px(-speed * fast * (now - before));
        let most = scroll.max_offset();
        let next = if is_tabs {
            point((old.x + step).clamp(-most.x, px(0.0)), old.y)
        } else {
            point(old.x, (old.y + step).clamp(-most.y, px(0.0)))
        };
        let ends = if is_tabs {
            (old.x <= -most.x && speed > 0.0) || (old.x >= px(0.0) && speed < 0.0)
        } else {
            (old.y <= -most.y && speed > 0.0) || (old.y >= px(0.0) && speed < 0.0)
        };
        if !ends {
            scroll.set_offset(next);
            moving::ask_frame(window);
        }
        self.stay_under();
    }

    /// How far the pointer brought a row, for the smoke test.
    pub(crate) fn pulled(&self) -> Option<(f32, f32)> {
        let by = self.pull.as_ref()?.places.pulled()?;
        Some((by.x.into(), by.y.into()))
    }

    pub(crate) fn row_middle(&self, id: &str) -> Option<f32> {
        let lists = [&self.entry_places, &self.section_places];
        let mut middles = lists.into_iter().flatten().filter_map(|all| all.middle(id));
        Some(middles.next()?.y.into())
    }

    pub(crate) fn row_top(&self, id: &str) -> Option<f32> {
        let lists = [&self.entry_places, &self.section_places];
        let mut tops = lists.into_iter().flatten().filter_map(|all| all.seen(id));
        Some(tops.next()?.y.into())
    }

    pub(crate) fn pulled_id(&self) -> Option<String> {
        self.pull.as_ref().map(|pull| pull.id.clone())
    }

    fn end_pull(&mut self, how: End, window: &mut Window, cx: &mut Context<Self>) {
        let Some(pull) = self.pull.take() else {
            return;
        };
        pull.places.let_go();
        if how == End::Released {
            self.land(&pull.list, &pull.id, window, cx);
        } else {
            self.drop = None;
            cx.notify();
        }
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
        if let Some(pull) = self.pull.take() {
            pull.places.let_go();
        }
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
    pub(super) fn grip(place: Place<'_>, places: &Places, cx: &Context<Self>) -> Stateful<Div> {
        let (list, id) = (place.section, place.entry);
        let group = SharedString::from(format!("grip-{id}"));
        let handle = div()
            .id(group.clone())
            .group(group.clone())
            .child(glow("dots", cx.theme().foreground.opacity(0.1)).radius(ui::RADIUS_MD))
            .size(px(32.0))
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(ui::RADIUS_MD))
            .cursor_grab()
            .child(
                ui::plain_icon("dots-six-vertical-bold", cx)
                    .size(px(super::content::DOTS))
                    .opacity(0.6)
                    .group_hover(group.clone(), |this| this.opacity(1.0)),
            );
        let handle = Self::takes_keys(handle, list, id, text::reorder(place.kind), cx);
        Self::drags(handle, list, id, places, cx)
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
