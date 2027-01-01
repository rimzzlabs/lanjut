//! The size of the interface on Linux. A saved choice is kept, but the window
//! cannot draw with it yet: GPUI has no call for that on Linux.

use std::cell::Cell;

use super::{Choice, Screen};

/// Nothing shows the setting, and its keys and the wheel do nothing with it.
pub const CAN_RESIZE: bool = false;

/// The scale of the desktop already fits the screen, so Automatic adds nothing.
const SCREEN: Screen = Screen {
    width: 1920.0,
    height: 1080.0,
    scale: 1.0,
};

thread_local! {
    static CHOICE: Cell<Choice> = const { Cell::new(Choice::Automatic) };
}

pub fn choice() -> Choice {
    CHOICE.get()
}

pub fn choose(choice: Choice) {
    CHOICE.set(choice);
}

pub fn percent() -> u32 {
    percent_of(choice())
}

pub fn percent_of(choice: Choice) -> u32 {
    choice.on(SCREEN)
}

pub fn of_first_screen() -> f32 {
    1.0
}

pub fn factor() -> f32 {
    1.0
}

/// The pixels that the window draws for each point.
pub fn pixels() -> f32 {
    crate::linux::pixels()
}

pub fn is_settled() -> bool {
    true
}

pub fn install(_: isize) {}

pub fn ask(_: isize) {}
