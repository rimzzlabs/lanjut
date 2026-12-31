//! The font of a text that is code.

#[cfg(not(target_os = "macos"))]
pub(crate) const MONO: &str = "Cascadia Mono";
/// The font of the code on the web. The templates carry it, and
/// `mac::load_code_font` loads it, because a Mac has no Cascadia Mono.
#[cfg(target_os = "macos")]
pub(crate) const MONO: &str = "Geist Mono";
