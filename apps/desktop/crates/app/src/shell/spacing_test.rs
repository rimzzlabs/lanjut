//! Where the parts of the sidebar stand, in the window of a test.

use gpui::{AppContext as _, Bounds, Pixels, TestAppContext, VisualTestContext};
use gpui_component::Root;
use lanjut_core::store::Store;

use super::*;
use crate::moving::Moving;

const ICONS: [&str; 4] = [
    "nav-workspace-icon",
    "nav-templates-icon",
    "nav-tracker-icon",
    "nav-feedback-icon",
];

fn at(name: &'static str, cx: &mut VisualTestContext) -> Bounds<Pixels> {
    cx.debug_bounds(name).expect(name)
}

fn left(name: &'static str, cx: &mut VisualTestContext) -> f32 {
    at(name, cx).left().into()
}

#[gpui::test]
fn the_sidebar_has_one_left_edge(cx: &mut TestAppContext) {
    let name = format!("lanjut-shell-{}", lanjut_core::model::new_id());
    let folder = std::env::temp_dir().join(name);
    let store = Store::open(&folder).unwrap();
    cx.update(crate::init);
    let mut made = None;
    let (_, cx) = cx.add_window_view(|window, cx| {
        let workspace = cx.new(|cx| Workspace::new(store, window, cx));
        made = Some(workspace.clone());
        Root::new(workspace, window, cx)
    });
    let workspace = made.unwrap();
    cx.run_until_parked();

    for name in ICONS.into_iter().chain(["brand-mark", "settings-tile"]) {
        assert_eq!(left(name, cx), EDGE, "{name}");
    }
    let above = titlebar::STRIP + BAR + 8.0 + (HEAD - MARK) / 2.0;
    assert_eq!(f32::from(at("brand-mark", cx).top()), above);

    // The mark goes to the middle of the folded sidebar with no jump.
    let mut before = EDGE;
    for step in (0..=20u8).rev() {
        let share = f32::from(step) / 20.0;
        workspace.update(cx, |this, cx| {
            this.folded = step == 0;
            this.unfolded = Moving::new(share, crate::motion::PAGE, 0.002);
            cx.notify();
        });
        cx.run_until_parked();
        let now = left("brand-mark", cx);
        assert!(now <= before && before - now <= 1.0, "{before} to {now}");
        before = now;
    }
    let mark = at("brand-mark", cx);
    assert_eq!(f32::from(mark.center().x), RAIL / 2.0);
    for name in ICONS.into_iter().chain(["settings-tile"]) {
        assert_eq!(at(name, cx).center().x, mark.center().x, "{name}");
    }

    cx.update(|window, _| window.toggle_fullscreen());
    workspace.update(cx, |this, cx| {
        this.folded = false;
        this.unfolded = Moving::new(1.0, crate::motion::PAGE, 0.002);
        cx.notify();
    });
    cx.run_until_parked();
    let mark = at("brand-mark", cx);
    assert_eq!((mark.left(), mark.top()), (px(EDGE), px(EDGE)));
    std::fs::remove_dir_all(folder).ok();
}
