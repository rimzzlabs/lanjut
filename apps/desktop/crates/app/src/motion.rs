//! Whether things move on screen.

use gpui::App;

use crate::copy::preferences as text;

pub const SETTING: &str = "animation";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Choice {
    #[default]
    System,
    On,
    Off,
}

impl Choice {
    pub const ALL: [Self; 3] = [Self::System, Self::On, Self::Off];

    pub const fn id(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::On => "on",
            Self::Off => "off",
        }
    }

    pub fn parse(id: &str) -> Self {
        Self::ALL
            .into_iter()
            .find(|choice| choice.id() == id)
            .unwrap_or_default()
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::System => text::SYSTEM,
            Self::On => text::ON,
            Self::Off => text::OFF,
        }
    }
}

/// Whether Windows shows animations ("Show animations in Windows").
#[allow(unsafe_code)] // A call to Windows that fills one flag.
fn windows_moves() -> bool {
    use windows::Win32::UI::WindowsAndMessaging::{
        SPI_GETCLIENTAREAANIMATION, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, SystemParametersInfoW,
    };
    let mut moves = windows::core::BOOL(1);
    let slot = Some((&raw mut moves).cast());
    let none = SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0);
    let read = unsafe { SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, slot, none) };
    read.is_err() || moves.as_bool()
}

pub fn apply(choice: Choice, cx: &mut App) {
    let still = match choice {
        Choice::System => !windows_moves(),
        Choice::On => false,
        Choice::Off => true,
    };
    cx.set_reduce_motion(still);
}
