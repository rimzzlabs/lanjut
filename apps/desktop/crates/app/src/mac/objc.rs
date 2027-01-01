//! The few calls to the objects of macOS that the app makes itself.

use std::ffi::{CStr, c_char, c_void};

pub type Object = *mut c_void;

#[allow(unsafe_code)]
#[link(name = "objc")]
unsafe extern "C" {
    pub fn sel_registerName(name: *const c_char) -> *const c_void;
    pub fn objc_getClass(name: *const c_char) -> Object;
    pub fn objc_msgSend();
}

pub type Get = unsafe extern "C" fn(Object, *const c_void) -> Object;
pub type Set = unsafe extern "C" fn(Object, *const c_void, Object);
pub type Text = unsafe extern "C" fn(Object, *const c_void, *const c_char) -> Object;
pub type Pair = unsafe extern "C" fn(Object, *const c_void, Object, Object) -> Object;

/// Asks an object for something. Nothing gives nothing.
#[allow(unsafe_code)]
pub fn get(from: Object, name: &CStr) -> Object {
    // SAFETY: each name here takes nothing and gives an object that lives on.
    unsafe {
        let call = std::mem::transmute::<unsafe extern "C" fn(), Get>(objc_msgSend);
        call(from, sel_registerName(name.as_ptr()))
    }
}

#[allow(unsafe_code)]
pub fn class(name: &CStr) -> Object {
    // SAFETY: the name ends with a zero, and an unknown one gives nothing.
    unsafe { objc_getClass(name.as_ptr()) }
}

/// A text of macOS.
#[allow(unsafe_code)]
pub fn text(value: &CStr) -> Object {
    // SAFETY: Foundation has the class, and copies the letters.
    unsafe {
        let call = std::mem::transmute::<unsafe extern "C" fn(), Text>(objc_msgSend);
        let make = sel_registerName(c"stringWithUTF8String:".as_ptr());
        call(class(c"NSString"), make, value.as_ptr())
    }
}
