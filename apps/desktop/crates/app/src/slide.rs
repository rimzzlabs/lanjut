//! What comes over the page and goes again: a sheet from the right, and a
//! drawer from below. It turns around in the middle when the person changes
//! their mind, a drag pulls a drawer down, and what goes away takes no press
//! from the page behind it.

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Instant;

use gpui::{
    AnyElement, App, Bounds, ContentMask, Element, ElementId, GlobalElementId, InspectorElementId,
    IntoElement, LayoutId, Pixels, Window, px,
};

use crate::motion;
use crate::moving::Moving;

/// A drag shorter than this is a press.
const PRESS: f32 = 4.0;
/// A drawer that is pulled down by this share closes.
const PULLED: f32 = 0.3;
/// So does one that is thrown down faster than this, in pixels a second.
const THROWN: f32 = 700.0;

struct Pull {
    /// Where the pointer took it, and how far it was there then.
    from: f32,
    share: f32,
    moved: bool,
    last: (Instant, f32),
    speed: f32,
}

struct State {
    share: Moving,
    pull: Option<Pull>,
}

/// How far a sheet or a drawer is there. The clones are of one and the same.
#[derive(Clone)]
pub struct Slide(Rc<RefCell<State>>);

impl Default for Slide {
    fn default() -> Self {
        Self(Rc::new(RefCell::new(State {
            share: Moving::new(0.0, motion::PAPER, 0.001),
            pull: None,
        })))
    }
}

impl Slide {
    /// How far it is there in this frame, or nothing when it is away.
    /// `at_once`: something else than the person took it away or brought it.
    pub fn frame(&self, shows: bool, at_once: bool, window: &Window, cx: &App) -> Option<f32> {
        let state = &mut *self.0.borrow_mut();
        if !shows || at_once {
            state.pull = None;
        }
        if state.pull.as_ref().is_none_or(|pull| !pull.moved) {
            state.share.to(if shows { 1.0 } else { 0.0 });
        }
        if at_once {
            state.share.finish();
        }
        let share = state.share.frame(window, cx);
        (shows || !state.share.rests()).then_some(share)
    }

    /// It is away, and comes in again the next time.
    pub fn reset(&self) {
        let state = &mut *self.0.borrow_mut();
        state.share.to(0.0);
        state.share.finish();
        state.pull = None;
    }

    pub fn take(&self, y: f32, now: Instant) {
        let state = &mut *self.0.borrow_mut();
        state.pull = Some(Pull {
            from: y,
            share: state.share.value(),
            moved: false,
            last: (now, y),
            speed: 0.0,
        });
    }

    /// Whether the pointer moves it. `height` is that of the drawer.
    pub fn pull(&self, y: f32, height: f32, now: Instant) -> bool {
        let state = &mut *self.0.borrow_mut();
        let Some(pull) = &mut state.pull else {
            return false;
        };
        pull.moved |= (y - pull.from).abs() > PRESS;
        if !pull.moved {
            return false;
        }
        let (then, before) = pull.last;
        let passed = (now - then).as_secs_f32();
        if passed > 0.0 {
            // The last few moves count, and not one that came early.
            pull.speed = ((y - before) / passed).mul_add(0.5, pull.speed * 0.5);
            pull.last = (now, y);
        }
        let share = pull.share - (y - pull.from) / height.max(1.0);
        state.share.hold(share.clamp(0.0, 1.0));
        true
    }

    /// The pointer lets it go. Gives whether it closes, if it was pulled.
    pub fn let_go(&self, height: f32) -> Option<bool> {
        let state = &mut *self.0.borrow_mut();
        let pull = state.pull.take().filter(|pull| pull.moved)?;
        let closes =
            pull.speed > THROWN || (state.share.value() < 1.0 - PULLED && pull.speed > -THROWN);
        state.share.to(if closes { 0.0 } else { 1.0 });
        state.share.push(-pull.speed / height.max(1.0));
        Some(closes)
    }
}

/// Something that is still drawn and is gone for the pointer: a press goes to
/// what is behind it.
pub struct Ghost {
    child: AnyElement,
    gone: bool,
}

pub fn ghost(child: impl IntoElement, gone: bool) -> Ghost {
    Ghost {
        child: child.into_any_element(),
        gone,
    }
}

impl Element for Ghost {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        (self.child.request_layout(window, cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        (): &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        // A hitbox keeps the mask that it is made under. Nothing is in this one.
        let nothing = Bounds {
            origin: bounds.origin,
            size: gpui::size(px(0.0), px(0.0)),
        };
        let mask = self.gone.then_some(ContentMask { bounds: nothing });
        window.with_content_mask(mask, |window| self.child.prepaint(window, cx));
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        (): &mut (),
        (): &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.child.paint(window, cx);
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    fn open() -> Slide {
        let slide = Slide::default();
        {
            let state = &mut *slide.0.borrow_mut();
            state.share.to(1.0);
            state.share.finish();
        }
        slide
    }

    /// Pulls it down by `way` in `steps` moves, 16 ms apart.
    fn pull(slide: &Slide, way: f32, steps: u32) -> Option<bool> {
        let mut now = Instant::now();
        slide.take(100.0, now);
        for step in 1..=steps {
            now += Duration::from_millis(16);
            slide.pull(100.0 + way * step as f32 / steps as f32, 800.0, now);
        }
        slide.let_go(800.0)
    }

    #[test]
    fn a_press_does_not_move_a_drawer() {
        let slide = open();
        assert_eq!(pull(&slide, 3.0, 2), None);
        assert!((slide.0.borrow().share.value() - 1.0).abs() < f32::EPSILON);
    }

    #[test]
    fn a_short_slow_pull_goes_back_and_a_long_one_closes() {
        assert_eq!(pull(&open(), 100.0, 40), Some(false));
        assert_eq!(pull(&open(), 400.0, 80), Some(true));
        assert_eq!(pull(&open(), -300.0, 40), Some(false));
    }

    #[test]
    fn a_throw_closes_and_keeps_its_speed() {
        let slide = open();
        assert_eq!(pull(&slide, 120.0, 5), Some(true));
        let state = slide.0.borrow();
        assert!(state.share.target() == 0.0 && !state.share.rests());
    }
}
