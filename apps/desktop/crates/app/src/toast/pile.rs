//! The toasts that are there: their order, how long each one stays, and the
//! place that each one goes to. The numbers and rules are those of `sonner`,
//! which the web app uses. Nothing here draws.

use std::any::TypeId;
use std::time::{Duration, Instant};

use gpui::SpringConfig;

use crate::motion::{ENTRANCE, PAPER};
use crate::moving::Moving;

pub const WIDTH: f32 = 356.0;
/// Between two toasts that are spread out. In a pile, each one looks out over
/// the one before it by as much.
pub const GAP: f32 = 14.0;
/// So many show at once. The others wait behind them, and their time runs.
const SEEN: usize = 3;
/// Each one in the pile is smaller than the one before it by this share.
const SMALLER: f32 = 0.05;
/// How long a toast stays when nothing else is said.
pub const LASTS: Duration = Duration::from_secs(4);
/// A swipe as long as this takes a toast away.
const FAR: f32 = 45.0;
/// So does one that is faster than this, in pixels a second.
const FAST: f32 = 110.0;
/// A pointer that moved less than this only pressed.
const PRESS: f32 = 4.0;

/// The time that a toast has left. It stands still under the pointer.
#[derive(Clone, Copy, Debug)]
pub struct Life {
    left: Option<Duration>,
    since: Option<Instant>,
}

impl Life {
    const fn new(lasts: Option<Duration>) -> Self {
        Self {
            left: lasts,
            since: None,
        }
    }

    fn run(&mut self, runs: bool, now: Instant) {
        match self.since {
            None if runs => self.since = Some(now),
            Some(since) if !runs => {
                let passed = now.saturating_duration_since(since);
                self.left = self.left.map(|left| left.saturating_sub(passed));
                self.since = None;
            }
            _ => {}
        }
    }

    fn end(&self) -> Option<Instant> {
        Some(self.since? + self.left?)
    }
}

/// Where a toast is, and where it goes.
#[derive(Clone, Debug)]
pub struct Way {
    placed: bool,
    /// From 0, below its place, to 1.
    rise: Moving,
    pub shown: Moving,
    /// How far up it stands.
    up: Moving,
    pub tall: Moving,
    pub size: Moving,
    /// How visible its content is. In the pile only the ground shows.
    pub words: Moving,
    pub x: Moving,
    y: Moving,
}

impl Way {
    fn new() -> Self {
        let far = |spring: SpringConfig| Moving::new(0.0, spring, 0.1);
        let share = |value: f32, spring: SpringConfig| Moving::new(value, spring, 0.002);
        Self {
            placed: false,
            rise: share(0.0, ENTRANCE),
            shown: share(0.0, PAPER),
            up: far(PAPER),
            tall: far(PAPER),
            size: share(1.0, PAPER),
            words: share(1.0, PAPER),
            x: far(PAPER),
            y: far(PAPER),
        }
    }

    const fn travels(&mut self) -> [&mut Moving; 6] {
        [
            &mut self.rise,
            &mut self.up,
            &mut self.tall,
            &mut self.size,
            &mut self.x,
            &mut self.y,
        ]
    }

    /// The pointer holds it so far from its place.
    pub const fn pull(&mut self, x: f32, y: f32) {
        self.x.hold(x);
        self.x.to(x);
        self.y.hold(y);
        self.y.to(y);
    }

    /// Moves it on, and gives whether it still moves.
    fn step(&mut self, now: Instant) -> bool {
        self.shown.step(now);
        self.words.step(now);
        let mut moves = !self.shown.rests() || !self.words.rests();
        for part in self.travels() {
            part.step(now);
            moves |= !part.rests();
        }
        moves
    }
}

pub struct Card<N> {
    /// It is its own, also when another toast had the same name.
    pub key: u64,
    name: Option<TypeId>,
    pub note: N,
    pub life: Life,
    pub born: Instant,
    pub leaves: bool,
    /// The height that its content needs, once it was drawn.
    pub height: Option<f32>,
    pub way: Way,
}

impl<N> Card<N> {
    /// How far its lower edge is over the lowest place, without its size.
    pub fn over_floor(&self) -> f32 {
        let below = (1.0 - self.way.rise.value()) * self.height.unwrap_or_default();
        self.way.up.value() - below - self.way.y.value()
    }

    /// Whether it shows its content, or would after the motion.
    pub fn is_open(&self) -> bool {
        !self.leaves && self.way.words.target() > 0.0 && self.way.shown.target() > 0.0
    }
}

