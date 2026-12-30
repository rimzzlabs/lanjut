//! The buttons of the window. The web app has no such words.

use crate::word::Word::{self, Own};

pub const MINIMIZE: Word = Own("Minimize");
pub const MAXIMIZE: Word = Own("Maximize");
pub const RESTORE: Word = Own("Restore");
pub const CLOSE: Word = Own("Close window");

pub const FAILED: Word = Own("Lanjut could not start");
pub const FAILED_HINT: Word =
    Own("The folder that holds your résumés could not be opened. Your files are as they were.");
pub const TRY_AGAIN: Word = Own("Try again");
pub const CLOSE_APP: Word = Own("Close");
