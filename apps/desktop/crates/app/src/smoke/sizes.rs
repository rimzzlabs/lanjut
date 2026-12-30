//! The size of the whole interface: each size draws, a click and a key land
//! where they should, and the window keeps its place.

use super::buttons::{CLOSE, MAX, MIN, found};
use super::window::{size_hidden, window_number};
use super::*;
use crate::placement::{LEAST, Place};
use crate::scale::{self, Choice as Size};
use crate::titlebar::STRIP;
use crate::workspace::Page;

pub const PICTURES: &str = "size-pictures";
const FRAME: (i32, i32) = (16, 8);

#[allow(unsafe_code)] // Messages to the window of this test, and its style.
mod raw {
    use windows::Win32::Foundation::{HWND, LPARAM, RECT, WPARAM};
    use windows::Win32::UI::WindowsAndMessaging::{
        GWL_STYLE, GetWindowLongPtrW, GetWindowRect, MINMAXINFO, SendMessageW, SetWindowLongPtrW,
        WM_DPICHANGED, WM_GETMINMAXINFO, WM_MOUSEMOVE, WS_MAXIMIZE,
    };

    fn window(number: isize) -> HWND {
        HWND(number as *mut _)
    }

    pub fn place(number: isize) -> RECT {
        let mut at = RECT::default();
        unsafe { GetWindowRect(window(number), &raw mut at) }.ok();
        at
    }

    /// Windows calls a window maximized when it has this style.
    pub fn fill(number: isize, on: bool) {
        let window = window(number);
        let bit = WS_MAXIMIZE.0 as isize;
        unsafe {
            let style = GetWindowLongPtrW(window, GWL_STYLE);
            let style = if on { style | bit } else { style & !bit };
            SetWindowLongPtrW(window, GWL_STYLE, style);
        }
    }

    /// What Windows sends when the window comes to a screen of another scale.
    pub fn to_scale(number: isize, percent: u32) {
        let at = place(number);
        let dpi = 96 * percent / 100;
        let double = WPARAM((dpi | dpi << 16) as usize);
        let place = LPARAM((&raw const at) as isize);
        unsafe { SendMessageW(window(number), WM_DPICHANGED, Some(double), Some(place)) };
    }

    pub fn least(number: isize) -> (i32, i32) {
        let mut limits = MINMAXINFO::default();
        let place = LPARAM((&raw mut limits) as isize);
        unsafe { SendMessageW(window(number), WM_GETMINMAXINFO, None, Some(place)) };
        (limits.ptMinTrackSize.x, limits.ptMinTrackSize.y)
    }

    /// The pointer of the person stays where it is.
    pub fn move_to(number: isize, x: i32, y: i32) {
        let place = LPARAM(((y << 16) | x) as isize);
        unsafe { SendMessageW(window(number), WM_MOUSEMOVE, None, Some(place)) };
    }
}

fn near(one: f32, other: f32, what: &str) -> Check {
    let text = format!("{what}: {one} and not {other}");
    ensure((one - other).abs() < 0.02 * other.abs().max(50.0), &text)
}

impl Smoke {
    fn number(&self, cx: &mut AsyncApp) -> Check<isize> {
        self.update(cx, |_, window, _| window_number(window))?
    }

    async fn after(cx: &AsyncApp, millis: u64) {
        let time = Duration::from_millis(millis);
        cx.background_executor().timer(time).await;
    }

    async fn pick(&self, size: Size, cx: &mut AsyncApp) -> Check {
        self.update(cx, |workspace, window, cx| {
            workspace.update(cx, |workspace, cx| workspace.pick_size(size, window, cx));
        })?;
        self.arrives(cx).await
    }

    async fn arrives(&self, cx: &mut AsyncApp) -> Check {
        for _ in 0..50 {
            if scale::is_settled() {
                return self.settled(cx).await;
            }
            Self::after(cx, 10).await;
        }
        Err("the window did not take its size".into())
    }

    fn draws_at(&self, percent: u32, cx: &mut AsyncApp) -> Check {
        let now = self.update(cx, |_, window, _| window.scale_factor())?;
        near(now * 100.0, percent as f32, "the scale of the window")
    }

    fn saved(&self) -> Check<Size> {
        let store = Store::open(&self.folder).map_err(text)?;
        Ok(Size::parse(store.settings().get(scale::SETTING)))
    }

