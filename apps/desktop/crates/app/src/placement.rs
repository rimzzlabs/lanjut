//! Where the window is on the screen, over a restart, and its first moment: it
//! shows only when it is drawn, so no empty window flashes.

use std::time::Duration;

use gpui::{
    AnyWindowHandle, App, Bounds, Hsla, Pixels, TitlebarOptions, Window, WindowBounds,
    WindowOptions, point, px, size,
};
use serde_json::{Map, Value, json};

use crate::copy;
#[cfg(target_os = "linux")]
use crate::linux::cloak;
#[cfg(target_os = "linux")]
pub use crate::linux::tint;
#[cfg(target_os = "macos")]
use crate::mac::cloak;
#[cfg(target_os = "macos")]
pub use crate::mac::tint;

pub const SETTING: &str = "window";
const WIDTH: f32 = 1440.0;
const HEIGHT: f32 = 900.0 + crate::titlebar::STRIP;
pub const LEAST: (f32, f32) = (900.0, 600.0);
/// A window that could not draw shows after this long all the same.
const LATEST: Duration = Duration::from_millis(1500);

/// The place that a window had, and whether it filled the screen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    pub bounds: Bounds<Pixels>,
    pub maximized: bool,
    /// Whether the app drew a shadow around it, as on most Linux desktops. The
    /// bounds are without it.
    pub shadow: bool,
}

impl Place {
    pub fn read(settings: &Map<String, Value>) -> Option<Self> {
        let saved = settings.get(SETTING)?;
        let number = |key: &str| {
            let number = saved.get(key)?.as_f64()? as f32;
            number.is_finite().then(|| px(number))
        };
        Some(Self {
            bounds: Bounds::new(
                point(number("x")?, number("y")?),
                size(number("width")?, number("height")?),
            ),
            maximized: saved.get("maximized").and_then(Value::as_bool) == Some(true),
            shadow: saved.get("shadow").and_then(Value::as_bool) == Some(true),
        })
    }

    pub fn of(window: &Window) -> Self {
        let (bounds, maximized) = match window.window_bounds() {
            WindowBounds::Maximized(bounds) => (bounds, true),
            WindowBounds::Windowed(bounds) | WindowBounds::Fullscreen(bounds) => (bounds, false),
        };
        // In the points of Windows, so it does not depend on the UI size.
        let bounds = bounds.map(|side| side * crate::scale::factor());
        #[cfg(target_os = "linux")]
        let (bounds, shadow) = crate::linux::place_of(bounds, window);
        #[cfg(not(target_os = "linux"))]
        let shadow = false;
        Self {
            bounds,
            maximized,
            shadow,
        }
    }

    pub fn write(&self) -> Value {
        let number = |at: Pixels| f64::from(f32::from(at).round());
        let mut place = json!({
            "x": number(self.bounds.origin.x),
            "y": number(self.bounds.origin.y),
            "width": number(self.bounds.size.width),
            "height": number(self.bounds.size.height),
            "maximized": self.maximized,
        });
        if self.shadow {
            place["shadow"] = true.into();
        }
        place
    }
}

/// The place for a new window. The saved one counts while its middle is on a
/// screen. Else the window keeps its size, as far as the first screen has room,
/// and goes to the middle of it. `screens` are the parts without the taskbar,
/// and `ui` is the size of the interface.
pub fn place(saved: Option<Place>, screens: &[Bounds<Pixels>], ui: f32) -> Place {
    let least = size(px(LEAST.0), px(LEAST.1));
    let wanted = saved.map_or(size(px(WIDTH * ui), px(HEIGHT * ui)), |saved| {
        saved.bounds.size
    });
    let wanted = wanted.max(&least);
    let maximized = saved.is_some_and(|saved| saved.maximized);
    let shadow = saved.map_or(cfg!(target_os = "linux"), |saved| saved.shadow);
    let at = |bounds| Place {
        bounds,
        maximized,
        shadow,
    };
    if let Some(saved) = saved
        && screens
            .iter()
            .any(|screen| screen.contains(&saved.bounds.center()))
    {
        return at(Bounds::new(saved.bounds.origin, wanted));
    }
    let Some(screen) = screens.first() else {
        return at(Bounds::new(point(px(0.0), px(0.0)), wanted));
    };
    let fits = wanted.min(&screen.size);
    let left = (screen.size.width - fits.width) / 2.0;
    let top = (screen.size.height - fits.height) / 2.0;
    let origin = screen.origin + point(left, top);
    at(Bounds::new(origin, fits))
}

