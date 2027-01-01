//! Tells macOS which menu lists the windows. GPUI does it only for a menu with
//! the English name "Window", and the names here follow the language. macOS also
//! learns here that the app has a full screen item of its own, and says whether
//! the key of that item repeats.

use std::ptr;

use super::objc::{Object, Pair, Set, class, get, objc_msgSend, sel_registerName, text};

#[allow(unsafe_code)]
#[link(name = "AppKit", kind = "framework")]
unsafe extern "C" {
    /// The running app, and nothing in a test. A call to nothing gives nothing.
    static NSApp: Object;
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

/// Keeps the full screen item of macOS out of the Window menu, which has one in
/// the language of the app. It holds for this run of the app, and nothing is
/// saved. Call it before the first menus.
#[allow(unsafe_code)]
pub fn own_full_screen() {
    // SAFETY: Foundation has these classes, each call has the types of its
    // method, and the settings hold on to what they get.
    unsafe {
        let pair = std::mem::transmute::<unsafe extern "C" fn(), Pair>(objc_msgSend);
        let set = std::mem::transmute::<unsafe extern "C" fn(), Set>(objc_msgSend);
        let usual = pair(
            class(c"NSDictionary"),
            sel_registerName(c"dictionaryWithObject:forKey:".as_ptr()),
            text(c"NO"),
            text(c"NSFullScreenMenuItemEverywhere"),
        );
        let settings = get(class(c"NSUserDefaults"), c"standardUserDefaults");
        set(
            settings,
            sel_registerName(c"registerDefaults:".as_ptr()),
            usual,
        );
    }
}

/// Whether macOS repeats a key that the person still holds down. GPUI does not
/// tell this to an action.
#[allow(unsafe_code)]
pub fn repeats_key() -> bool {
    const KEY_DOWN: usize = 10;
    // SAFETY: AppKit fills it before the app runs, and only the main thread
    // handles events.
    let event = get(unsafe { ptr::read(&raw const NSApp) }, c"currentEvent");
    // Only an event of a key knows whether it repeats. The answer is one byte.
    get(event, c"type") as usize == KEY_DOWN && get(event, c"isARepeat") as usize & 0xff != 0
}
