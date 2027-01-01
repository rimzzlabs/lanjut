//! The job tracker: the applications of the active profile. A list, one form
//! in a sheet, and the match of a résumé with a job posting.

mod card;
mod fields;
mod form;
mod letter;
mod library;
mod page;

use lanjut_core::application::Stage;

// The smoke test uses the rest.
#[cfg_attr(not(feature = "smoke"), allow(unused_imports))]
pub use form::{ApplicationSheet, Closing, OpenLetter, Tab as SheetTab};
#[cfg_attr(not(feature = "smoke"), allow(unused_imports))]
pub use page::{TrackerEvent, TrackerView, WIDER, filter_says};

const fn stage_icon(stage: Stage) -> &'static str {
    match stage {
        Stage::Saved => "bookmark-simple",
        Stage::Applied => "paper-plane-tilt",
        Stage::Interview => "chats-circle",
        Stage::Offer => "handshake",
        Stage::Rejected => "x-circle",
    }
}

const fn stage_icon_on(stage: Stage) -> &'static str {
    match stage {
        Stage::Saved => "bookmark-simple-fill",
        Stage::Applied => "paper-plane-tilt-fill",
        Stage::Interview => "chats-circle-fill",
        Stage::Offer => "handshake-fill",
        Stage::Rejected => "x-circle-fill",
    }
}
