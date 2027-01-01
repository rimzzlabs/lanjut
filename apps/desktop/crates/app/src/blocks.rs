//! The blocks of a page on their way: one that takes another place glides
//! there, a new one fades in, and one that goes fades out while the others
//! already move. Nothing here is laid out again. The pages have their final
//! places at once, so a click and a key never wait.

use std::collections::HashMap;
use std::ops::Range;
use std::sync::Arc;
use std::time::{Duration, Instant};

use gpui::{App, Div, ParentElement as _, SpringConfig, Styled as _, Window, div, px};
use gpui_component::ActiveTheme as _;
use lanjut_core::layout::{PAGE_HEIGHT, PAGE_WIDTH};
use lanjut_core::scene::{Piece, Scene};

use crate::moving::{Moving, ask_frame};
use crate::preview::{Drawn, SHEET_GAP};
use crate::{motion, page};

/// How far a block rises as it comes, and sinks as it goes.
const RISE: f32 = 8.0;
/// How fast a new block turns solid. It is much sooner than it lands: the
/// curve of the web is at half after 42 ms, and at nine tenths after 120 ms.
const SOLID: SpringConfig = SpringConfig::new(1296.0, 72.0, 1.0);
/// Two changes of the look in a shorter time are a drag, which the pages
/// follow at once.
const APART: Duration = Duration::from_millis(300);

/// What the next pages are to the ones before.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    /// Another document, or a value that a slider sets. They are just there.
    AtOnce,
    /// The same words in another look: the pages fade over.
    Look,
    Blocks,
}

impl Step {
    pub fn between(before: &Drawn, after: &Drawn) -> Self {
        let (old, new) = (&before.resume, &after.resume);
        let letter = |drawn: &Drawn| drawn.letter.as_ref().map(|letter| letter.id.clone());
        if before.pages.is_empty() || old.id != new.id || letter(before) != letter(after) {
            return Self::AtOnce;
        }
        if old.template_id != new.template_id
            || old.font != new.font
            || old.language != new.language
            || old.show_icons != new.show_icons
            || old.photo_align != new.photo_align
            || old.colors != new.colors
        {
            return Self::Look;
        }
        let sizes = |drawn: &Drawn| {
            let resume = &drawn.resume;
            [
                &resume.photo_size,
                &resume.photo_radius,
                &resume.section_spacing,
                &resume.letter_spacing,
                &resume.line_height,
                &resume.name_scale,
                &resume.title_scale,
                &resume.body_scale,
            ]
            .map(Clone::clone)
        };
        if sizes(before) == sizes(after) {
            Self::Blocks
        } else {
            Self::AtOnce
        }
    }
}

/// How far a block is from its place, and how much of it shows.
#[derive(Clone, Copy, Debug)]
struct Way {
    down: Moving,
    shown: Moving,
}

impl Way {
    const fn new(down: f32, shown: f32) -> Self {
        Self {
            down: Moving::new(down, motion::PAPER, 0.2),
            shown: Moving::new(shown, SOLID, 0.01),
        }
    }

    fn coming() -> Self {
        let mut way = Self::new(0.0, 0.0);
        way.shown.to(1.0);
        way
    }

    fn rests(&self) -> bool {
        self.down.rests() && self.shown.rests()
    }

    /// How much lower than its place it is drawn.
    fn now(&self) -> f32 {
        self.down.value() + RISE * (1.0 - self.shown.value())
    }

    fn step(&mut self, now: Instant) {
        self.down.step(now);
        self.shown.step(now);
    }
}

/// A block that its page does not have any more.
#[derive(Debug)]
struct Gone {
    scene: Arc<Scene>,
    piece: Piece,
    way: Way,
}

#[derive(Debug)]
struct Sheet {
    ways: HashMap<Arc<str>, Way>,
    gone: Vec<Gone>,
    shown: Moving,
}

impl Sheet {
    fn new(shown: f32) -> Self {
        let mut shown = Moving::new(shown, motion::PAPER, 0.01);
        shown.to(1.0);
        Self {
            ways: HashMap::new(),
            gone: Vec::new(),
            shown,
        }
    }

