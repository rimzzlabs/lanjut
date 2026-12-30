//! The size of a window that never shows.

use super::*;

pub fn window_number(window: &Window) -> Check<isize> {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    match HasWindowHandle::window_handle(window)
        .map_err(text)?
        .as_raw()
    {
        RawWindowHandle::Win32(handle) => Ok(handle.hwnd.get()),
        _ => Err("the window is not a Windows window".into()),
    }
}

/// Gives the hidden window the size of a real one. GPUI sets the size of a
/// window only when it first shows, and its own resize would activate it. Call
/// it outside an update, because GPUI hears of the new size at once.
#[allow(unsafe_code)] // A call to Windows, with the handle of an open window.
pub fn size_hidden(number: isize, width: i32, height: i32) -> Check {
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::WindowsAndMessaging::{
        SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOZORDER, SetWindowPos,
    };
    let handle = HWND(number as *mut _);
    let flags = SWP_NOACTIVATE | SWP_NOMOVE | SWP_NOZORDER;
    unsafe { SetWindowPos(handle, None, 0, 0, width, height, flags) }.map_err(text)
}

impl Smoke {
    /// Gives the window its size and the light theme.
    pub(super) async fn prepare(&self, cx: &mut AsyncApp) -> Check {
        let number = self.update(cx, |_, window, _| window_number(window))??;
        size_hidden(number, WIDTH, HEIGHT)?;
        cx.background_executor()
            .timer(Duration::from_millis(100))
            .await;
        let width = self.update(cx, |_, window, _| window.viewport_size().width)?;
        ensure(width > px(600.0), "the hidden window has no room to draw")?;
        self.update(cx, |workspace, window, cx| {
            workspace.update(cx, |workspace, cx| {
                workspace.set_theme(Choice::Light, window, cx);
            });
        })
    }
}
