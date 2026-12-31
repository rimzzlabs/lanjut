//! The size of the interface on macOS. A saved choice is kept, but the window
//! cannot draw with it yet: GPUI has no call for that on macOS.

use std::cell::Cell;

use super::{Choice, Screen};

/// Nothing shows the setting, and its keys and the wheel do nothing with it.
pub const CAN_RESIZE: bool = false;

/// The scale of macOS already fits the screen, so Automatic adds nothing.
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
    crate::mac::pixels()
}

pub fn is_settled() -> bool {
    true
}

pub fn install(_: isize) {}

pub fn ask(_: isize) {}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::rc::Rc;

    use gpui::{
        AppContext as _, Context, InteractiveElement as _, IntoElement, Modifiers,
        ParentElement as _, Render, ScrollDelta, ScrollEvent, Styled as _, TestAppContext, Window,
        div, point, px,
    };
    use gpui_component::Root;
    use lanjut_core::store::Store;

    use super::CAN_RESIZE;
    use crate::scale::SETTING;
    use crate::workspace::{Sheet, Workspace};

    #[gpui::test]
    fn the_size_shows_only_where_it_works_and_a_saved_one_stays(cx: &mut TestAppContext) {
        let name = format!("lanjut-size-{}", lanjut_core::model::new_id());
        let folder = std::env::temp_dir().join(name);
        let store = Store::open(&folder).unwrap();
        store.save_setting(SETTING, 150.into()).unwrap();
        crate::scale::load(&store.settings());
        cx.update(crate::init);
        let mut made = None;
        let (_, cx) = cx.add_window_view(|window, cx| {
            let workspace = cx.new(|cx| Workspace::new(store, window, cx));
            made = Some(workspace.clone());
            Root::new(workspace, window, cx)
        });
        let workspace = made.unwrap();
        workspace.update_in(cx, |this, window, cx| this.show_settings(true, window, cx));
        cx.run_until_parked();
        assert!(cx.debug_bounds("settings-tile").is_some());
        assert_eq!(cx.debug_bounds("settings-size-row").is_some(), CAN_RESIZE);

        workspace.update_in(cx, |this, window, cx| {
            this.show_settings(false, window, cx);
            this.show_sheet(Sheet::Preferences, window, cx);
        });
        cx.run_until_parked();
        let row = cx.debug_bounds("preferences-size-row");
        assert_eq!(row.is_some(), CAN_RESIZE);

        cx.simulate_keystrokes("cmd-= cmd-0");
        cx.run_until_parked();
        let saved = Store::open(&folder).unwrap().settings();
        if !CAN_RESIZE {
            assert_eq!(saved[SETTING], 150);
        }
        std::fs::remove_dir_all(folder).ok();
    }

    /// Adds up how far a page would scroll.
    struct Page(Rc<Cell<f32>>);

    impl Render for Page {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let gone = self.0.clone();
            let page = div().size_full().on_scroll(move |event, _, _| {
                if let ScrollDelta::Pixels(by) = event.delta {
                    gone.set(gone.get() + f32::from(by.y));
                }
            });
            div().size_full().child(crate::wheel::catcher()).child(page)
        }
    }

    #[gpui::test]
    fn cmd_and_the_wheel_scroll_where_no_size_can_change(cx: &mut TestAppContext) {
        cx.update(crate::init);
        let gone = Rc::new(Cell::new(0.0));
        let page = gone.clone();
        let (_, cx) = cx.add_window_view(|_, _| Page(page));
        for held in [Modifiers::none(), Modifiers::command()] {
            cx.simulate_event(ScrollEvent {
                position: point(px(50.0), px(50.0)),
                delta: ScrollDelta::Pixels(point(px(0.0), px(-20.0))),
                modifiers: held,
                ..ScrollEvent::default()
            });
        }
        let steps = if CAN_RESIZE { 1.0 } else { 2.0 };
        assert_eq!(gone.get(), -20.0 * steps);
    }
}
