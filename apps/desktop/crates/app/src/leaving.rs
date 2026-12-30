//! A card whose content is deleted. It stays until the question or the sheet
//! over it is away, then it fades, and the others take its place.

use gpui::{Context, Div, ParentElement as _, SharedString, Styled as _, Window, div};

use crate::library::LibraryView;
use crate::motion;
use crate::moving::ask_frame;
use crate::slide::ghost;

#[derive(Clone)]
pub struct Leaving<T> {
    pub item: T,
    pub at: usize,
    pub goes: bool,
}

impl<T: Clone> Leaving<T> {
    pub const fn new(item: T, at: usize) -> Self {
        Self {
            item,
            at,
            goes: false,
        }
    }

    /// Puts it back between the others, and gives how much of it still shows.
    /// Nothing means that it is away.
    pub fn join<V>(
        &self,
        id: &str,
        found: &mut Vec<T>,
        window: &mut Window,
        cx: &mut Context<V>,
    ) -> Option<f32> {
        let key = SharedString::from(format!("leaving-{id}"));
        let share = motion::fade(key, !self.goes, motion::ASK_OUT, window, cx);
        if share <= 0.0 {
            // What comes in its place needs one more frame.
            ask_frame(window);
            return None;
        }
        found.insert(self.at.min(found.len()), self.item.clone());
        Some(share)
    }
}

/// A card that goes takes no press any more.
pub fn fades(item: Div, share: Option<f32>) -> Div {
    match share {
        Some(share) => div().opacity(share).child(ghost(item, true)),
        None => item,
    }
}

impl LibraryView {
    /// Lets the card go as soon as what is over it is away.
    pub(crate) fn let_go(cx: &mut Context<Self>, go: impl FnOnce(&mut Self) + 'static) {
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(motion::ASK_OUT).await;
            this.update(cx, |this, cx| {
                go(this);
                cx.notify();
            })
        })
        .detach();
    }
}