/// How the pointer pulls a toast: only to one side, and freely only to the
/// edges that are near.
pub fn pulled(x: f32, y: f32) -> (f32, f32) {
    let held = |way: f32| {
        if way > 0.0 {
            return way;
        }
        let less = way / (1.5 + way.abs() / 20.0);
        if less.abs() < way.abs() { less } else { way }
    };
    if x.abs() > y.abs() {
        (held(x), 0.0)
    } else {
        (0.0, held(y))
    }
}

/// The newest toast is the first one, and lies in front.
pub struct Pile<N> {
    pub cards: Vec<Card<N>>,
    next: u64,
}

impl<N> Default for Pile<N> {
    fn default() -> Self {
        Self {
            cards: Vec::new(),
            next: 0,
        }
    }
}

impl<N> Pile<N> {
    /// Puts a toast in front. One with the name of a toast that is there takes
    /// its place, and its time starts again.
    pub fn add(&mut self, note: N, name: Option<TypeId>, lasts: Option<Duration>, now: Instant) {
        let same = |card: &&mut Card<N>| name.is_some() && card.name == name && !card.leaves;
        if let Some(card) = self.cards.iter_mut().find(same) {
            card.note = note;
            card.life = Life::new(lasts);
            card.born = now;
            return;
        }
        self.next += 1;
        let card = Card {
            key: self.next,
            name,
            note,
            life: Life::new(lasts),
            born: now,
            leaves: false,
            height: None,
            way: Way::new(),
        };
        self.cards.insert(0, card);
    }

    pub fn card(&mut self, key: u64) -> Option<&mut Card<N>> {
        self.cards.iter_mut().find(|card| card.key == key)
    }

    pub fn staying(&self) -> impl Iterator<Item = &Card<N>> {
        self.cards.iter().filter(|card| !card.leaves)
    }

    /// Sends a toast away, downward. `still`: it only fades.
    pub fn leave(&mut self, key: u64, spread: bool, still: bool) {
        let front = self.staying().next().map(|card| card.key);
        let Some(card) = self.card(key).filter(|card| !card.leaves) else {
            return;
        };
        card.leaves = true;
        card.way.shown.to(0.0);
        if !still {
            // One behind the others goes a shorter way, or it would come out
            // under the front one.
            let whole = spread || front == Some(key);
            card.way.rise.to(if whole { 0.0 } else { 0.6 });
        }
    }

    /// The pointer lets a toast go after `time`. Gives whether it leaves.
    pub fn let_go(&mut self, key: u64, time: Duration, still: bool) -> bool {
        let Some(card) = self.card(key).filter(|card| !card.leaves) else {
            return false;
        };
        let (x, y) = (card.way.x.value(), card.way.y.value());
        let far = x.abs().max(y.abs());
        let speed = far / time.as_secs_f32().max(0.001);
        if far < PRESS || (far < FAR && speed <= FAST) {
            card.way.x.to(0.0);
            card.way.y.to(0.0);
            return false;
        }
        card.leaves = true;
        card.way.shown.to(0.0);
        if !still {
            let high = card.height.unwrap_or_default();
            let on = |part: &mut Moving, at: f32, size: f32| {
                if at != 0.0 {
                    part.to(size.mul_add(at.signum(), at));
                    part.push(speed.min(2000.0) * at.signum());
                }
            };
            on(&mut card.way.x, x, WIDTH);
            on(&mut card.way.y, y, high);
        }
        true
    }

    pub fn run(&mut self, runs: bool, now: Instant) {
        for card in &mut self.cards {
            card.life.run(runs, now);
        }
    }

    /// Sends away what had its time.
    pub fn expire(&mut self, now: Instant, spread: bool, still: bool) {
        let over = |card: &&Card<N>| card.life.end().is_some_and(|end| end <= now);
        let over: Vec<u64> = self.staying().filter(over).map(|card| card.key).collect();
        for key in over {
            self.leave(key, spread, still);
        }
    }

    /// When the next one has had its time.
    pub fn next_end(&self) -> Option<Instant> {
        self.staying().filter_map(|card| card.life.end()).min()
    }

