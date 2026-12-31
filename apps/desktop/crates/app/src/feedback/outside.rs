//! Where the app reaches out: the address that takes the reports, and the
//! browser. Only a normal start gets the real ones. The smoke test puts a
//! server on this computer in their place.

use std::rc::Rc;

use gpui::{App, Global};

use crate::smoke::{MEASURE, SMOKE};

const REPORTS: &str = "https://lanjut.org/api/feedback/desktop";
const SIMILAR: &str = "https://lanjut.org/api/feedback/similar";

type Open = Rc<dyn Fn(&str, &mut App)>;

struct Outside {
    reports: String,
    similar: Option<String>,
    open: Open,
}

impl Global for Outside {}

/// Whether an argument starts a test. A part of the smoke test has its name
/// after the argument, as in `--smoke-test=reach`.
fn is_test(argument: &str) -> bool {
    argument.starts_with(SMOKE) || argument.starts_with(MEASURE)
}

/// Lets the app reach the site and the browser. A test run cannot call it.
pub fn connect(cx: &mut App) {
    let is_test = std::env::args().any(|argument| is_test(&argument));
    assert!(!is_test, "a test must not reach the real address");
    cx.set_global(Outside {
        reports: REPORTS.into(),
        similar: Some(SIMILAR.into()),
        open: Rc::new(|address, cx| cx.open_url(address)),
    });
}

/// Sends the reports to a server on this computer, and gives each address to
/// the test instead of the browser.
pub fn pretend(port: u16, open: impl Fn(&str, &mut App) + 'static, cx: &mut App) {
    cx.set_global(Outside {
        reports: format!("http://127.0.0.1:{port}/api/feedback/desktop"),
        similar: None,
        open: Rc::new(open),
    });
}

/// Lets the test's server take the searches too.
#[cfg_attr(not(feature = "screenshots"), allow(dead_code))]
pub fn pretend_similar(port: u16, cx: &mut App) {
    if cx.has_global::<Outside>() {
        cx.global_mut::<Outside>().similar =
            Some(format!("http://127.0.0.1:{port}/api/feedback/similar"));
    }
}

/// The address for reports. A start that connected nothing has none.
pub fn reports(cx: &App) -> Option<&str> {
    let outside = cx.try_global::<Outside>()?;
    Some(&outside.reports)
}

/// The address for the search. Without one the app does not search.
pub fn similar(cx: &App) -> Option<&str> {
    cx.try_global::<Outside>()?.similar.as_deref()
}

/// Opens an address in the browser.
pub fn open(address: &str, cx: &mut App) {
    if let Some(outside) = cx.try_global::<Outside>() {
        let open = outside.open.clone();
        open(address, cx);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_test_run_gets_the_real_address() {
        assert!(is_test("--smoke-test"));
        assert!(is_test("--smoke-test=reach"));
        assert!(is_test("--measure"));
        assert!(!is_test("lanjut.exe"));
    }
}
