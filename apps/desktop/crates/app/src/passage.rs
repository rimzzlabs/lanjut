//! One page takes the place of another. The old one goes and the new one comes
//! at the same time, each a little way along, and a change in the middle turns
//! them around from where they are. The page that is asked for is on top and
//! hears the mouse and the keys from its first frame.

use gpui::{
    AnyElement, App, Div, InteractiveElement as _, IntoElement as _, ParentElement as _,
    Styled as _, Window, div, prelude::FluentBuilder as _, px,
};

use crate::motion;
use crate::moving::Moving;

/// How far a page travels as it comes and goes.
const WAY: f32 = 16.0;
/// A page shows only from here on, so that two texts never lie on each other.
const HIDDEN: f32 = 0.35;

/// How visible a page is that is so far in.
pub fn opacity_of(share: f32) -> f32 {
    ((share - HIDDEN) / (1.0 - HIDDEN)).clamp(0.0, 1.0)
}

/// Where a page comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum From {
    Below,
    Above,
    Right,
    Left,
    /// It stays in its place, because something else carries the eye.
    Nowhere,
}

impl From {
    const fn back(self) -> Self {
        match self {
            Self::Below => Self::Above,
            Self::Above => Self::Below,
            Self::Right => Self::Left,
            Self::Left => Self::Right,
            Self::Nowhere => Self::Nowhere,
        }
    }
}

#[derive(Debug)]
struct Layer<K> {
    key: K,
    shown: Moving,
    side: From,
}

#[derive(Debug)]
pub struct Passage<K> {
    /// The page that is asked for is the last one.
    layers: Vec<Layer<K>>,
}

/// How a page shows in this frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shown<K> {
    pub key: K,
    /// How far it is there, from 0 to 1.
    pub share: f32,
    side: From,
    pub on_top: bool,
}

impl<K: Copy + PartialEq> Passage<K> {
    pub fn new(key: K) -> Self {
        let shown = Moving::new(1.0, motion::PAGE, 0.002);
        let side = From::Nowhere;
        Self {
            layers: vec![Layer { key, shown, side }],
        }
    }

    pub fn now(&self) -> Option<K> {
        self.layers.last().map(|layer| layer.key)
    }

    /// Goes to `key`, unless it is the page that is asked for already.
    pub fn go(&mut self, key: K, side: From) {
        if self.now() == Some(key) {
            return;
        }
        if let Some(old) = self.layers.last_mut() {
            // A page that is still on its way goes back where it came from.
            if old.shown.rests() || side == From::Nowhere {
                old.side = side.back();
            }
            old.shown.to(0.0);
        }
        let known = self.layers.iter().position(|layer| layer.key == key);
        let mut layer = known.map_or_else(
            || Layer {
                key,
                shown: Moving::new(0.0, motion::PAGE, 0.002),
                side,
            },
            |at| self.layers.remove(at),
        );
        layer.shown.to(1.0);
        self.layers.push(layer);
    }

    /// The pages of this frame, the one that is asked for last.
    pub fn frame(&mut self, window: &Window, cx: &App) -> Vec<Shown<K>> {
        for layer in &mut self.layers {
            layer.shown.frame(window, cx);
        }
        self.shown()
    }

    fn shown(&mut self) -> Vec<Shown<K>> {
        self.layers
            .retain(|layer| layer.shown.target() > 0.0 || !layer.shown.rests());
        let last = self.layers.len().saturating_sub(1);
        let shown = self.layers.iter().enumerate().map(|(index, layer)| Shown {
            key: layer.key,
            share: layer.shown.value(),
            side: layer.side,
            on_top: index == last,
        });
        shown.collect()
    }
}

impl<K> Shown<K> {
    pub fn opacity(&self) -> f32 {
        opacity_of(self.share)
    }

    /// The page in its place of this frame. It fills its parent, which must be
    /// `relative`.
    pub fn place(&self, page: AnyElement, window: &Window, cx: &App) -> AnyElement {
        let scale = window.scale_factor();
        let off = motion::distance(WAY, self.share, cx);
        // On whole pixels of the screen, so that the text stays sharp.
        let off = px((off * scale).round() / scale);
        let (left, top) = match self.side {
            From::Below => (px(0.0), off),
            From::Above => (px(0.0), -off),
            From::Right => (off, px(0.0)),
            From::Left => (-off, px(0.0)),
            From::Nowhere => (px(0.0), px(0.0)),
        };
        let opacity = self.opacity();
        let frame: Div = div().absolute().left(left).top(top).size_full();
        frame
            .when(opacity < 1.0, |this| this.opacity(opacity))
            .when(self.on_top && self.share < 1.0, |this| this.occlude())
            .child(page)
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use super::*;

    fn run(passage: &mut Passage<u8>, at: &mut Instant, frames: u32) -> Vec<Shown<u8>> {
        for _ in 0..frames {
            *at += Duration::from_millis(16);
            for layer in &mut passage.layers {
                layer.shown.step(*at);
            }
        }
        passage.shown()
    }

    #[test]
    fn the_old_page_goes_as_the_new_one_comes() {
        let mut passage = Passage::new(1);
        let mut at = Instant::now();
        passage.go(2, From::Below);
        run(&mut passage, &mut at, 1);
        let middle = run(&mut passage, &mut at, 5);
        assert_eq!(
            middle.iter().map(|page| page.key).collect::<Vec<_>>(),
            [1, 2]
        );
        assert_eq!((middle[0].side, middle[1].side), (From::Above, From::Below));
        assert!(middle[1].on_top && !middle[0].on_top);
        // The two never show strongly at the same time.
        assert!(middle[0].opacity() + middle[1].opacity() <= 1.0);
        let end = run(&mut passage, &mut at, 60);
        assert_eq!(end.len(), 1);
        assert!((end[0].opacity() - 1.0).abs() < f32::EPSILON);
    }

    #[test]
    fn a_way_back_starts_where_the_pages_are() {
        let mut passage = Passage::new(1);
        let mut at = Instant::now();
        passage.go(2, From::Below);
        run(&mut passage, &mut at, 1);
        let before = run(&mut passage, &mut at, 6);
        passage.go(1, From::Above);
        let after = passage.shown();
        assert_eq!(
            after.iter().map(|page| page.key).collect::<Vec<_>>(),
            [2, 1]
        );
        assert!((after[0].share - before[1].share).abs() < f32::EPSILON);
        // It goes back where it came from.
        assert_eq!(after[0].side, From::Below);
        assert_eq!(run(&mut passage, &mut at, 60).len(), 1);
    }

    #[test]
    fn a_third_page_does_not_wait_for_the_second() {
        let mut passage = Passage::new(1);
        let mut at = Instant::now();
        passage.go(2, From::Below);
        run(&mut passage, &mut at, 4);
        passage.go(3, From::Below);
        let shown = run(&mut passage, &mut at, 2);
        assert_eq!(shown.last().map(|page| page.key), Some(3));
        assert_eq!(run(&mut passage, &mut at, 60).len(), 1);
    }
}