    /// The window as Windows has it, and as the page sees it.
    async fn fits(&self, number: isize, percent: u32, cx: &mut AsyncApp) -> Check {
        self.draws_at(percent, cx)?;
        let at = raw::place(number);
        let share = self.update(cx, |_, window, _| window.scale_factor())?;
        let room = self.update(cx, |_, window, _| window.viewport_size())?;
        let wide = (at.right - at.left - FRAME.0) as f32;
        near(f32::from(room.width) * share, wide, "the width of the page")?;
        // The three buttons are where they are drawn, and so is the bar.
        let middle = (STRIP / 2.0 * share) as i32;
        let right = f32::from(room.width);
        for (off, wanted) in [(20.0, CLOSE), (53.0, MAX), (83.0, MIN)] {
            let x = ((right - off) * share) as i32;
            raw::move_to(number, x, middle);
            self.update(cx, |_, window, cx| window.draw(cx).clear(cx))?;
            let hit = found(number, x, middle)?;
            ensure(
                hit == wanted,
                &format!("{hit} is under a button at {percent}"),
            )?;
        }
        raw::move_to(number, 400, 300);
        let mouse = self.update(cx, |_, window, _| window.mouse_position())?;
        near(f32::from(mouse.x) * share, 400.0, "the pointer")?;
        near(f32::from(mouse.y) * share, 300.0, "the pointer from above")
    }

    pub(super) async fn sizes(&self, cx: &mut AsyncApp) -> Check {
        let number = self.number(cx)?;
        self.update(cx, |workspace, window, cx| {
            scale::choose(Size::Percent(100));
            scale::install(window);
            workspace.update(cx, |_, cx| Workspace::listen_for_size(window, cx));
        })?;
        self.arrives(cx).await?;
        let before = raw::place(number);
        let place = self.update(cx, |_, window, _| Place::of(window))?;
        for percent in [80, 100, 110, 125, 128, 150] {
            self.pick(Size::Percent(percent), cx).await?;
            self.fits(number, percent, cx).await?;
            ensure(raw::place(number) == before, "the window moved")?;
            self.saves(place, percent, cx)?;
            ensure(self.saved()? == Size::Percent(percent), "no size is saved")?;
            self.click_settings(cx).await?;
            self.picture(&format!("size-{percent}"), cx)?;
            self.key("escape", cx).await?;
        }
        self.sizes_in_a_large_window(number, cx).await?;
        self.sizes_by_key(cx).await?;
        self.size_film(cx).await?;
        self.size_buttons(cx).await?;
        self.size_of_windows(number, cx).await?;
        self.size_while_writing(cx).await
    }

    /// A click at the place that the control has in points.
    async fn click_settings(&self, cx: &mut AsyncApp) -> Check {
        let high = self.update(cx, |_, window, _| window.viewport_size().height)?;
        let foot = gpui::point(px(100.0), high - px(32.0));
        self.click(100.0, super::speed::down(foot), cx).await?;
        let open = self.update(cx, |workspace, _, cx| workspace.read(cx).settings_open)?;
        ensure(open, "a click did not open the settings")
    }

    /// The window opens at the saved place, so a size must not change it, or
    /// the window would grow or shrink a little with each start.
    fn saves(&self, wanted: Place, percent: u32, cx: &mut AsyncApp) -> Check {
        let now = self.update(cx, |_, window, _| Place::of(window))?;
        let (one, other) = (now.bounds, wanted.bounds);
        let off = |a: gpui::Pixels, b: gpui::Pixels| f32::from(a - b).abs();
        let most = off(one.origin.x, other.origin.x)
            .max(off(one.origin.y, other.origin.y))
            .max(off(one.size.width, other.size.width))
            .max(off(one.size.height, other.size.height));
        ensure(
            most < 0.5 && now.maximized == wanted.maximized,
            &format!("at {percent} the saved place is {now:?} and not {wanted:?}"),
        )
    }

    /// The last pixel at the top right of a maximized window closes it.
    fn closes_at_the_corner(&self, number: isize, percent: u32, cx: &mut AsyncApp) -> Check {
        let at = raw::place(number);
        let last = at.right - at.left - FRAME.0 - 1;
        raw::move_to(number, last, 0);
        self.update(cx, |_, window, cx| window.draw(cx).clear(cx))?;
        let hit = found(number, last, 0)?;
        ensure(
            hit == CLOSE,
            &format!("{hit} is in the corner at {percent}"),
        )?;
        Ok(())
    }