    /// Says where each toast goes: over each other, or behind each other.
    /// One that comes in starts at its place, so only its rise moves it.
    pub fn aim(&mut self, spread: bool, still: bool) {
        let front = self.staying().find_map(|card| card.height);
        let front = front.unwrap_or_default();
        let (mut before, mut up) = (0, 0.0);
        for card in &mut self.cards {
            // What was not drawn yet has no height, and waits for it.
            let Some(height) = card.height.filter(|_| !card.leaves) else {
                continue;
            };
            let way = &mut card.way;
            let depth = before as f32;
            if spread || before == 0 {
                way.up.to(up);
                way.tall.to(height);
                way.size.to(1.0);
                way.words.to(1.0);
            } else {
                way.up.to(depth * GAP);
                way.tall.to(front);
                way.size.to(depth.mul_add(-SMALLER, 1.0));
                way.words.to(0.0);
            }
            way.shown.to(if before < SEEN { 1.0 } else { 0.0 });
            way.rise.to(1.0);
            if !std::mem::replace(&mut way.placed, true) {
                for part in [&mut way.up, &mut way.tall, &mut way.size, &mut way.words] {
                    part.finish();
                }
            }
            if still {
                for part in way.travels() {
                    part.finish();
                }
            }
            before += 1;
            up += height + GAP;
        }
    }

    /// How much room the toasts take over their floor when they are at rest.
    pub fn room(&self) -> f32 {
        let seen = self.staying().filter(|card| card.way.shown.target() > 0.0);
        seen.map(|card| card.way.up.target() + card.way.tall.target())
            .fold(0.0, f32::max)
    }

