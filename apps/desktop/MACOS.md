# Lanjut on macOS

This page is for people who build the desktop app on a Mac. The app is made for Windows first, and on
macOS it is a debug build only.

## Build and run

Install [rustup](https://rustup.rs) and the Xcode Command Line Tools. Full Xcode is not necessary,
because the shaders compile when the app starts. Run these in `apps/desktop`:

```bash
cargo build
LANJUT_DATA_DIR="$(mktemp -d)" ./target/debug/lanjut
```

Without `LANJUT_DATA_DIR`, the data is in `~/Library/Application Support/Lanjut`.

## The window

The window has the buttons of macOS, and the app draws none. The bar of the page is at the top edge, and
its empty parts move the window. A double-click there does what the person chose in the system settings.

## What does not work yet

- The UI size is saved, but the window does not change.
- The animation setting "System" does not read "Reduce motion" of macOS.
- Text from another program comes in without its bold, italic, lists, and links.
- The keys are those of Windows, with Ctrl and not Cmd.
- `--smoke-test` and `--measure` stop with an error.

The macOS code is in `mac.rs`, `scale/native_mac.rs`, and `smoke_mac.rs`, in `crates/app/src`.
