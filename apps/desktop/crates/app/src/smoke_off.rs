//! What the exe that people get has in place of the smoke test.

pub const SMOKE: &str = "--smoke-test";
pub const MEASURE: &str = "--measure";

/// `scripts/installer.ts` looks for these words in the exe, and takes no other.
pub fn run_all() -> i32 {
    eprintln!("this build has no smoke test: build it with --features smoke");
    1
}

pub fn run(_: String) -> i32 {
    run_all()
}
