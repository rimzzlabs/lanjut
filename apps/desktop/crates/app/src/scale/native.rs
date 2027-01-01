//! The part of the size that talks to Windows. GPUI takes the pixels of a
//! point from the message that a window gets when its screen has another
//! scale. The window here sends that message to itself, and puts the size of
//! the interface into each one that Windows sends.

#![allow(unsafe_code)] // Calls to Windows, with the handle of the open window.

use std::cell::Cell;

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    ClientToScreen, GetMonitorInfoW, HMONITOR, MONITOR_DEFAULTTONEAREST, MONITOR_DEFAULTTOPRIMARY,
    MONITORINFO, MonitorFromPoint, MonitorFromWindow,
};
use windows::Win32::UI::HiDpi::{GetDpiForMonitor, GetDpiForWindow, MDT_EFFECTIVE_DPI};
use windows::Win32::UI::Shell::{DefSubclassProc, RemoveWindowSubclass, SetWindowSubclass};
use windows::Win32::UI::WindowsAndMessaging::{
    GetClientRect, GetWindowRect, IsIconic, IsZoomed, MINMAXINFO, PostMessageW, SIZE_MAXIMIZED,
    SIZE_MINIMIZED, SIZE_RESTORED, SWP_FRAMECHANGED, SWP_NOMOVE, SWP_NOSIZE, SendMessageW,
    WINDOWPOS, WM_APP, WM_DISPLAYCHANGE, WM_DPICHANGED, WM_GETMINMAXINFO, WM_MOVE, WM_NCDESTROY,
    WM_SIZE, WM_WINDOWPOSCHANGING,
};

use super::{Choice, Screen};
use crate::placement::LEAST;

/// Whether the window can draw with another size. Where it cannot, nothing
/// offers one, and a saved size stays as it is.
pub const CAN_RESIZE: bool = true;

const ID: usize = 0x4c61;
/// The window looks again at the size that it should have.
const LOOK: u32 = WM_APP + 0x51;
const PLAIN: u32 = 96;

#[derive(Clone, Copy, Default)]
struct State {
    choice: Choice,
    /// What the window draws with now, and what Windows has for its screen.
    dpi: u32,
    of_windows: u32,
    screen: isize,
    /// The message on its way is from here, so it holds the right size.
    own: bool,
    /// The window keeps its place, whatever GPUI asks for.
    held: bool,
    /// The window was minimized when its size changed.
    waits: bool,
}

thread_local! {
    static STATE: Cell<State> = const {
        Cell::new(State {
            choice: Choice::Automatic,
            dpi: PLAIN,
            of_windows: PLAIN,
            screen: 0,
            own: false,
            held: false,
            waits: false,
        })
    };
}

fn state() -> State {
    STATE.get()
}

fn change(act: impl FnOnce(&mut State)) {
    let mut state = STATE.get();
    act(&mut state);
    STATE.set(state);
}

pub fn choice() -> Choice {
    state().choice
}

pub fn choose(choice: Choice) {
    change(|state| state.choice = choice);
}

/// The size that the choice gives on the screen of the window.
pub fn percent() -> u32 {
    percent_of(choice())
}

pub fn percent_of(choice: Choice) -> u32 {
    let of_window = HMONITOR(state().screen as *mut _);
    let screen = read(of_window).or_else(|| read(first())).map(|it| it.0);
    screen.map_or(100, |screen| choice.on(screen))
}

pub fn of_first_screen() -> f32 {
    let screen = read(first()).map(|it| it.0);
    screen.map_or(1.0, |screen| choice().on(screen) as f32 / 100.0)
}

/// How much larger the window draws than Windows asks for.
pub fn factor() -> f32 {
    state().dpi as f32 / state().of_windows as f32
}

/// The pixels that the window draws for each point.
pub fn pixels() -> f32 {
    state().dpi as f32 / PLAIN as f32
}

/// Whether the window draws with the size that it should have.
pub fn is_settled() -> bool {
    let state = state();
    state.screen == 0 || state.dpi == wanted(state.of_windows, percent())
}

fn wanted(of_windows: u32, percent: u32) -> u32 {
    (of_windows as f32 * percent as f32 / 100.0).round() as u32
}

fn first() -> HMONITOR {
    unsafe { MonitorFromPoint(POINT::default(), MONITOR_DEFAULTTOPRIMARY) }
}

fn screen_of(window: HWND) -> HMONITOR {
    unsafe { MonitorFromWindow(window, MONITOR_DEFAULTTONEAREST) }
}

/// A screen, and the part of it that windows can take.
fn read(monitor: HMONITOR) -> Option<(Screen, RECT)> {
    if monitor.is_invalid() {
        return None;
    }
    let mut info = MONITORINFO {
        cbSize: size_of::<MONITORINFO>() as u32,
        ..MONITORINFO::default()
    };
    let (mut dpi, mut same) = (0, 0);
    unsafe {
        GetMonitorInfoW(monitor, &raw mut info).ok().ok()?;
        GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &raw mut dpi, &raw mut same).ok()?;
    }
    let all = info.rcMonitor;
    let screen = Screen {
        width: (all.right - all.left) as f32,
        height: (all.bottom - all.top) as f32,
        scale: dpi.max(1) as f32 / PLAIN as f32,
    };
    Some((screen, info.rcWork))
}

pub fn install(number: isize) {
    let window = HWND(number as *mut _);
    let dpi = unsafe { GetDpiForWindow(window) }.max(1);
    let done = unsafe { SetWindowSubclass(window, Some(hear), ID, 0) };
    if done.as_bool() {
        change(|state| {
            state.dpi = dpi;
            state.of_windows = dpi;
            state.screen = screen_of(window).0 as isize;
        });
        ask(number);
    }
}

