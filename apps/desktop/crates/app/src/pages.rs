//! The page that shows, and how one page gives way to another.

use gpui::{
    AnyElement, Context, IntoElement as _, ParentElement as _, StyleRefinement, Styled as _,
    Window, div,
};

use crate::flight::{self, Place, Way};
use crate::passage::From;
use crate::workspace::{Page, Workspace};
use crate::{splash, theme};

impl Page {
    /// Its place in the sidebar, from the top.
    const fn row(self) -> u8 {
        match self {
            Self::Library | Self::Editor => 0,
            Self::Templates => 1,
            Self::Tracker => 2,
            Self::Feedback => 3,
        }
    }

    /// Where this page comes from when it follows another one. An open résumé
    /// lies deeper than the pages of the sidebar.
    fn after(self, old: Self) -> From {
        match (old, self) {
            (_, Self::Editor) => From::Right,
            (Self::Editor, _) => From::Left,
            _ if self.row() > old.row() => From::Below,
            _ => From::Above,
        }
    }
}

impl Workspace {
    /// The pages of this frame: the one that shows, and while they change the
    /// one that goes.
    pub(crate) fn pages(
        &mut self,
        room: f32,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        if let Some(old) = self.passage.now().filter(|old| *old != self.page) {
            let flies = self.fly_card(old, window, cx);
            let side = if flies {
                From::Nowhere
            } else {
                self.page.after(old)
            };
            self.passage.go(self.page, side);
        }
        flight::step(window, cx);
        let shown = self.passage.frame(window, cx);
        let still = shown.len() == 1;
        let pages: Vec<_> = shown
            .iter()
            .map(|shown| {
                if shown.key == Page::Editor
                    && let Some(editor) = &self.editor
                {
                    editor.update(cx, |editor, _| editor.arrive(shown.share));
                }
                let page = self.page_of(shown.key, room, still, cx);
                shown.place(page, window, cx)
            })
            .collect();
        div()
            .relative()
            .flex_1()
            .min_h_0()
            .w_full()
            .overflow_hidden()
            .children(pages)
            .into_any_element()
    }

    /// The page of a résumé goes from its card to the desk, or back into it.
    fn fly_card(&mut self, old: Page, window: &Window, cx: &mut Context<Self>) -> bool {
        let newborn = self.newborn.take();
        let to_desk = match (old, self.page) {
            (Page::Library, Page::Editor) => true,
            (_, Page::Editor) if newborn.is_some() => true,
            (Page::Editor, Page::Library) => false,
            _ => return false,
        };
        let Some(editor) = self.editor.clone() else {
            return false;
        };
        // A card shows the résumé, so a letter never flies from it or to it.
        if editor.read(cx).shows_letter() {
            return false;
        }
        let id = editor.read(cx).resume().id.clone();
        let home = Place::Card(id.clone());
        let preview = editor.read(cx).preview().clone();
        let pages = preview.read(cx).drawn().pages.clone();
        if to_desk {
            if flight::turn(&home, true, cx) {
                return true;
            }
            let newborn = newborn.filter(|(new, _)| *new == id);
            let known = || self.library.read(cx).first_page(&id);
            let Some(card) = newborn.map(|(_, page)| page).or_else(known) else {
                return false;
            };
            preview.update(cx, |preview, cx| {
                preview.lend_page(card.clone(), cx);
                preview.scroll_to_top();
            });
            let first = preview.read(cx).drawn().pages.first().cloned();
            let way = Way {
                home: (home, card.clone()),
                desk: (Place::Desk(0), first.unwrap_or(card)),
            };
            return flight::fly(way, true, window, cx);
        }
        if let Some(first) = pages.first() {
            self.library
                .update(cx, |library, _| library.lend_page(&id, first.clone()));
        }
        if !self.library.read(cx).reveal(&id, window, cx) {
            return false;
        }
        if flight::turn(&home, false, cx) {
            return true;
        }
        let page = |place: &Place| match place {
            Place::Desk(page) => Some(*page),
            _ => None,
        };
        let seen = flight::most_seen(page, cx)
            .and_then(|page| Some((Place::Desk(page), pages.get(page)?.clone())));
        let card = self.library.read(cx).first_page(&id);
        let (Some(desk), Some(card)) = (seen, card) else {
            return false;
        };
        let home = (home, card);
        flight::fly(Way { home, desk }, false, window, cx)
    }

    fn page_of(&self, page: Page, room: f32, still: bool, cx: &mut Context<Self>) -> AnyElement {
        let whole = div().size_full();
        match page {
            Page::Editor if self.editor.is_some() => whole.children(self.editor.clone()),
            Page::Templates if self.templates.is_some() => {
                self.update_templates(cx, |view, _| view.set_room(room));
                whole.children(self.templates.clone())
            }
            Page::Tracker if self.tracker.is_some() => {
                if let Some(view) = &self.tracker {
                    view.update(cx, |view, _| view.set_room(room));
                }
                whole.children(self.tracker.clone())
            }
            Page::Feedback => whole.children(self.feedback.clone()),
            _ => {
                self.library.update(cx, |library, _| library.set_room(room));
                // While it is still, nothing in it is drawn again.
                let changes =
                    flight::is_busy(cx) || theme::is_turning(cx) || splash::is_arriving(cx);
                if still && !changes {
                    let size = StyleRefinement::default().size_full();
                    whole.child(self.library.clone().cached(size))
                } else {
                    whole.child(self.library.clone())
                }
            }
        }
        .into_any_element()
    }
}
