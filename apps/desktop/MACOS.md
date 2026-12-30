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

## The keys

Cmd does what Ctrl does on Windows. The keys are in `keys.rs`, and the bindings are in `main.rs`.

| Keys                            | What they do                                       |
| ------------------------------- | -------------------------------------------------- |
| Cmd+Z, Cmd+Shift+Z or Cmd+Y     | Undo, redo                                         |
| Cmd+S                           | Save                                               |
| Cmd+C, Cmd+X, Cmd+V, Cmd+A      | Copy, cut, paste, select all                       |
| Cmd+Shift+V                     | Paste without the format, in a long text           |
| Cmd+B, Cmd+I, Cmd+K             | Bold, italic, link                                 |
| Option+Left or Right            | Go one word                                        |
| Cmd+Left or Right               | Go to the start or the end of the line             |
| Cmd+Up or Down                  | Go to the start or the end of the text             |
| Option+Backspace, Cmd+Backspace | Delete the word, delete to the start of the line   |
| Cmd+plus, Cmd+minus, Cmd+0      | Larger, smaller, and usual UI size (no effect yet) |
| Option+Shift+Left or Right      | Move a résumé tab that has the focus               |

Shift with a key that moves the caret extends the selection. Option with a letter types a special
character.

## What does not work yet

- The UI size is saved, but the window does not change.
- The animation setting "System" does not read "Reduce motion" of macOS.
- Text from another program comes in without its bold, italic, lists, and links.
- `--smoke-test` and `--measure` stop with an error.

The macOS code is in `mac.rs`, `keys.rs`, `scale/native_mac.rs`, and `smoke_mac.rs`, in `crates/app/src`.
