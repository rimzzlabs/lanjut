//! The keys that differ between macOS and Windows. Cmd on macOS does what Ctrl
//! does on Windows, and a text there moves with Option and Cmd.

use gpui::{Keystroke, Modifiers, Window};

pub const IS_MAC: bool = cfg!(target_os = "macos");

/// A key with Cmd on macOS, and with Ctrl elsewhere. The `secondary` of GPUI
/// takes another way through the keyboard layout of Windows, so it is not used.
macro_rules! command {
    ($key:literal) => {
        if $crate::keys::IS_MAC {
            concat!("cmd-", $key)
        } else {
            concat!("ctrl-", $key)
        }
    };
}
pub(crate) use command;

/// Whether the key of the shortcuts is down.
pub const fn commands(held: Modifiers) -> bool {
    if IS_MAC { held.platform } else { held.control }
}

/// Whether the keyboard is in a field of the UI kit, and not in a rich text.
pub fn in_input(window: &Window) -> bool {
    let stack = window.context_stack();
    stack.iter().any(|context| context.contains("Input"))
}

/// What a key asks of a text, in the words of Windows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Press<'a> {
    pub key: &'a str,
    pub ctrl: bool,
    pub shift: bool,
    /// Backspace takes all from the start of the line.
    pub whole_line: bool,
}

/// Nothing when the key is not for the text, or when it types a letter.
pub fn press(stroke: &Keystroke) -> Option<Press<'_>> {
    press_on(IS_MAC, stroke)
}

fn press_on(mac: bool, stroke: &Keystroke) -> Option<Press<'_>> {
    let held = stroke.modifiers;
    let key = stroke.key.as_str();
    let to = |key, ctrl| Press {
        key,
        ctrl,
        shift: held.shift,
        whole_line: false,
    };
    if !mac {
        return (!held.alt).then(|| to(key, held.control));
    }
    if held.control {
        return None;
    }
    match (held.platform, held.alt, key) {
        (true, true, _) => None,
        (true, false, "left") => Some(to("home", false)),
        (true, false, "right") => Some(to("end", false)),
        (true, false, "up") => Some(to("home", true)),
        (true, false, "down") => Some(to("end", true)),
        (true, false, "backspace") => Some(Press {
            whole_line: true,
            ..to(key, false)
        }),
        (true, false, "delete") => None,
        (false, true, "left" | "right" | "backspace" | "delete") => Some(to(key, true)),
        (false, true, _) => None,
        (command, false, _) => Some(to(key, command)),
    }
}

/// Whether Option types a letter with this key, such as "å". Only macOS has
/// such letters.
pub fn types_with_option(stroke: &Keystroke) -> bool {
    option_types(IS_MAC, stroke)
}

fn option_types(mac: bool, stroke: &Keystroke) -> bool {
    let held = stroke.modifiers;
    let letter = stroke.key_char.as_deref().unwrap_or_default();
    mac && held.alt
        && !held.control
        && !held.platform
        && !letter.trim().is_empty()
        && !letter.chars().any(char::is_control)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn asks(mac: bool, stroke: &'static str) -> Option<(String, bool, bool, bool)> {
        let stroke = Keystroke::parse(stroke).unwrap();
        press_on(mac, &stroke)
            .map(|press| (press.key.into(), press.ctrl, press.shift, press.whole_line))
    }

    fn same(mac: &'static str, windows: &'static str) {
        let wanted = asks(false, windows);
        assert!(wanted.is_some(), "{windows}");
        assert_eq!(asks(true, mac), wanted, "{mac}");
    }

    #[test]
    fn cmd_on_macos_does_what_ctrl_does_on_windows() {
        same("cmd-a", "ctrl-a");
        same("cmd-b", "ctrl-b");
        same("cmd-i", "ctrl-i");
        same("cmd-u", "ctrl-u");
        same("cmd-k", "ctrl-k");
        same("cmd-c", "ctrl-c");
        same("cmd-x", "ctrl-x");
        same("cmd-v", "ctrl-v");
        same("cmd-shift-v", "ctrl-shift-v");
    }

    #[test]
    fn a_text_on_macos_moves_with_option_and_cmd() {
        same("alt-left", "ctrl-left");
        same("alt-shift-right", "ctrl-shift-right");
        same("alt-backspace", "ctrl-backspace");
        same("alt-delete", "ctrl-delete");
        same("cmd-left", "home");
        same("cmd-shift-right", "shift-end");
        same("cmd-up", "ctrl-home");
        same("cmd-shift-down", "ctrl-shift-end");
        let line = Some(("backspace".into(), false, false, true));
        assert_eq!(asks(true, "cmd-backspace"), line);
    }

    #[test]
    fn a_plain_key_is_the_same_on_both() {
        for key in ["left", "shift-up", "home", "backspace", "delete", "enter"] {
            same(key, key);
        }
    }

    #[test]
    fn a_key_that_types_or_belongs_to_the_system_is_left_alone() {
        for key in [
            "ctrl-a",
            "ctrl-b",
            "ctrl-u",
            "ctrl-left",
            "alt-a",
            "alt-up",
            "cmd-alt-v",
        ] {
            assert_eq!(asks(true, key), None, "{key}");
        }
        for key in ["alt-left", "alt-a", "ctrl-alt-e"] {
            assert_eq!(asks(false, key), None, "{key}");
        }
    }

    #[test]
    fn windows_reads_ctrl_as_before() {
        let key = |key: &str, ctrl, shift| Some((key.into(), ctrl, shift, false));
        assert_eq!(asks(false, "ctrl-left"), key("left", true, false));
        assert_eq!(asks(false, "ctrl-shift-end"), key("end", true, true));
        assert_eq!(asks(false, "ctrl-backspace"), key("backspace", true, false));
        assert_eq!(asks(false, "cmd-a"), key("a", false, false));
    }

    #[test]
    fn option_types_a_letter_on_macos_only() {
        let stroke = |stroke| Keystroke::parse(stroke).unwrap();
        assert!(option_types(true, &stroke("alt-a->å")));
        assert!(!option_types(false, &stroke("alt-a->å")));
        assert!(!option_types(true, &stroke("cmd-alt-a->å")));
        assert!(!option_types(true, &stroke("alt-left")));
        assert!(!option_types(true, &stroke("a->a")));
    }
}
