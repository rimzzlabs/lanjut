//! The smoke test sends messages of Windows to its window, so it does not run
//! on macOS.

pub const SMOKE: &str = "--smoke-test";
pub const MEASURE: &str = "--measure";

pub fn run_all() -> i32 {
    eprintln!("the smoke test runs on Windows only");
    1
}

pub fn run(_: String) -> i32 {
    run_all()
}
