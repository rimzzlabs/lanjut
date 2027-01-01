//! Tells the installer that the app runs. The installer then asks the person to
//! close Lanjut, so that Lanjut can save and ask first.

use windows::Win32::System::Threading::CreateMutexW;
use windows::core::HSTRING;

/// The installer waits until no program holds it (`installer/lanjut.iss`).
const MUTEX: &str = "org.lanjut.desktop";
/// Another name, for the tests of the installer.
const OTHER: &str = "LANJUT_MUTEX";

/// Windows lets go of the mutex when the program ends, and not before.
#[allow(unsafe_code)] // A call to Windows that makes one named object.
pub fn tell() {
    let name = std::env::var(OTHER).unwrap_or_else(|_| MUTEX.into());
    // Without the mutex the app works, and the installer still finds the files
    // in use.
    unsafe { CreateMutexW(None, false, &HSTRING::from(name)) }.ok();
}