    /// The largest size, a window that fills the screen, and one too small.
    async fn sizes_in_a_large_window(&self, number: isize, cx: &mut AsyncApp) -> Check {
        self.pick(Size::Percent(100), cx).await?;
        raw::fill(number, true);
        let before = raw::place(number);
        let place = self.update(cx, |_, window, _| Place::of(window))?;
        for percent in [128, 200, 100] {
            self.pick(Size::Percent(percent), cx).await?;
            self.draws_at(percent, cx)?;
            ensure(raw::place(number) == before, "a maximized window moved")?;
            self.closes_at_the_corner(number, percent, cx)?;
            self.saves(place, percent, cx)?;
        }
        raw::fill(number, false);
        let normal = raw::least(number);
        ensure(
            normal.0 >= LEAST.0 as i32 && normal.0 < LEAST.0 as i32 + 40,
            &format!("the least window is {normal:?}"),
        )?;
        size_hidden(number, 1000, 700)?;
        Self::after(cx, 100).await;
        self.pick(Size::Percent(125), cx).await?;
        let room = self.update(cx, |_, window, _| window.viewport_size())?;
        ensure(
            f32::from(room.width) >= LEAST.0 - FRAME.0 as f32,
            &format!("the page has only {room:?}"),
        )?;
        self.pick(Size::Percent(200), cx).await?;
        let least = raw::least(number);
        self.fits(number, 200, cx).await?;
        self.picture("size-least-200", cx)?;
        // The way back is on the screen, also where the page has little room.
        self.click_settings(cx).await?;
        self.picture("size-least-200-settings", cx)?;
        self.key("escape", cx).await?;
        println!("the least window at 200 is {least:?}");
        self.pick(Size::Percent(100), cx).await?;
        size_hidden(number, WIDTH, HEIGHT)?;
        Self::after(cx, 100).await;
        self.settled(cx).await
    }

    async fn sizes_by_key(&self, cx: &mut AsyncApp) -> Check {
        let expect = |wanted: Size| {
            let now = scale::choice();
            ensure(now == wanted, &format!("{now:?} and not {wanted:?}"))
        };
        for (key, wanted) in [("ctrl-=", 110), ("ctrl-+", 125), ("ctrl--", 110)] {
            self.key(key, cx).await?;
            self.arrives(cx).await?;
            expect(Size::Percent(wanted))?;
            self.draws_at(wanted, cx)?;
        }
        self.picture("size-note", cx)?;
        self.key("ctrl-0", cx).await?;
        self.arrives(cx).await?;
        expect(Size::Automatic)?;
        println!("this screen gets {} percent", scale::percent());
        self.pick(Size::Percent(100), cx).await?;
        // Over a dialog, with the focus in its field.
        self.update(cx, |workspace, window, cx| {
            let library = workspace.read(cx).library.clone();
            library.update(cx, |library, cx| {
                let resume = library.resumes()[0].clone();
                library.ask_rename(&resume, window, cx);
            });
        })?;
        self.still(cx).await?;
        self.key("ctrl-=", cx).await?;
        self.arrives(cx).await?;
        expect(Size::Percent(110))?;
        let open = self.update(cx, |_, window, cx| {
            window.has_active_dialog(cx) && window.focused_input(cx).is_some()
        })?;
        ensure(open, "the dialog lost its focus")?;
        self.update(cx, |_, window, cx| window.close_all_dialogs(cx))?;
        // Three lines are one step of the wheel.
        for (lines, wanted) in [(3.0, 125), (1.5, 125), (1.5, 150), (-3.0, 125), (-3.0, 110)] {
            self.wheel(lines, cx)?;
            self.arrives(cx).await?;
            expect(Size::Percent(wanted))?;
        }
        self.pick(Size::Percent(100), cx).await
    }

    /// The frames of a change, to look at.
    async fn size_film(&self, cx: &mut AsyncApp) -> Check {
        for percent in [128, 100] {
            self.update(cx, |workspace, window, cx| {
                let size = Size::Percent(percent);
                workspace.update(cx, |workspace, cx| workspace.pick_size(size, window, cx));
            })?;
            Self::after(cx, 1).await;
            self.film(&format!("size-{percent}"), 10, cx).await?;
            self.arrives(cx).await?;
        }
        Ok(())
    }

    fn wheel(&self, lines: f32, cx: &mut AsyncApp) -> Check {
        self.update(cx, |_, window, cx| {
            let event = gpui::ScrollEvent {
                position: gpui::point(px(700.0), px(500.0)),
                delta: gpui::ScrollDelta::Lines(gpui::point(0.0, lines)),
                modifiers: gpui::Modifiers::control(),
                ..gpui::ScrollEvent::default()
            };
            window.dispatch_event(gpui::PlatformInput::Scroll(event), cx);
        })
    }

    /// The buttons beside the list go on by one percent. The window waits for
    /// the last click, so they stay under the pointer.
    async fn size_buttons(&self, cx: &mut AsyncApp) -> Check {
        self.overlay("size-preferences", cx, |workspace, window, cx| {
            workspace.show_sheet(Sheet::Preferences, window, cx);
        })
        .await?;
        for _ in 0..3 {
            self.update(cx, |workspace, window, cx| {
                workspace.update(cx, |workspace, cx| workspace.step_size(true, window, cx));
            })?;
        }
        self.draws_at(100, cx)?;
        ensure(
            scale::choice() == Size::Percent(103),
            "three steps are not 3",
        )?;
        Self::after(cx, 450).await;
        self.arrives(cx).await?;
        self.draws_at(103, cx)?;
        self.key("escape", cx).await?;
        self.pick(Size::Percent(100), cx).await
    }