/// A window with its own title bar. It opens hidden, and `reveal` shows it.
pub fn options(saved: Option<Place>, cx: &App) -> WindowOptions {
    let first = cx.primary_display();
    let mut displays = cx.displays();
    let first = first.map(|display| display.id());
    displays.sort_by_key(|display| Some(display.id()) != first);
    let screens: Vec<_> = displays
        .iter()
        .map(|display| display.visible_bounds())
        .collect();
    let place = place(saved, &screens, crate::scale::of_first_screen());
    #[cfg(not(target_os = "linux"))]
    let (bounds, least) = (place.bounds, LEAST);
    #[cfg(target_os = "linux")]
    let (bounds, least) = (
        crate::linux::around(place.bounds, place.shadow, cx),
        crate::linux::least(cx),
    );
    let center = place.bounds.center();
    let display = displays
        .iter()
        .find(|display| display.bounds().contains(&center));
    WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        window_min_size: Some(size(px(least.0), px(least.1))),
        titlebar: Some(TitlebarOptions {
            title: Some(copy::APP.into()),
            appears_transparent: true,
            traffic_light_position: crate::titlebar::lights(),
        }),
        // Only macOS reads it. Else it takes the clicks on the bar of the page.
        app_owns_titlebar_drag: true,
        focus: false,
        show: false,
        display_id: display.map(|display| display.id()),
        #[cfg(target_os = "linux")]
        app_id: Some(crate::linux::APP_ID.into()),
        #[cfg(not(target_os = "linux"))]
        app_id: Some("Lanjut".into()),
        #[cfg(target_os = "linux")]
        window_decorations: Some(gpui::WindowDecorations::Client),
        ..WindowOptions::default()
    }
}

pub fn number(window: &Window) -> Option<isize> {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    match HasWindowHandle::window_handle(window).ok()?.as_raw() {
        RawWindowHandle::Win32(handle) => Some(handle.hwnd.get()),
        _ => None,
    }
}

/// A cloaked window is open and draws, but nobody sees it.
#[cfg(windows)]
#[allow(unsafe_code)] // A call to Windows, with the handle of an open window.
fn cloak(number: isize, on: bool) {
    use windows::Win32::Foundation::HWND;
    use windows::Win32::Graphics::Dwm::{DWMWA_CLOAK, DwmSetWindowAttribute};
    use windows::core::BOOL;
    let on = BOOL::from(on);
    let bytes = std::mem::size_of::<BOOL>() as u32;
    let slot = (&raw const on).cast();
    let done = unsafe { DwmSetWindowAttribute(HWND(number as *mut _), DWMWA_CLOAK, slot, bytes) };
    // Without it the window only shows a little too early.
    done.ok();
}

/// The color that Windows fills new room with while the window grows.
#[cfg(windows)]
#[allow(unsafe_code)] // Calls to Windows, with the handle of an open window.
pub fn tint(window: &Window, color: Hsla) {
    use windows::Win32::Foundation::{COLORREF, HWND};
    use windows::Win32::Graphics::Gdi::{CreateSolidBrush, DeleteObject, HGDIOBJ};
    use windows::Win32::UI::WindowsAndMessaging::{GCLP_HBRBACKGROUND, SetClassLongPtrW};
    let Some(number) = number(window) else {
        return;
    };
    let color = color.to_rgb();
    let part = |value: f32, at: u32| ((value * 255.0).round() as u32) << at;
    let color = COLORREF(part(color.r, 0) | part(color.g, 8) | part(color.b, 16));
    unsafe {
        let brush = CreateSolidBrush(color).0 as isize;
        let old = SetClassLongPtrW(HWND(number as *mut _), GCLP_HBRBACKGROUND, brush);
        // The class owns its brush, and this one is no longer in it.
        if old != 0 {
            DeleteObject(HGDIOBJ(old as *mut _)).ok().ok();
        }
    }
}

