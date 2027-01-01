//! The font of a text that is code.

#[cfg(windows)]
pub(crate) const MONO: &str = "Cascadia Mono";
/// The font of the code on the web. The templates carry it, and
/// `mac::load_code_font` or `linux::install` loads it, because only Windows has
/// Cascadia Mono.
#[cfg(not(windows))]
pub(crate) const MONO: &str = "Geist Mono";
