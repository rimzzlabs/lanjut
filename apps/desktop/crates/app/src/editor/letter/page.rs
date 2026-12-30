//! The pages of a letter.

use lanjut_core::layout::letter_pages_on_screen;
use lanjut_core::letter::Letter;
use lanjut_core::letter_words::ResolvedLetter;
use lanjut_core::templates::Template;

use crate::preview::{LaidOut, Request};

/// The part of a layout that another thread does.
pub fn lay_out(request: &Request, letter: &Letter) -> LaidOut {
    let resume = &*request.resume;
    let letter = ResolvedLetter::of(letter, resume);
    let scenes = letter_pages_on_screen(&letter, resume, Template::of(resume));
    LaidOut {
        printed: scenes.len(),
        scenes,
        texts: Vec::new(),
    }
}