    /// A screen with another scale of Windows: the size goes on top of it.
    async fn size_of_windows(&self, number: isize, cx: &mut AsyncApp) -> Check {
        self.pick(Size::Percent(128), cx).await?;
        let real = self.update(cx, |_, window, _| window.scale_factor() / scale::factor())?;
        let real = (real * 100.0).round() as u32;
        raw::to_scale(number, 150);
        self.settled(cx).await?;
        self.draws_at(192, cx)?;
        raw::to_scale(number, real);
        self.settled(cx).await?;
        self.draws_at(real * 128 / 100, cx)?;
        // The saved place of the window does not depend on the size.
        let own = self.update(cx, |_, window, _| Place::of(window))?;
        self.pick(Size::Percent(100), cx).await?;
        let place = self.update(cx, |_, window, _| Place::of(window))?;
        let (one, other) = (own.bounds.size, place.bounds.size);
        near(one.width.into(), other.width.into(), "the saved width")?;
        near(one.height.into(), other.height.into(), "the saved height")
    }

    /// The text field keeps its focus, its caret, and what comes next.
    async fn size_while_writing(&self, cx: &mut AsyncApp) -> Check {
        self.open_sample(cx).await?;
        let editor = self.editor(cx)?;
        self.show_personal(&editor, "size-form", cx).await?;
        let state = self.first_name(&editor, cx)?;
        let state = state.ok_or("the form has no first name")?;
        self.type_text(&editor, "Maria", cx)?;
        self.update(cx, |_, window, cx| {
            state.update(cx, |state, cx| state.focus(window, cx));
        })?;
        self.key("home", cx).await?;
        for (key, percent) in [
            ("ctrl-=", 110),
            ("ctrl-=", 125),
            ("ctrl-0", 0),
            ("ctrl--", 0),
        ] {
            self.key(key, cx).await?;
            self.arrives(cx).await?;
            ensure(
                percent == 0 || scale::percent() == percent,
                "a key did not reach the size from a field",
            )?;
        }
        self.pick(Size::Percent(128), cx).await?;
        self.type_fast("Ana ", cx)?;
        self.settled(cx).await?;
        let name = self.update(cx, |_, _, cx| state.read(cx).value())?;
        ensure(name == "Ana Maria", &format!("the caret moved: {name}"))
    }

    /// Every page at the sizes of two screens, to look at. It is not in the
    /// whole test, because it only draws.
    pub(super) async fn size_pictures(&self, cx: &mut AsyncApp) -> Check {
        self.update(cx, |_, window, _| {
            scale::choose(Size::Percent(100));
            scale::install(window);
        })?;
        self.open_sample(cx).await?;
        let number = self.number(cx)?;
        for (width, height) in [(1920, 1080), (2560, 1440)] {
            for percent in [100, 125, 128, 150] {
                self.pick(Size::Percent(100), cx).await?;
                size_hidden(number, width + FRAME.0, height + FRAME.1)?;
                Self::after(cx, 100).await;
                self.pick(Size::Percent(percent), cx).await?;
                let name = |page: &str| format!("at-{height}-{percent}-{page}");
                for (page, label) in [
                    (Page::Editor, "editor"),
                    (Page::Library, "library"),
                    (Page::Templates, "templates"),
                    (Page::Tracker, "tracker"),
                ] {
                    self.overlay(&name(label), cx, |workspace, window, cx| match page {
                        Page::Editor => {
                            let id = workspace.library.read(cx).resumes()[0].id.clone();
                            workspace.open(&id, window, cx);
                        }
                        Page::Templates => workspace.show_templates(window, cx),
                        Page::Tracker => workspace.show_tracker(window, cx),
                        _ => workspace.close(window, cx),
                    })
                    .await?;
                }
                self.overlay(&name("split"), cx, |workspace, window, cx| {
                    workspace.show_templates(window, cx);
                    let look = lanjut_core::presets::all().next();
                    workspace.update_templates(cx, |view, cx| view.pick(look, cx));
                })
                .await?;
                self.overlay(&name("create"), cx, |workspace, window, cx| {
                    workspace.close(window, cx);
                    workspace.create(Start::Sample, None, None, window, cx);
                })
                .await?;
                self.overlay(&name("preferences"), cx, |workspace, window, cx| {
                    workspace.show_sheet(Sheet::Preferences, window, cx);
                })
                .await?;
                self.update(cx, |workspace, window, cx| {
                    workspace.update(cx, |workspace, cx| workspace.close_sheet(window, cx));
                })?;
                Self::after(cx, 400).await;
            }
        }
        Ok(())
    }
}
