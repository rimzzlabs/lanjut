//! Why a file could not be opened or saved, in words for a person.

use lanjut_core::store::{Problem, SaveError};

use crate::copy;

pub fn problem(problem: &Problem) -> String {
    match problem {
        Problem::Unreadable(reason) => copy::problem::unreadable(reason),
        Problem::Newer(_) => copy::problem::NEWER.into(),
        Problem::Older(_) => copy::problem::OLDER.into(),
    }
}

pub fn save_error(error: &SaveError) -> String {
    match error {
        SaveError::Refused(reason) => problem(reason),
        SaveError::Conflict => copy::save::CONFLICT_BODY.into(),
        SaveError::Io(error) => error.to_string(),
    }
}
