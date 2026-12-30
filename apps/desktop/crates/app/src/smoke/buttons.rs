//! The three buttons of the window: what shows, and what Windows finds under
//! the pointer. No button is pressed, because that would close the window.

use super::speed::{at, moved};
use super::window::window_number;
use super::*;
use crate::titlebar::BUTTONS;

const MIN: isize = 8;
const MAX: isize = 9;
const CLOSE: isize = 20;

/// What Windows finds at a place of the window, in pixels of the screen.
#[allow(unsafe_code)] // Messages to the window of this test.
fn found(number: isize, x: i32, y: i32) -> Check<isize> {
    use windows::Win32::Foundation::{HWND, LPARAM, POINT, WPARAM};
    use windows::Win32::Graphics::Gdi::ClientToScreen;
    use windows::Win32::UI::WindowsAndMessaging::{SendMessageW, WM_NCHITTEST};
    let handle = HWND(number as *mut _);
    let mut place = POINT { x, y };
    ensure(
        unsafe { ClientToScreen(handle, &raw mut place) }.as_bool(),
        "the window has no place",
    )?;
    let both = (place.y << 16) | (place.x & 0xffff);
    let place = LPARAM(both as isize);
    Ok(unsafe { SendMessageW(handle, WM_NCHITTEST, None::<WPARAM>, Some(place)) }.0)
}

/// Tells the window that its screen has another scale.
#[allow(unsafe_code)] // As above.
fn scale(number: isize, percent: i32) {
    use windows::Win32::Foundation::{HWND, LPARAM, RECT, WPARAM};
    use windows::Win32::UI::WindowsAndMessaging::{SendMessageW, WM_DPICHANGED};
    let dpi = (96 * percent / 100) as usize;
    let room = RECT {
        left: 0,
        top: 0,
        right: WIDTH * percent / 100,
        bottom: HEIGHT * percent / 100,
    };
    let place = LPARAM((&raw const room) as isize);
    let handle = HWND(number as *mut _);
    unsafe {
        SendMessageW(
            handle,
            WM_DPICHANGED,
            Some(WPARAM(dpi | dpi << 16)),
            Some(place),
        )
    };
}

impl Smoke {
    fn point_to(&self, x: f32, y: f32, cx: &mut AsyncApp) -> Check {
        self.update(cx, |_, window, cx| {
            window.dispatch_event(moved(at(x, y), false), cx);
            window.draw(cx).clear(cx);
        })
    }

    pub(super) async fn buttons(&self, cx: &mut AsyncApp) -> Check {
        self.draw("buttons-library", cx).await?;
        let (number, wide) = self.update(cx, |_, window, _| {
            Ok::<_, String>((window_number(window)?, window.viewport_size().width))
        })??;
        let wide = f32::from(wide);
        // From the free part of the bar to the edge: no gap, and in order.
        let mut last = 0;
        for step in 0..BUTTONS as i32 {
            let x = wide - 1.0 - step as f32;
            for y in [12.0, 26.0, 50.0] {
                self.point_to(x, y, cx)?;
                let hit = found(number, x as i32, y as i32)?;
                ensure(
                    [CLOSE, MAX, MIN].contains(&hit),
                    &format!("no button at {step} from the edge, {y} down: {hit}"),
                )?;
                let order = [CLOSE, MAX, MIN].iter().position(|one| *one == hit);
                let order = order.unwrap_or_default();
                ensure(order >= last, "the buttons are not in their order")?;
                last = order;
            }
        }
        ensure(last == 2, "a button is missing")?;
        for (dark, theme) in [(false, "light"), (true, "dark")] {
            self.go(cx, |workspace, window, cx| {
                let choice = if dark { Choice::Dark } else { Choice::Light };
                workspace.set_theme(choice, window, cx);
            })?;
            self.point_to(600.0, 400.0, cx)?;
            self.rest(cx).await?;
            for (name, from_edge) in [("close", 20.0), ("max", 50.0), ("min", 80.0)] {
                self.point_to(wide - from_edge, 26.0, cx)?;
                self.film(&format!("button-{theme}-{name}"), 9, cx).await?;
                self.rest(cx).await?;
            }
            self.point_to(600.0, 400.0, cx)?;
            self.film(&format!("button-{theme}-left"), 9, cx).await?;
            self.rest(cx).await?;
        }
        for percent in [125, 150, 200, 100] {
            scale(number, percent);
            self.settled(cx).await?;
            self.rest(cx).await?;
            self.picture(&format!("buttons-at-{percent}"), cx)?;
        }
        Ok(())
    }
}
