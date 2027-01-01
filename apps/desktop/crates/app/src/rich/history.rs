//! The undo steps of one rich text field, as the web's editor keeps them:
//! 100 steps, and what is typed without a pause is one of them.

use std::ops::Range;
use std::time::{Duration, Instant};

use lanjut_core::rich_edit::RichText;

const LIMIT: usize = 100;
const PAUSE: Duration = Duration::from_millis(500);

pub type Step = (RichText, Range<usize>);

pub struct History {
    past: Vec<Step>,
    now: Step,
    future: Vec<Step>,
    last: Option<Instant>,
}

impl History {
    pub const fn new(text: RichText) -> Self {
        Self {
            past: Vec::new(),
            now: (text, 0..0),
            future: Vec::new(),
            last: None,
        }
    }

    /// Where the caret or the selection of the present text is. An undo puts it
    /// back to where it was before the edit, and not where the edit before that
    /// one ended.
    pub const fn stand(&mut self, selection: &Range<usize>) {
        self.now.1 = selection.start..selection.end;
    }

    pub fn record(&mut self, next: Step, at: Instant) {
        if next.0 == self.now.0 {
            return;
        }
        let before = std::mem::replace(&mut self.now, next);
        let joins = self.last.is_some_and(|last| at - last < PAUSE);
        if !joins || self.past.is_empty() {
            self.past.push(before);
            if self.past.len() > LIMIT {
                self.past.remove(0);
            }
        }
        self.future.clear();
        self.last = Some(at);
    }

    pub const fn can_undo(&self) -> bool {
        !self.past.is_empty()
    }

    pub const fn can_redo(&self) -> bool {
        !self.future.is_empty()
    }

    pub fn undo(&mut self) -> Option<Step> {
        let step = self.past.pop()?;
        self.future.push(std::mem::replace(&mut self.now, step));
        self.last = None;
        Some(self.now.clone())
    }

    pub fn redo(&mut self) -> Option<Step> {
        let step = self.future.pop()?;
        self.past.push(std::mem::replace(&mut self.now, step));
        self.last = None;
        Some(self.now.clone())
    }
}

#[cfg(test)]
mod tests {
    use lanjut_core::rich_edit::Style;

    use super::*;

    fn typed(value: &str) -> Step {
        let mut text = RichText::default();
        text.replace(0..0, value, &Style::default());
        let end = text.len();
        (text, end..end)
    }

    #[test]
    fn a_pause_starts_a_new_step_and_the_first_text_is_the_limit() {
        let start = Instant::now();
        let mut history = History::new(RichText::default());
        history.record(typed("a"), start);
        history.record(typed("ab"), start + Duration::from_millis(100));
        history.record(typed("abc"), start + Duration::from_millis(900));
        assert_eq!(history.undo().unwrap().0.text(), "ab");
        assert_eq!(history.undo().unwrap().0.text(), "");
        assert!(history.undo().is_none());
        assert_eq!(history.redo().unwrap().0.text(), "ab");
        history.record(typed("x"), start + Duration::from_secs(9));
        assert!(!history.can_redo());
    }

    #[test]
    fn a_step_goes_back_to_where_the_edit_began() {
        let start = Instant::now();
        let mut history = History::new(typed("one two").0);
        history.stand(&(4..7));
        history.record(typed("one x"), start);
        history.stand(&(1..1));
        history.record(typed("o!ne x"), start + Duration::from_secs(1));
        history.stand(&(2..2));
        assert_eq!(history.undo().unwrap().1, 1..1);
        assert_eq!(history.undo().unwrap().1, 4..7);
        assert_eq!(history.redo().unwrap().1, 1..1);
        assert_eq!(history.redo().unwrap().1, 2..2);
    }
}