    fn rests(&self) -> bool {
        self.gone.is_empty() && self.shown.rests() && self.ways.is_empty()
    }

    fn go_to(&mut self, before: &Arc<Scene>, after: &Scene, live: Option<&str>) {
        let ids = |scene: &Scene| {
            let ids = scene.pieces.iter().map(|piece| piece.id.clone());
            ids.collect::<Vec<_>>()
        };
        // A text that only got longer moves what is under it with the caret.
        if ids(before) == ids(after) {
            return;
        }
        let mut old: HashMap<_, _> = before
            .pieces
            .iter()
            .map(|piece| (piece.id.clone(), piece))
            .collect();
        let mut ways = HashMap::new();
        for piece in &after.pieces {
            let known = self.ways.remove(&piece.id);
            let was = old.remove(&piece.id);
            if live == Some(&*piece.id) {
                continue;
            }
            let way = if let Some(was) = was {
                let mut way = known.unwrap_or_else(|| Way::new(0.0, 1.0));
                way.down.shift(was.top - piece.top);
                way
            } else if let Some(at) = self.gone.iter().position(|gone| gone.piece.id == piece.id) {
                // It was on its way out, and turns around.
                let gone = self.gone.swap_remove(at);
                let mut way = gone.way;
                way.down.shift(gone.piece.top - piece.top);
                way.down.to(0.0);
                way.shown = Moving::new(way.shown.value(), SOLID, 0.01);
                way.shown.to(1.0);
                way
            } else {
                Way::coming()
            };
            if !way.rests() {
                ways.insert(piece.id.clone(), way);
            }
        }
        for piece in before
            .pieces
            .iter()
            .filter(|piece| old.contains_key(&piece.id))
        {
            if live == Some(&*piece.id) {
                continue;
            }
            let mut way = self
                .ways
                .remove(&piece.id)
                .unwrap_or_else(|| Way::new(0.0, 1.0));
            // It stays where the eye sees it, and only sinks.
            way.down = Moving::new(way.down.value(), motion::PAPER, 0.2);
            // It goes faster than the others come, to be out of their way.
            way.shown = Moving::new(way.shown.value(), motion::PAGE, 0.01);
            way.shown.to(0.0);
            self.gone.push(Gone {
                scene: before.clone(),
                piece: piece.clone(),
                way,
            });
        }
        self.ways = ways;
    }

    fn step(&mut self, now: Instant) {
        self.shown.step(now);
        self.ways.retain(|_, way| {
            way.step(now);
            !way.rests()
        });
        self.gone.retain_mut(|gone| {
            gone.way.step(now);
            !gone.way.shown.rests()
        });
    }
}

/// A page that the document does not have any more.
#[derive(Debug)]
struct Left {
    scene: Arc<Scene>,
    shown: Moving,
}

#[derive(Debug, Default)]
pub struct Blocks {
    sheets: Vec<Sheet>,
    left: Vec<Left>,
    /// The pages in the look from before, and how much the new one shows.
    look: Option<(Vec<Arc<Scene>>, Moving)>,
    /// When the look changed last.
    looked: Option<Instant>,
    /// A person types on the page, and the caret must stay to be seen.
    typing: bool,
}

impl Blocks {
    pub fn go_to(&mut self, step: Step, before: &Drawn, after: &Drawn, now: Instant) {
        let is_drag = step == Step::Look
            && self
                .looked
                .replace(now)
                .is_some_and(|last| now - last < APART);
        if step == Step::AtOnce || is_drag {
            self.finish();
            return;
        }
        let (old, new) = (&before.pages, &after.pages);
        self.sheets.truncate(old.len().min(new.len()));
        while self.sheets.len() < old.len().min(new.len()) {
            self.sheets.push(Sheet::new(1.0));
        }
        if step == Step::Look {
            for sheet in &mut self.sheets {
                (sheet.ways, sheet.gone) = (HashMap::new(), Vec::new());
            }
            let mut shown = Moving::new(0.0, motion::PAGE, 0.01);
            shown.to(1.0);
            self.look = Some((old.clone(), shown));
        } else {
            let live = live(after);
            self.typing = live.is_some();
            for (sheet, (old, new)) in self.sheets.iter_mut().zip(old.iter().zip(new)) {
                sheet.go_to(old, new, live.as_deref());
            }
        }
        // A page that comes back goes on from the share that still shows.
        let mut back = std::mem::take(&mut self.left).into_iter();
        for _ in old.len()..new.len() {
            let shown = back.next().map_or(0.0, |left| left.shown.value());
            self.sheets.push(Sheet::new(shown));
        }
        self.left = old
            .iter()
            .skip(new.len())
            .map(|scene| {
                let mut shown = Moving::new(1.0, motion::PAPER, 0.01);
                shown.to(0.0);
                Left {
                    scene: scene.clone(),
                    shown,
                }
            })
            .chain(back)
            .collect();
    }

