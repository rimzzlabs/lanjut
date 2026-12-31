//! The work that a quit with no question can still save.

use gpui::Context;

use super::Editor;
use crate::rescue::Unsaved;

impl Editor {
    /// The changes of the résumé and of its letter that are not on disk. The
    /// file of another window stays as it is.
    pub fn unsaved_work(&mut self, cx: &mut Context<Self>) -> Vec<Unsaved> {
        self.settle_code(cx);
        if self.is_frozen() {
            return Vec::new();
        }
        let mut work = Vec::new();
        if self.session.is_dirty() && self.conflict.is_none() {
            work.push(Unsaved::resume(&self.store, &self.session));
        }
        if let Some(open) = &self.letters.open
            && open.session.is_dirty()
            && self.letter_conflict().is_none()
        {
            work.push(Unsaved::letter(&self.store, &open.session));
        }
        work
    }
}
