//! Gets the letters of a page ready before it shows. Windows draws each letter
//! from its outline once for each size, and a page in another font has hundreds
//! of new ones. All of them in one frame would hold the window, so they go into
//! a few frames, with no ink, while the page from before still shows, or the
//! sheet that flies to the place of the page.

use std::cell::Cell;
use std::collections::HashSet;
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

use gpui::{AsyncApp, IntoElement, Styled as _, canvas};
use lanjut_core::fonts::FaceId;
use lanjut_core::scene::{Mark, Scene};

use crate::{moving, page};

/// What a frame has for it, beside its usual work.
const SHARE: Duration = Duration::from_millis(3);
/// The first frames of an opening résumé have much to do, and its sheet flies
/// for longer than the letters need.
const SHARE_ALONE: Duration = Duration::from_micros(1500);
/// A new page with fewer new letters than this shows at once, as after an edit.
const MANY: usize = 200;
/// A window that nobody sees draws no frames, so nobody waits longer.
const LONGEST: Duration = Duration::from_millis(120);

pub struct Warming {
    pages: Vec<Arc<Scene>>,
    /// The page and the mark that come next.
    next: Cell<(usize, usize)>,
    /// When this frame started with it.
    since: Cell<Option<Instant>>,
    is_alone: bool,
}

type Letters = HashSet<(FaceId, u16, u32)>;

fn letters(pages: &[Arc<Scene>]) -> Letters {
    let marks = pages.iter().flat_map(|page| &page.marks);
    let mut all = Letters::new();
    for mark in marks {
        if let Mark::Text {
            face, size, glyphs, ..
        } = mark
        {
            all.extend(glyphs.iter().map(|glyph| (*face, glyph.id, size.to_bits())));
        }
    }
    all
}

impl Warming {
    /// The letters of `next`, when the pages of `now` have few of them. Only
    /// the pages that have one before them can get ready behind it.
    pub fn between(now: &[Arc<Scene>], next: &[Arc<Scene>]) -> Option<Self> {
        let known = letters(now);
        let pages = &next[..now.len().min(next.len())];
        let new = letters(pages).difference(&known).count();
        (new > MANY).then(|| Self {
            pages: pages.to_vec(),
            next: Cell::default(),
            since: Cell::default(),
            is_alone: false,
        })
    }

    /// The letters of a page that nobody sees yet, because its sheet is still
    /// on the way to its place.
    pub fn alone(page: Arc<Scene>) -> Self {
        Self {
            pages: vec![page],
            next: Cell::default(),
            since: Cell::default(),
            is_alone: true,
        }
    }

    /// Whether the place of this page holds nothing but its letters now.
    pub fn stands_for(&self, index: usize) -> bool {
        self.is_alone && index < self.pages.len() && !self.is_ready()
    }

    pub const fn is_alone(&self) -> bool {
        self.is_alone
    }

    pub fn is_ready(&self) -> bool {
        self.next.get().0 >= self.pages.len()
    }

    /// Until all are ready, or nobody seems to look.
    pub async fn wait(&self, cx: &AsyncApp) {
        let start = Instant::now();
        while !self.is_ready() && start.elapsed() < LONGEST {
            let frame = Duration::from_millis(4);
            cx.background_executor().timer(frame).await;
        }
    }

    /// Goes into the page that shows now, and has its size.
    pub fn layer(self: &Rc<Self>, index: usize) -> impl IntoElement + use<> {
        let this = self.clone();
        canvas(
            |_, _, _| (),
            move |bounds, (), window, cx| {
                if index == 0 {
                    this.since.set(None);
                }
                let (at, from) = this.next.get();
                let Some(scene) = this.pages.get(index).filter(|_| at == index) else {
                    return;
                };
                let since = this.since.get().unwrap_or_else(Instant::now);
                this.since.set(Some(since));
                let share = if this.is_alone { SHARE_ALONE } else { SHARE };
                let next = page::ready(scene, bounds, from, since + share, window, cx);
                this.next
                    .set(next.map_or((index + 1, 0), |mark| (index, mark)));
                if !this.is_ready() {
                    moving::ask_frame(window);
                }
            },
        )
        .absolute()
        .inset_0()
    }
}

#[cfg(test)]
mod tests {
    use lanjut_core::layout::pages_on_screen;
    use lanjut_core::model::sample;
    use lanjut_core::templates::Template;

    use super::*;

    fn pages(template: &str, edit: bool) -> Vec<Arc<Scene>> {
        let mut resume = sample("en", "Sample");
        resume.template_id = template.into();
        if edit {
            resume.header.fields.set_plain("jobTitle", "Zookeeper");
        }
        let pages = pages_on_screen(&resume, Template::of(&resume));
        pages.into_iter().map(Arc::new).collect()
    }

    #[test]
    fn only_another_look_waits_for_its_letters() {
        let now = pages("awal", false);
        assert!(Warming::between(&now, &pages("awal", true)).is_none());
        assert!(Warming::between(&now, &pages("klasik", false)).is_some());
        let alone = Warming::alone(now[0].clone());
        assert!(alone.stands_for(0) && !alone.stands_for(1));
        alone.next.set((1, 0));
        assert!(!alone.stands_for(0), "a page that is ready does not show");
        // With no page before it there is nothing to get ready behind.
        assert!(Warming::between(&[], &now).is_none());
    }
}