    /// Moves all of them on, and drops those that are gone. Gives whether
    /// something still moves.
    pub fn step(&mut self, now: Instant) -> bool {
        let mut moves = false;
        for card in &mut self.cards {
            moves |= card.way.step(now);
        }
        self.cards
            .retain(|card| !(card.leaves && card.way.shown.rests()));
        moves
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FRAME: Duration = Duration::from_millis(16);

    struct Test {
        pile: Pile<&'static str>,
        now: Instant,
    }

    impl Test {
        fn new(notes: &[&'static str]) -> Self {
            let mut test = Self {
                pile: Pile::default(),
                now: Instant::now(),
            };
            for note in notes {
                test.add(note, None);
            }
            test
        }

        fn add(&mut self, note: &'static str, name: Option<TypeId>) {
            self.pile.add(note, name, Some(LASTS), self.now);
            self.pile.run(true, self.now);
            for card in &mut self.pile.cards {
                card.height.get_or_insert(58.0);
            }
            self.pile.aim(false, false);
        }

        fn frames(&mut self, count: usize) -> bool {
            let mut moves = true;
            for _ in 0..count {
                self.now += FRAME;
                moves = self.pile.step(self.now);
            }
            moves
        }

        fn notes(&self) -> Vec<&str> {
            self.pile.staying().map(|card| card.note).collect()
        }

        fn places(&self) -> Vec<(f32, f32)> {
            let place = |card: &Card<_>| (card.over_floor(), card.way.size.value());
            self.pile.cards.iter().map(place).collect()
        }
    }

    #[test]
    fn the_newest_is_in_front_and_three_show() {
        let mut test = Test::new(&["a", "b", "c", "d"]);
        assert!(!test.frames(80), "it never came to rest");
        assert_eq!(test.notes(), ["d", "c", "b", "a"]);
        let shown: Vec<_> = test
            .pile
            .cards
            .iter()
            .map(|c| c.way.shown.value())
            .collect();
        assert_eq!(shown, [1.0, 1.0, 1.0, 0.0]);
        assert_eq!(test.places()[..3], [(0.0, 1.0), (14.0, 0.95), (28.0, 0.9)]);
        assert_eq!(test.pile.room(), 86.0);
    }

    #[test]
    fn under_the_pointer_they_stand_over_each_other() {
        let mut test = Test::new(&["a", "b", "c"]);
        test.pile.cards[1].height = Some(80.0);
        test.pile.aim(true, false);
        test.frames(80);
        let up: Vec<_> = test.places().iter().map(|place| place.0).collect();
        assert_eq!(up, [0.0, 72.0, 166.0]);
        assert_eq!(test.pile.room(), 224.0);
    }

    #[test]
    fn the_time_stands_still_under_the_pointer() {
        let mut test = Test::new(&["a"]);
        test.now += Duration::from_secs(3);
        test.pile.run(false, test.now);
        test.now += Duration::from_secs(60);
        test.pile.expire(test.now, true, false);
        assert_eq!(test.notes(), ["a"]);
        assert_eq!(test.pile.next_end(), None);
        test.pile.run(true, test.now);
        assert_eq!(
            test.pile.next_end(),
            Some(test.now + Duration::from_secs(1))
        );
        test.pile
            .expire(test.now + Duration::from_millis(999), false, false);
        assert_eq!(test.notes(), ["a"]);
        test.pile
            .expire(test.now + Duration::from_secs(1), false, false);
        assert!(test.notes().is_empty());
        test.frames(80);
        assert!(test.pile.cards.is_empty(), "it is still drawn");
    }

    #[test]
    fn one_that_stays_never_ends() {
        let mut test = Test::new(&[]);
        test.pile.add("a", None, None, test.now);
        test.pile.run(true, test.now);
        test.pile
            .expire(test.now + Duration::from_secs(9999), false, false);
        assert_eq!(test.notes(), ["a"]);
    }

    #[test]
    fn a_name_that_is_there_is_replaced_where_it_stands() {
        struct Saved;
        let saved = Some(TypeId::of::<Saved>());
        let mut test = Test::new(&[]);
        test.add("saving", saved);
        test.add("other", None);
        test.now += Duration::from_secs(3);
        test.add("saved", saved);
        assert_eq!(test.notes(), ["other", "saved"]);
        // Its time starts again, and the time of the other one goes on.
        test.now += Duration::from_secs(2);
        test.pile.expire(test.now, false, false);
        assert_eq!(test.notes(), ["saved"]);
        // One that leaves is not brought back.
        let key = test.pile.staying().next().unwrap().key;
        test.pile.leave(key, false, false);
        test.add("again", saved);
        assert_eq!(test.notes(), ["again"]);
        assert_ne!(test.pile.staying().next().unwrap().key, key);
    }

    #[test]
    fn it_rises_past_its_place_a_little_and_turns_around_without_a_jump() {
        let mut test = Test::new(&["a"]);
        let mut highest = f32::MIN;
        for _ in 0..80 {
            test.frames(1);
            highest = highest.max(test.places()[0].0);
        }
        assert!(highest > 1.0 && highest < 6.0, "{highest}");
        assert_eq!(test.places()[0].0, 0.0);

        test.add("b", None);
        test.pile.aim(true, false);
        test.frames(6);
        let there = test.places()[1].0;
        test.pile.aim(false, false);
        test.frames(1);
        assert!((test.places()[1].0 - there).abs() < 8.0);
        test.frames(80);
        assert_eq!(test.places()[1].0, 14.0);
    }

    #[test]
    fn without_motion_it_only_fades() {
        let mut test = Test::new(&["a", "b"]);
        test.pile.aim(false, true);
        assert_eq!(test.places(), [(0.0, 1.0), (14.0, 0.95)]);
        assert!(test.pile.cards[0].way.shown.value() < 1.0);
        test.frames(80);
        let key = test.pile.cards[0].key;
        test.pile.leave(key, false, true);
        test.frames(3);
        assert_eq!(test.places()[0].0, 0.0);
        assert!(test.pile.cards[0].way.shown.value() < 1.0);
    }

    #[test]
    fn a_long_or_a_fast_swipe_takes_it_away() {
        let swipe = |x: f32, y: f32, time: u64| {
            let mut test = Test::new(&["a"]);
            test.frames(80);
            let (x, y) = pulled(x, y);
            let card = &mut test.pile.cards[0];
            card.way.pull(x, y);
            let key = card.key;
            test.frames(20);
            assert_eq!(test.pile.cards[0].way.x.value(), x, "it did not stay");
            let left = test.pile.let_go(key, Duration::from_millis(time), false);
            test.frames(80);
            assert_eq!(test.pile.cards.is_empty(), left);
            left || test.places()[0].0 != 0.0
        };
        assert!(swipe(45.0, 0.0, 2000));
        assert!(swipe(0.0, 45.0, 2000));
        assert!(!swipe(40.0, 0.0, 2000));
        assert!(swipe(20.0, 0.0, 60));
        assert!(!swipe(3.0, 0.0, 5), "a press took it away");
        assert!(!swipe(-300.0, 0.0, 2000), "it left to the wrong side");
    }

    #[test]
    fn a_pull_to_the_wrong_side_is_held_back() {
        assert_eq!(pulled(30.0, 10.0), (30.0, 0.0));
        assert_eq!(pulled(10.0, 30.0), (0.0, 30.0));
        let (x, _) = pulled(-100.0, 0.0);
        assert!(x < 0.0 && x > -20.0, "{x}");
    }
}
