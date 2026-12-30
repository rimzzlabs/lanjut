//! The three buttons of the window: what shows, and what Windows finds under
//! the pointer. No button is pressed, because that would close the window.

use gpui::point;

use super::speed::{at, down, moved};
use super::window::window_number;
use super::*;
use crate::popup::Places;
use crate::shell::bar_padding;
use crate::titlebar::BUTTONS;
use crate::workspace::Page;

const CAPTION: isize = 2;
pub(super) const MIN: isize = 8;
pub(super) const MAX: isize = 9;
pub(super) const CLOSE: isize = 20;

/// What Windows finds at a place of the window, in pixels of the screen.
#[allow(unsafe_code)] // Messages to the window of this test.
pub(super) fn found(number: isize, x: i32, y: i32) -> Check<isize> {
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
pub(super) fn scale(number: isize, percent: i32, (wide, high): (i32, i32)) {
    use windows::Win32::Foundation::{HWND, LPARAM, RECT, WPARAM};
    use windows::Win32::UI::WindowsAndMessaging::{SendMessageW, WM_DPICHANGED};
    let dpi = (96 * percent / 100) as usize;
    let room = RECT {
        left: 0,
        top: 0,
        right: wide * percent / 100,
        bottom: high * percent / 100,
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

    /// The first step of the trail takes the full color of the text under the
    /// pointer, and has no ground.
    async fn crumb(&self, cx: &mut AsyncApp) -> Check {
        self.go(cx, |workspace, window, cx| {
            workspace.set_theme(Choice::Light, window, cx);
            workspace.show_templates(window, cx);
        })?;
        self.rest(cx).await?;
        self.point_to(320.0, 26.0, cx)?;
        self.film("crumb", 9, cx).await?;
        self.rest(cx).await?;
        #[cfg(feature = "screenshots")]
        {
            let image = self.update(cx, |_, window, _| window.render_to_image())?;
            let image = image.map_err(text)?;
            let row = STRIP as u32 + 11;
            let free = image.get_pixel(600, row);
            ensure(
                (280..362).all(|x| image.get_pixel(x, row) == free),
                "the trail has a ground under the pointer",
            )?;
        }
        self.point_to(600.0, 400.0, cx)?;
        self.film("crumb-out", 9, cx).await?;
        self.rest(cx).await?;
        self.point_to(1280.0, 26.0, cx)?;
        self.rest(cx).await?;
        self.picture("star", cx)?;
        self.go(cx, |workspace, window, cx| {
            workspace.set_theme(Choice::Dark, window, cx);
        })?;
        self.rest(cx).await?;
        self.picture("strip-dark", cx)
    }

    /// The avatar ends where it does on the web, on each page and at each
    /// width, and under the strip.
    async fn bar_ends(&self, cx: &mut AsyncApp) -> Check {
        self.update(cx, |_, _, cx| cx.set_global(Places::default()))?;
        for (width, height) in [(WIDTH, HEIGHT), (1016, HEIGHT), (916, 608)] {
            self.resize_both(width, height, cx).await?;
            for page in [Page::Library, Page::Templates, Page::Tracker, Page::Editor] {
                self.go(cx, |workspace, window, cx| match page {
                    Page::Templates => workspace.show_templates(window, cx),
                    Page::Tracker => workspace.show_tracker(window, cx),
                    Page::Editor => {
                        let all = workspace.library.read(cx).resumes();
                        let id = all.first().map(|resume| resume.id.clone());
                        workspace.open(&id.unwrap_or_default(), window, cx);
                    }
                    _ => workspace.close(window, cx),
                })?;
                self.rest(cx).await?;
                self.draw(&format!("bar-{width}-{page:?}"), cx).await?;
                let (avatar, wide) = self.update(cx, |_, window, cx| {
                    let places = &cx.global::<Places>().0;
                    let avatar = places.get("profile-menu").map(|(bounds, _)| *bounds);
                    (avatar, f32::from(window.viewport_size().width))
                })?;
                let avatar = avatar.ok_or("the avatar is not in the bar")?;
                let room = wide - f32::from(avatar.right());
                ensure(
                    (room - bar_padding(wide)).abs() < 1.0,
                    &format!("{room} beside the avatar on {page:?} at {wide}"),
                )?;
                ensure(avatar.top() >= px(STRIP), "the avatar is in the strip")?;
            }
        }
        self.resize(WIDTH, cx).await
    }

    pub(super) async fn buttons(&self, cx: &mut AsyncApp) -> Check {
        self.draw("buttons-library", cx).await?;
        let (number, wide) = self.update(cx, |_, window, _| {
            Ok::<_, String>((window_number(window)?, window.viewport_size().width))
        })??;
        let wide = f32::from(wide);
        // The strip moves the window over its whole width, and so does the free
        // part of the bar under it.
        for (x, y) in [(12, 12), (500, 16), (800, STRIP as i32 + 22)] {
            self.point_to(x as f32, down(point(px(x as f32), px(y as f32))), cx)?;
            let hit = found(number, x, y)?;
            ensure(
                hit == CAPTION,
                &format!("nothing to drag at {x}, {y}: {hit}"),
            )?;
        }
        // From the free part of the strip to the edge: no gap, and in order.
        let mut last = 0;
        for step in 0..BUTTONS as i32 {
            let x = wide - 1.0 - step as f32;
            for y in [12.0, 16.0, STRIP - 1.0] {
                self.point_to(x, down(point(px(x), px(y))), cx)?;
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
                self.point_to(wide - from_edge, down(point(px(wide), px(16.0))), cx)?;
                self.film(&format!("button-{theme}-{name}"), 9, cx).await?;
                self.rest(cx).await?;
            }
            self.point_to(600.0, 400.0, cx)?;
            self.film(&format!("button-{theme}-left"), 9, cx).await?;
            self.rest(cx).await?;
        }
        self.crumb(cx).await?;
        self.bar_ends(cx).await?;
        for percent in [125, 150, 200, 100] {
            scale(number, percent, (WIDTH, HEIGHT));
            self.settled(cx).await?;
            self.rest(cx).await?;
            self.picture(&format!("buttons-at-{percent}"), cx)?;
        }
        Ok(())
    }
}
