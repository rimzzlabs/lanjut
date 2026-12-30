//! Gets the letters of a page ready before it shows. Windows draws each letter
//! from its outline once for each size, and a page in another font has hundreds
//! of new ones. All of them in one frame would hold the window, so they go into
//! a few frames, with no ink, while the page from before still shows.

use std::cell::Cell;
use std::collections::HashSet;
use std::sync::Arc;
use std::time::{Duration, Instant};

use gpui::{AsyncApp, IntoElement, Styled as _, canvas};
use lanjut_core::fonts::FaceId;
use lanjut_core::scene::{Mark, Scene};

use crate::{moving, page};

/// What a frame has for it, beside its usual work.
const SHARE: Duration = Duration::from_millis(3);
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
        })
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
    pub fn layer(self: &Arc<Self>, index: usize) -> impl IntoElement + use<> {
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
                let next = page::ready(scene, bounds, from, since + SHARE, window, cx);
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
        // With no page before it there is nothing to get ready behind.
        assert!(Warming::between(&[], &now).is_none());
    }
}