    fn finish(&mut self) {
        self.sheets.clear();
        self.left.clear();
        self.look = None;
    }

    pub fn rests(&self) -> bool {
        self.left.is_empty() && self.look.is_none() && self.sheets.iter().all(Sheet::rests)
    }

    /// Whether the block that a person types in is at its place.
    pub fn typed_block_stands(&self, drawn: &Drawn) -> bool {
        live(drawn).is_none_or(|id| {
            let mut sheets = self.sheets.iter();
            !sheets.any(|sheet| sheet.ways.contains_key(&id))
        })
    }

    /// Goes on by a frame. It gives how much of what lies over the pages
    /// shows, because that is already at the final places.
    pub fn frame(&mut self, window: &Window, cx: &App) -> f32 {
        if self.rests() {
            return 1.0;
        }
        if cx.reduce_motion() {
            self.finish();
            return 1.0;
        }
        self.step(cx.background_executor().now());
        if !self.rests() {
            ask_frame(window);
        }
        if self.typing {
            return 1.0;
        }
        let ways = self.sheets.iter().flat_map(|sheet| sheet.ways.values());
        let far = ways.map(|way| way.now().abs()).fold(0.0, f32::max);
        1.0 - (far / RISE).min(1.0)
    }

    fn step(&mut self, now: Instant) {
        self.sheets.iter_mut().for_each(|sheet| sheet.step(now));
        self.left.retain_mut(|left| {
            left.shown.step(now);
            !left.shown.rests()
        });
        self.look.take_if(|(_, shown)| {
            shown.step(now);
            shown.rests()
        });
    }

    /// How much of a page shows.
    pub fn shown(&self, index: usize) -> f32 {
        self.sheets
            .get(index)
            .map_or(1.0, |sheet| sheet.shown.value())
    }

    /// The page while something on it moves.
    pub fn page(&self, index: usize, scene: &Arc<Scene>, cx: &App) -> Option<Div> {
        if let Some((old, shown)) = &self.look {
            let old = old.get(index)?;
            let part = |scene: &Arc<Scene>, shown: f32| {
                let all = vec![(0..scene.marks.len(), 0.0)];
                page::moved(scene.clone(), all, cx).opacity(shown)
            };
            let shown = shown.value();
            let page = page::blank(cx).child(part(old, 1.0 - shown));
            return Some(page.child(part(scene, shown)));
        }
        let sheet = self.sheets.get(index)?;
        if sheet.ways.is_empty() && sheet.gone.is_empty() {
            return None;
        }
        let one = |scene: &Arc<Scene>, piece: &Piece, way: &Way| {
            page::moved(scene.clone(), vec![(piece.marks.clone(), way.now())], cx)
                .opacity(way.shown.value())
        };
        let gone = sheet
            .gone
            .iter()
            .map(|gone| one(&gone.scene, &gone.piece, &gone.way));
        let mut solid: Vec<(Range<usize>, f32)> = Vec::new();
        let mut faint = Vec::new();
        for piece in &scene.pieces {
            match sheet.ways.get(&piece.id) {
                Some(way) if way.shown.value() < 1.0 => faint.push(one(scene, piece, way)),
                way => solid.push((piece.marks.clone(), way.map_or(0.0, Way::now))),
            }
        }
        Some(
            page::blank(cx)
                .children(gone)
                .child(page::moved(scene.clone(), solid, cx))
                .children(faint),
        )
    }

