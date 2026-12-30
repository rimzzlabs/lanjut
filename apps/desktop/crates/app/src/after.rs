//! What waits until the window has drawn once more, such as a dialog that a
//! row of a menu opens: the menu gives the focus back first.

use gpui::{App, Global, Window};

type Act = Box<dyn FnOnce(&mut Window, &mut App)>;

#[derive(Default)]
struct Waiting(Vec<Act>);

impl Global for Waiting {}

/// Runs `act` after the next draw.
pub fn draw(window: &mut Window, cx: &mut App, act: impl FnOnce(&mut Window, &mut App) + 'static) {
    cx.default_global::<Waiting>().0.push(Box::new(act));
    window.refresh();
}

/// Runs what waits as soon as this draw ends. The workspace calls it as it
/// draws.
pub fn run(window: &mut Window, cx: &mut App) {
    if cx.has_global::<Waiting>() {
        for act in std::mem::take(&mut cx.global_mut::<Waiting>().0) {
            window.defer(cx, act);
        }
    }
}
