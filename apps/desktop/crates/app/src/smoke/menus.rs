//! What a person does with the mouse and the keys in the menus. The clicks are
//! events of this window only: they do not touch the pointer of the person.

use lanjut_core::sections::Order;

use super::speed::{at, moved, press, release};
use super::*;
use crate::theme;

impl Smoke {
    pub(super) async fn point(&self, x: f32, y: f32, cx: &mut AsyncApp) -> Check {
        self.update(cx, |_, window, cx| {
            window.dispatch_event(moved(at(x, y), false), cx);
        })?;
        self.still(cx).await
    }

    pub(super) async fn click(&self, x: f32, y: f32, cx: &mut AsyncApp) -> Check {
        self.point(x, y, cx).await?;
        self.update(cx, |_, window, cx| {
            window.dispatch_event(press(at(x, y)), cx);
            window.dispatch_event(release(at(x, y)), cx);
        })?;
        self.still(cx).await
    }

    pub(super) async fn key(&self, key: &'static str, cx: &mut AsyncApp) -> Check {
        let stroke = Keystroke::parse(key).map_err(text)?;
        self.update(cx, |_, window, cx| {
            window.dispatch_keystroke(stroke.clone(), cx);
            let release = gpui::KeyUpEvent { keystroke: stroke };
            window.dispatch_event(gpui::PlatformInput::KeyUp(release), cx);
        })?;
        self.still(cx).await
    }

    /// Draws until what moves has come to its place.
    pub(super) async fn still(&self, cx: &mut AsyncApp) -> Check {
        self.shows_what_is_new(cx).await?;
        for _ in 0..12 {
            self.update(cx, |_, window, cx| {
                window.refresh();
                window.draw(cx).clear(cx);
            })?;
            cx.background_executor()
                .timer(Duration::from_millis(20))
                .await;
        }
        self.rest(cx).await
    }

    fn settings(&self, cx: &mut AsyncApp) -> Check<(bool, bool, bool)> {
        self.update(cx, |workspace, window, cx| {
            let open = workspace.read(cx).settings_open;
            (open, theme::extra(cx).dark, window.focused(cx).is_some())
        })
    }

    /// A control that changes something in place leaves its menu open.
    pub(super) async fn menus(&self, cx: &mut AsyncApp) -> Check {
        self.click(100.0, 868.0, cx).await?;
        ensure(self.settings(cx)?.0, "the settings did not open")?;
        for dark in [true, false] {
            self.click(513.0, 611.0, cx).await?;
            let (open, is_dark, focus) = self.settings(cx)?;
            ensure(is_dark == dark, "the switch did not change the theme")?;
            ensure(open, "a change of the theme closed the settings")?;
            ensure(focus, "a change of the theme lost the focus")?;
        }
        // The switch has the focus, so the keyboard goes on from it.
        self.key("space", cx).await?;
        ensure(
            self.settings(cx)? == (true, true, true),
            "the space bar did not change the theme in place",
        )?;
        self.picture("menu-settings-dark", cx)?;
        self.key("space", cx).await?;
        self.key("escape", cx).await?;
        ensure(!self.settings(cx)?.0, "Escape did not close the settings")?;
        self.click(100.0, 868.0, cx).await?;
        self.click(1200.0, 700.0, cx).await?;
        ensure(!self.settings(cx)?.0, "a click beside it left it open")?;

        self.click(1236.0, 103.0, cx).await?;
        self.point(1200.0, 145.0, cx).await?;
        self.picture("menu-view", cx)?;
        let view = |workspace: &Entity<Workspace>, _: &mut Window, cx: &mut App| {
            let library = workspace.read(cx).library.read(cx);
            (library.by_name, library.list)
        };
        // One menu takes three choices.
        for y in [177.0, 145.0] {
            self.click(1060.0, y, cx).await?;
            let by_name = self.update(cx, view)?.0;
            ensure(by_name == (y > 150.0), "the sort did not change in place")?;
        }
        self.point(1200.0, 177.0, cx).await?;
        self.click(1060.0, 209.0, cx).await?;
        ensure(self.update(cx, view)?.1, "the layout did not change")?;
        self.picture("menu-view-list", cx)?;
        self.click(1060.0, 177.0, cx).await?;
        self.key("escape", cx).await?;
        ensure(!self.update(cx, view)?.1, "the layout did not change back")
    }

    /// The order of the sections is one more choice in place.
    pub(super) async fn order(&self, cx: &mut AsyncApp) -> Check {
        let editor = self.editor(cx)?;
        let order = |_: &Entity<Workspace>, _: &mut Window, cx: &mut App| {
            Order::of(editor.read(cx).resume())
        };
        self.still(cx).await?;
        self.click(764.0, 864.0, cx).await?;
        self.picture("menu-order", cx)?;
        self.click(680.0, 818.0, cx).await?;
        let skills = self.update(cx, order)?;
        self.click(680.0, 786.0, cx).await?;
        let experience = self.update(cx, order)?;
        ensure(
            skills == Some(Order::SkillsFirst) && experience == Some(Order::ExperienceFirst),
            "the order menu closed after one choice",
        )?;
        self.key("escape", cx).await?;
        self.update(cx, |_, window, cx| {
            editor.update(cx, |editor, cx| {
                editor.undo(window, cx);
                editor.undo(window, cx);
            });
        })
    }
}