    /// The pages that go. They give their room back as they fade, so what a
    /// person looks at does not jump at the end.
    pub fn leaving(&self, width: f32, cx: &App) -> impl Iterator<Item = Div> {
        let height = width * PAGE_HEIGHT / PAGE_WIDTH;
        self.left.iter().map(move |left| {
            let shown = left.shown.value();
            let paper = div()
                .absolute()
                .top_0()
                .left_0()
                .w_full()
                .rounded(px(4.0))
                .overflow_hidden()
                .border_1()
                .border_color(cx.theme().border)
                .child(page::page(left.scene.clone(), cx));
            // The gap of the column stands above it. It goes too.
            div()
                .relative()
                .w_full()
                .max_w(px(PAGE_WIDTH))
                .mx_auto()
                .mt(px(-SHEET_GAP * (1.0 - shown)))
                .h(px(height * shown))
                .opacity(shown)
                .child(paper)
        })
    }
}

/// The block of the text that the person types in.
fn live(drawn: &Drawn) -> Option<Arc<str>> {
    let (address, _) = drawn.open.as_ref()?;
    let text = drawn.texts.iter().find(|text| text.address == *address)?;
    let middle = text.spot.y + text.spot.height / 2.0;
    let mut pieces = drawn.pages.get(text.page)?.pieces.iter();
    let piece = pieces.find(|piece| (piece.top..piece.bottom).contains(&middle))?;
    Some(piece.id.clone())
}

#[cfg(test)]
mod tests {
    use std::rc::Rc;

    use lanjut_core::edit;
    use lanjut_core::layout::pages_on_screen;
    use lanjut_core::model::Resume;
    use lanjut_core::sections::Order;
    use lanjut_core::templates::Template;

    use super::*;

    const FRAME: Duration = Duration::from_millis(16);

    fn drawn(resume: &Resume) -> Drawn {
        let pages = pages_on_screen(resume, Template::of(resume));
        Drawn {
            printed: pages.len(),
            pages: pages.into_iter().map(Arc::new).collect(),
            resume: Arc::new(resume.clone()),
            letter: None,
            texts: Rc::default(),
            open: None,
        }
    }

    fn sample() -> Resume {
        lanjut_core::model::sample("en", "Sample")
    }

    /// Where the eye sees each block, and how much of it.
    fn seen(blocks: &Blocks, drawn: &Drawn) -> HashMap<(usize, Arc<str>), (f32, f32)> {
        let mut seen = HashMap::new();
        for (index, page) in drawn.pages.iter().enumerate() {
            let sheet = blocks.sheets.get(index);
            for piece in &page.pieces {
                let way = sheet.and_then(|sheet| sheet.ways.get(&piece.id));
                let place = way.map_or((0.0, 1.0), |way| (way.now(), way.shown.value()));
                seen.insert((index, piece.id.clone()), (piece.top + place.0, place.1));
            }
            for gone in sheet.map_or(&[][..], |sheet| &sheet.gone[..]) {
                let place = (gone.piece.top + gone.way.now(), gone.way.shown.value());
                seen.insert((index, gone.piece.id.clone()), place);
            }
        }
        seen
    }

    fn go(blocks: &mut Blocks, before: &Drawn, after: &Drawn, now: Instant) -> Step {
        let step = Step::between(before, after);
        blocks.go_to(step, before, after, now);
        step
    }

    fn assert_same_sight(
        before: &HashMap<(usize, Arc<str>), (f32, f32)>,
        after: &HashMap<(usize, Arc<str>), (f32, f32)>,
    ) {
        for (key, (top, shown)) in before {
            let now = after.get(key).copied().unwrap_or((*top, 0.0));
            assert!((now.0 - top).abs() < 0.01, "{key:?}: {top} to {}", now.0);
            assert!(
                (now.1 - shown).abs() < 0.01,
                "{key:?}: {shown} to {}",
                now.1
            );
        }
        for (key, (_, shown)) in after {
            assert!(
                before.contains_key(key) || *shown == 0.0,
                "{key:?} is there at once"
            );
        }
    }

