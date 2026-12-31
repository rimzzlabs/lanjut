//! Tells macOS which menu lists the windows. GPUI does it only for a menu with
//! the English name "Window", and the names here follow the language.

use std::ffi::{CStr, c_void};
use std::ptr;

type Object = *mut c_void;

#[allow(unsafe_code)]
#[link(name = "AppKit", kind = "framework")]
unsafe extern "C" {
    /// The running app, and nothing in a test. A call to nothing gives nothing.
    static NSApp: Object;
}

#[allow(unsafe_code)]
#[link(name = "objc")]
unsafe extern "C" {
    fn sel_registerName(name: *const std::ffi::c_char) -> *const c_void;
    fn objc_msgSend();
}

type Get = unsafe extern "C" fn(Object, *const c_void) -> Object;
type Set = unsafe extern "C" fn(Object, *const c_void, Object);

#[allow(unsafe_code)]
fn get(from: Object, name: &CStr) -> Object {
    // SAFETY: each name here takes nothing and gives an object that lives on.
    unsafe {
        let call = std::mem::transmute::<unsafe extern "C" fn(), Get>(objc_msgSend);
        call(from, sel_registerName(name.as_ptr()))
    }
}

/// The last menu of the bar. Call it after each change of the menus.
#[allow(unsafe_code)]
pub fn know() {
    // SAFETY: AppKit fills it before the app runs, and only the main thread
    // changes the menus.
    let app = unsafe { ptr::read(&raw const NSApp) };
    let items = get(get(app, c"mainMenu"), c"itemArray");
    let menu = get(get(items, c"lastObject"), c"submenu");
    if menu.is_null() {
        return;
    }
    // SAFETY: the call takes a menu, and the app holds on to it.
    unsafe {
        let call = std::mem::transmute::<unsafe extern "C" fn(), Set>(objc_msgSend);
        call(app, sel_registerName(c"setWindowsMenu:".as_ptr()), menu);
    }
}