/// GPUI hears of the new size at once, so it must not be busy. The message
/// waits until the window is free.
pub fn ask(number: isize) {
    let window = HWND(number as *mut _);
    if state().screen != 0 {
        unsafe { PostMessageW(Some(window), LOOK, WPARAM(0), LPARAM(0)) }.ok();
    }
}

fn both(low: i32, high: i32) -> LPARAM {
    LPARAM(((high << 16) | (low & 0xffff)) as isize)
}

/// The least size of a window in pixels, as far as its screen has room.
fn least(dpi: u32, window: HWND) -> Option<(i32, i32)> {
    let (_, room) = read(screen_of(window))?;
    let scale = dpi as f32 / PLAIN as f32;
    let side = |points: f32, room: i32| ((points * scale) as i32).min(room);
    Some((
        side(LEAST.0, room.right - room.left),
        side(LEAST.1, room.bottom - room.top),
    ))
}

/// The place of the window. One that is too small for the new size grows, and
/// stays on its screen.
fn place(window: HWND, dpi: u32) -> Option<RECT> {
    let mut at = RECT::default();
    unsafe { GetWindowRect(window, &raw mut at) }.ok()?;
    let (Some((wide, high)), Some((_, room))) = (least(dpi, window), read(screen_of(window)))
    else {
        return Some(at);
    };
    let (now_wide, now_high) = (at.right - at.left, at.bottom - at.top);
    if now_wide < wide {
        at.left = at.left.min(room.right - wide).max(room.left);
        at.right = at.left + wide;
    }
    if now_high < high {
        at.top = at.top.min(room.bottom - high).max(room.top);
        at.bottom = at.top + high;
    }
    Some(at)
}

fn look(window: HWND) {
    let screen = screen_of(window);
    change(|state| state.screen = screen.0 as isize);
    if unsafe { IsIconic(window) }.as_bool() {
        return change(|state| state.waits = true);
    }
    let of_windows = unsafe { GetDpiForWindow(window) }.max(1);
    let dpi = wanted(of_windows, percent());
    let before = state().dpi;
    change(|state| {
        state.waits = false;
        state.of_windows = of_windows;
        state.dpi = dpi;
    });
    if before == dpi {
        return;
    }
    let Some(at) = place(window, dpi) else { return };
    let fills = unsafe { IsZoomed(window) }.as_bool();
    change(|state| {
        state.own = true;
        state.held = fills;
    });
    let double = WPARAM((dpi | dpi << 16) as usize);
    unsafe {
        SendMessageW(
            window,
            WM_DPICHANGED,
            Some(double),
            Some(LPARAM((&raw const at) as isize)),
        )
    };
    change(|state| {
        state.own = false;
        state.held = false;
    });
    tell(window);
}

/// Windows says nothing when the pixels of the window stay the same, but its
/// points are others now, so GPUI hears of its size once more.
fn tell(window: HWND) {
    let (mut inside, mut corner) = (RECT::default(), POINT::default());
    let fills = unsafe { IsZoomed(window) }.as_bool();
    let kind = if fills { SIZE_MAXIMIZED } else { SIZE_RESTORED };
    unsafe {
        if !IsIconic(window).as_bool()
            && GetClientRect(window, &raw mut inside).is_ok()
            && ClientToScreen(window, &raw mut corner).as_bool()
        {
            let size = both(inside.right, inside.bottom);
            SendMessageW(window, WM_SIZE, Some(WPARAM(kind as usize)), Some(size));
            SendMessageW(window, WM_MOVE, None, Some(both(corner.x, corner.y)));
        }
    }
}

/// Hears each message of the window before GPUI does.
unsafe extern "system" fn hear(
    window: HWND,
    message: u32,
    mut first: WPARAM,
    second: LPARAM,
    _: usize,
    _: usize,
) -> LRESULT {
    let on = || unsafe { DefSubclassProc(window, message, first, second) };
    match message {
        LOOK => {
            look(window);
            return LRESULT(0);
        }
        WM_DPICHANGED if !state().own => {
            let of_windows = (first.0 & 0xffff).max(1) as u32;
            let screen = screen_of(window).0 as isize;
            change(|state| {
                state.screen = screen;
                state.of_windows = of_windows;
            });
            let dpi = wanted(of_windows, percent());
            change(|state| state.dpi = dpi);
            first = WPARAM((dpi | dpi << 16) as usize);
            let done = unsafe { DefSubclassProc(window, message, first, second) };
            tell(window);
            return done;
        }
        WM_WINDOWPOSCHANGING if state().held => {
            let place = second.0 as *mut WINDOWPOS;
            unsafe {
                (*place).flags |= SWP_NOMOVE | SWP_NOSIZE;
                (*place).flags &= !SWP_FRAMECHANGED;
            }
        }
        WM_GETMINMAXINFO => {
            let done = on();
            // At a large size the least window can be larger than the screen.
            if let Some((_, room)) = read(screen_of(window)) {
                let limits = second.0 as *mut MINMAXINFO;
                unsafe {
                    let least = &mut (*limits).ptMinTrackSize;
                    least.x = least.x.min(room.right - room.left);
                    least.y = least.y.min(room.bottom - room.top);
                }
            }
            return done;
        }
        WM_NCDESTROY => {
            unsafe { RemoveWindowSubclass(window, Some(hear), ID) }
                .ok()
                .ok();
            change(|state| state.screen = 0);
        }
        WM_DISPLAYCHANGE => ask(window.0 as isize),
        WM_MOVE if state().screen != screen_of(window).0 as isize => ask(window.0 as isize),
        WM_SIZE if state().waits && first.0 != SIZE_MINIMIZED as usize => ask(window.0 as isize),
        _ => {}
    }
    on()
}