    #[test]
    fn a_new_order_starts_where_the_blocks_are() {
        let mut resume = sample();
        let first = drawn(&resume);
        Order::SkillsFirst.apply(&mut resume);
        let second = drawn(&resume);
        let mut blocks = Blocks::default();
        let before = seen(&blocks, &first);
        let start = Instant::now();
        assert_eq!(go(&mut blocks, &first, &second, start), Step::Blocks);
        assert!(!blocks.rests());
        assert_same_sight(&before, &seen(&blocks, &second));

        // It turns around in the middle.
        for frame in 0..6 {
            blocks.step(start + FRAME * frame);
        }
        let middle = seen(&blocks, &second);
        go(&mut blocks, &second, &first, start + FRAME * 6);
        assert_same_sight(&middle, &seen(&blocks, &first));
        for frame in 6..80 {
            blocks.step(start + FRAME * frame);
        }
        assert!(blocks.rests());
        assert_eq!(seen(&blocks, &first), before);
    }

    #[test]
    fn a_block_that_comes_back_turns_around() {
        let mut resume = sample();
        let first = drawn(&resume);
        let skills = resume
            .sections
            .iter()
            .find(|section| section.type_id == "skills");
        let id = skills.unwrap().id.clone();
        edit::set_hidden(&mut resume, &id, true);
        let second = drawn(&resume);
        let mut blocks = Blocks::default();
        let start = Instant::now();
        go(&mut blocks, &first, &second, start);
        for frame in 0..5 {
            blocks.step(start + FRAME * frame);
        }
        let middle = seen(&blocks, &second);
        assert!(middle.values().any(|(_, shown)| (0.1..0.9).contains(shown)));
        go(&mut blocks, &second, &first, start + FRAME * 5);
        assert_same_sight(&middle, &seen(&blocks, &first));
    }

    #[test]
    fn words_and_sizes_move_nothing() {
        let mut resume = sample();
        let first = drawn(&resume);
        let work = resume
            .sections
            .iter()
            .find(|section| section.type_id == "experience");
        let (section, entry) = {
            let work = work.unwrap();
            (work.id.clone(), work.entries[0].id.clone())
        };
        edit::set_plain(&mut resume, (&section, &entry), "title", "Another title");
        let mut blocks = Blocks::default();
        let now = Instant::now();
        assert_eq!(go(&mut blocks, &first, &drawn(&resume), now), Step::Blocks);
        assert!(blocks.rests());
        resume.section_spacing = Some(30.into());
        assert_eq!(go(&mut blocks, &first, &drawn(&resume), now), Step::AtOnce);
        assert!(blocks.rests());
    }

    #[test]
    fn a_look_fades_over_and_a_drag_of_it_does_not() {
        let mut resume = sample();
        let looks: Vec<_> = ["ketat", "klasik", "awal"]
            .into_iter()
            .map(|id| {
                resume.template_id = id.into();
                drawn(&resume)
            })
            .collect();
        let mut blocks = Blocks::default();
        let start = Instant::now();
        assert_eq!(go(&mut blocks, &looks[0], &looks[1], start), Step::Look);
        assert!(!blocks.rests());
        go(&mut blocks, &looks[1], &looks[2], start + FRAME);
        assert!(blocks.rests());
        go(&mut blocks, &looks[2], &looks[0], start + APART * 3);
        assert!(!blocks.rests());
    }

    #[test]
    fn a_page_fades_out_and_comes_back() {
        let mut resume = sample();
        let first = drawn(&resume);
        resume.sections.truncate(1);
        let short = drawn(&resume);
        assert!(first.pages.len() > short.pages.len());
        let mut blocks = Blocks::default();
        let start = Instant::now();
        go(&mut blocks, &first, &short, start);
        for frame in 0..5 {
            blocks.step(start + FRAME * frame);
        }
        let share = blocks.left[0].shown.value();
        assert!((0.1..0.9).contains(&share));
        go(&mut blocks, &short, &first, start + FRAME * 5);
        assert!(blocks.left.is_empty());
        assert!((blocks.shown(short.pages.len()) - share).abs() < 0.01);
    }
}
