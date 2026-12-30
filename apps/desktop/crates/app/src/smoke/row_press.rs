//! A section moves by its whole head, and a click there still opens it. The
//! cases are those of `section-row-drag.test.tsx` of the web app.

use gpui::{MouseButton, PlatformInput};

use super::speed::{at, moved, press, release};
use super::*;
use crate::editor::Tab;

/// The middle of the first rows of the Content tab.
const PERSONAL: f32 = 120.0;
const SUMMARY: f32 = 175.0;
const FIRST: f32 = 230.0;

impl Smoke {
    fn give(&self, event: PlatformInput, cx: &mut AsyncApp) -> Check {
        self.update(cx, |_, window, cx| {
            window.dispatch_event(event, cx);
            window.draw(cx).clear(cx);
        })
    }

    /// Presses and goes down by `way`. Gives how far a section came.
    fn tug(&self, x: f32, y: f32, way: f32, cx: &mut AsyncApp) -> Check<Option<f32>> {
        self.give(moved(at(x, y), false), cx)?;
        self.give(press(at(x, y)), cx)?;
        self.give(moved(at(x, y + way / 2.0), true), cx)?;
        self.give(moved(at(x, y + way), true), cx)?;
        self.act(cx, |editor, _, _| editor.pulled().map(|by| by.1))
    }

    /// The parts that are open and the section that shows its grip.
    fn row_state(&self, cx: &mut AsyncApp) -> Check<(bool, Option<String>)> {
        self.act(cx, |editor, _, _| {
            (editor.part.is_some(), editor.grip_of.clone())
        })
    }

    async fn over(&self, x: f32, y: f32, cx: &mut AsyncApp) -> Check<Option<String>> {
        self.give(moved(at(x, y), false), cx)?;
        self.give(moved(at(x, y), false), cx)?;
        self.rest(cx).await?;
        Ok(self.row_state(cx)?.1)
    }

    pub(super) async fn row_presses(&self, cx: &mut AsyncApp) -> Check {
        self.act(cx, |editor, _, cx| {
            editor.show_tab(Tab::Content, cx);
            editor.show_part(None, cx);
        })?;
        self.rest(cx).await?;
        let (left, right) = self.act(cx, |editor, window, _| {
            let right = f32::from(window.viewport_size().width);
            (right - editor.panel_width(window), right)
        })?;
        let order = |smoke: &Self, cx: &mut AsyncApp| {
            smoke.act(cx, |editor, _, _| {
                let sections = editor.resume().sections.iter();
                sections
                    .map(|section| section.id.clone())
                    .collect::<Vec<_>>()
            })
        };
        let ids = order(self, cx)?;
        let (title, caret, eye) = (left + 150.0, right - 24.0, right - 56.0);

        // The grip shows over the head and its buttons.
        for x in [left + 24.0, title, eye, caret] {
            ensure(
                self.over(x, FIRST, cx).await?.as_ref() == Some(&ids[1]),
                &format!("no grip shows with the pointer at {}", x - left),
            )?;
        }
        for y in [PERSONAL, SUMMARY] {
            ensure(
                self.over(title, y, cx).await?.is_none(),
                "a row that stays shows a grip",
            )?;
            ensure(
                self.tug(title, y, 60.0, cx)?.is_none(),
                "a row that stays moves",
            )?;
            self.give(release(at(title, y + 60.0)), cx)?;
        }

        // Each part of the head is a handle, and the release is no click.
        for x in [left + 24.0, title, caret] {
            let by = self.tug(x, FIRST, 60.0, cx)?;
            ensure(
                by.is_some_and(|by| (by - 60.0).abs() < 1.0),
                &format!("the head at {} does not drag", x - left),
            )?;
            self.give(release(at(x, FIRST + 60.0)), cx)?;
            self.rest(cx).await?;
            ensure(order(self, cx)? != ids, "the section did not land")?;
            ensure(!self.row_state(cx)?.0, "the end of a drag is a click")?;
            self.act(cx, |editor, window, cx| editor.undo(window, cx))?;
            self.rest(cx).await?;
            ensure(order(self, cx)? == ids, "undo does not bring it back")?;
        }

        // Back at the place of the press it is still no click.
        self.tug(title, FIRST, 60.0, cx)?;
        self.give(moved(at(title, FIRST), true), cx)?;
        self.give(release(at(title, FIRST)), cx)?;
        self.rest(cx).await?;
        ensure(!self.row_state(cx)?.0, "a drag back is a click")?;

        // Escape, while the button is still down.
        self.tug(title, FIRST, 60.0, cx)?;
        self.key("escape", cx).await?;
        self.give(moved(at(title, FIRST + 80.0), true), cx)?;
        self.give(release(at(title, FIRST)), cx)?;
        self.rest(cx).await?;
        ensure(
            order(self, cx)? == ids && !self.row_state(cx)?.0,
            "Escape does not leave the section as it was",
        )?;

        // The eye hides, and another button does nothing.
        ensure(
            self.tug(eye, FIRST, 60.0, cx)?.is_none(),
            "the eye drags the section",
        )?;
        self.give(release(at(eye, FIRST + 60.0)), cx)?;
        let PlatformInput::MouseDown(mut other) = press(at(title, FIRST)) else {
            return Err("no press".into());
        };
        other.button = MouseButton::Right;
        self.give(PlatformInput::MouseDown(other), cx)?;
        self.give(moved(at(title, FIRST + 60.0), true), cx)?;
        ensure(
            self.act(cx, |editor, _, _| editor.pulled().is_none())?,
            "the right button drags the section",
        )?;
        self.give(release(at(title, FIRST + 60.0)), cx)?;

        // A click with a small move opens and closes.
        for (x, open) in [(title, true), (caret, false), (left + 24.0, true)] {
            ensure(
                self.tug(x, FIRST, 6.0, cx)?.is_none(),
                "6 px drag a section",
            )?;
            self.give(release(at(x, FIRST + 6.0)), cx)?;
            self.rest(cx).await?;
            ensure(self.row_state(cx)?.0 == open, "a click on the head is lost")?;
        }

        // The open form is no handle, and shows no grip.
        let form = FIRST + 45.0;
        ensure(
            self.over(left + 6.0, form, cx).await?.is_none(),
            "the grip shows over the form",
        )?;
        ensure(
            self.tug(left + 6.0, form, 60.0, cx)?.is_none(),
            "the form drags the section",
        )?;
        self.give(release(at(left + 6.0, form + 60.0)), cx)?;
        self.act(cx, |editor, _, cx| editor.show_part(None, cx))?;
        self.rest(cx).await
    }
}