/// Opens the window behind a cloak, and takes that away as soon as the first
/// frames are drawn in the final size.
pub fn reveal(maximized: bool, window: &mut Window, cx: &App) {
    let Some(number) = number(window) else {
        #[cfg(target_os = "macos")]
        crate::mac::come_to_front(maximized, window, cx);
        #[cfg(target_os = "linux")]
        crate::linux::come_to_front(maximized, window);
        window.activate_window();
        return;
    };
    cloak(number, true);
    if maximized {
        window.zoom_window();
    }
    window.activate_window();
    show_after(3, maximized, number, window);
    let handle: AnyWindowHandle = window.window_handle();
    cx.spawn(async move |cx| {
        cx.background_executor().timer(LATEST).await;
        handle.update(cx, |_, _, _| cloak(number, false)).ok();
    })
    .detach();
}

fn show_after(frames: usize, maximized: bool, number: isize, window: &Window) {
    window.on_next_frame(move |window, _| {
        let is_ready = window.is_maximized() == maximized && crate::scale::is_settled();
        if frames == 0 && is_ready {
            cloak(number, false);
        } else {
            window.refresh();
            show_after(frames.saturating_sub(1), maximized, number, window);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(x: f32, y: f32, width: f32, height: f32) -> Bounds<Pixels> {
        Bounds::new(point(px(x), px(y)), size(px(width), px(height)))
    }

    fn saved(bounds: Bounds<Pixels>) -> Option<Place> {
        Some(Place {
            bounds,
            maximized: true,
            shadow: false,
        })
    }

    #[test]
    fn a_first_window_is_in_the_middle_of_the_first_screen() {
        let screens = [
            at(0.0, 0.0, 1920.0, 1040.0),
            at(1920.0, 0.0, 1920.0, 1040.0),
        ];
        let place = place(None, &screens, 1.0);
        assert_eq!(
            place.bounds,
            at(240.0, (1040.0 - HEIGHT) / 2.0, 1440.0, HEIGHT)
        );
        assert!(!place.maximized);
    }

    #[test]
    fn a_small_screen_gets_a_window_that_fits() {
        let place = place(None, &[at(0.0, 0.0, 1366.0, 728.0)], 1.0);
        assert_eq!(place.bounds, at(0.0, 0.0, 1366.0, 728.0));
    }

    #[test]
    fn a_first_window_has_the_same_room_at_another_size() {
        let place = place(None, &[at(0.0, 0.0, 2560.0, 1400.0)], 1.25);
        assert_eq!(
            place.bounds,
            at(380.0, (1400.0 - 1.25 * HEIGHT) / 2.0, 1800.0, 1.25 * HEIGHT)
        );
    }

    #[test]
    fn a_saved_place_stays_on_its_screen() {
        let screens = [
            at(0.0, 0.0, 1920.0, 1040.0),
            at(-1920.0, 0.0, 1920.0, 1040.0),
        ];
        let before = at(-1700.0, 40.0, 1200.0, 800.0);
        let place = place(saved(before), &screens, 1.28);
        assert_eq!(place.bounds, before);
        assert!(place.maximized);
    }

    #[test]
    fn a_window_of_a_screen_that_is_gone_comes_to_the_first_one() {
        let place = place(
            saved(at(-1700.0, 40.0, 1200.0, 800.0)),
            &[at(0.0, 0.0, 1920.0, 1040.0)],
            1.0,
        );
        assert_eq!(place.bounds, at(360.0, 120.0, 1200.0, 800.0));
    }

    #[test]
    fn a_place_reads_back_as_it_was_written() {
        let place = Place {
            bounds: at(-8.0, 12.0, 1200.0, 800.0),
            maximized: true,
            shadow: false,
        };
        let mut settings = Map::new();
        for shadow in [false, true] {
            let place = Place { shadow, ..place };
            settings.insert(SETTING.into(), place.write());
            assert_eq!(Place::read(&settings), Some(place));
        }
        settings.insert(SETTING.into(), json!({ "x": 1, "y": "a" }));
        assert_eq!(Place::read(&settings), None);
    }
}
