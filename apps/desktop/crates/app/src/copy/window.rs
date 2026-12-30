//! The buttons of the window. The web app has no such words.

use crate::word::Word::{self, Own};

pub const MINIMIZE: Word = Own("Minimize");
pub const MAXIMIZE: Word = Own("Maximize");
pub const RESTORE: Word = Own("Restore");
pub const CLOSE: Word = Own("Close window");
