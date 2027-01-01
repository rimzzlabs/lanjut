# Lanjut on Linux

This page is for the person or the agent who goes on with the desktop app on Linux. Today the app
only builds and starts there. Nothing is released, and nobody tested it on a real screen or a real
graphics card: all that works here comes from containers on GitHub with a virtual screen and a
software driver.

## Build, test, and start on Ubuntu

Install [rustup](https://rustup.rs). It reads the version from `rust-toolchain.toml`. Then install
the packages:

```bash
sudo apt-get install build-essential git pkg-config libfontconfig-dev libwayland-dev \
  libx11-xcb-dev libxcb1-dev libxkbcommon-dev libxkbcommon-x11-dev \
  libvulkan1 mesa-vulkan-drivers libegl1 libgl1-mesa-dri xdg-desktop-portal
```

A desktop such as GNOME has the last line already. The file dialogs need `xdg-desktop-portal` and the
part of it for the desktop, such as `xdg-desktop-portal-gnome`.

Run these in `apps/desktop`:

```bash
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace --no-fail-fast
cargo build
cargo run -p lanjut-core --example invented -- /tmp/lanjut-try
LANJUT_DATA_DIR=/tmp/lanjut-try ./target/debug/lanjut
```

- The fifth command makes two invented résumés. Without `LANJUT_DATA_DIR`, the data is in
  `$XDG_DATA_HOME/Lanjut`, or else in `~/.local/share/Lanjut`.
- Run the tests as a person and not as root. One test closes a folder for writes, and root can still
  write there.
- To take X11 in a Wayland session, start the app with `WAYLAND_DISPLAY=` (empty).
- Do not use `--features smoke`. The smoke test calls Windows.

`.github/workflows/desktop-linux.yml` does the same on each push to `frontend/desktop-linux-base`, and
then starts one program on five systems with `scripts/linux-start.sh`. It builds on Ubuntu 22.04,
because a program needs the glibc of its build or a newer one (2.35 today).

## What works

Checked in the containers, in X11, in X11 with OpenGL, and in Wayland (sway):

| System                     | X11              | X11 with OpenGL | Wayland |
| -------------------------- | ---------------- | --------------- | ------- |
| Ubuntu 22.04 (Mesa 23.2)   | **Black window** | Works           | Works   |
| Ubuntu 24.04 (Mesa 25.2)   | Works            | Works           | Works   |
| Debian 13 (Mesa 25.0)      | Works            | Works           | Works   |
| Fedora, latest (Mesa 26.3) | Works            | Works           | Works   |
| Arch (Mesa 26.3)           | Works            | Works           | Works   |

"Works" means: the window opens, the library draws with its English and Chinese text, and the app ends
without an error when the system closes the window. On X11, a click also opens a résumé in the editor
before the close. On Wayland that click does nothing in the container, so there the close has only the
library on the screen.

The lint and all tests pass on Linux too.

Written for Linux, and not tried in a real window: the message when a file dialog does not open.

## What does not work

| Part                     | Today                                                                                                                                                                                        |
| ------------------------ | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Window buttons           | The app draws its three buttons, and they do nothing. GPUI reads `window_control_area` on Windows only                                                                                       |
| Drag of the window       | The strip at the top does not move the window, for the same reason                                                                                                                           |
| Frame                    | sway and X11 draw a title bar over the strip, so two sets of buttons show. From the source, GNOME on Wayland draws none, and then no button works                                            |
| Paste and copy of format | Plain text only. GPUI 0.3.0 has no `text/html` on Linux (`linux::clipboard_html` gives nothing)                                                                                              |
| UI size                  | Hidden, as on macOS (`scale/native_linux.rs`)                                                                                                                                                |
| Reduced motion           | The app does not read the setting of the desktop, so "System" shows every motion                                                                                                             |
| Older résumés            | The note about the older Lanjut does not show: `old_lanjut.rs` knows only the folders of Windows and macOS. Lanjut 1.8 had a `.deb`, an `.rpm`, and an AppImage, so a Linux folder can exist |
| No font on the system    | The app ends with a panic in `gpui_component::init`. A package needs a font as a dependency (seen on Arch without `ttf-dejavu`)                                                              |

Nobody tested: a real graphics card, GNOME, KDE, fractional scaling, two screens, the file dialogs,
an input method, copy and paste, the keys, Mint, and how fast the app is.

## Open faults

On Ubuntu 22.04, the window stays black on X11 with the Vulkan software driver (Mesa 23.2), also after
30 seconds. `vkcube` draws on the same screen with the same driver, so the driver is not broken as a
whole. OpenGL and Wayland are right there. The cause is open. A real graphics card uses another driver,
so look there first. Until then, this one job on GitHub fails.

On Arch with X11, the first window was taller than the screen, so its lower edge was cut. The cause is
open (`placement.rs`).

## Next steps, in this order

1. Look at the app on the real Ubuntu, in Wayland and in X11, and correct the table above.
2. One title bar. Ask for the frame of the app: `window_decorations: Some(WindowDecorations::Client)` in
   `placement.rs`, on Linux only. The root of gpui-component then draws a shadow and a border, and it
   resizes at the edges. X11 without a compositor keeps the frame of the system.
3. The drag, in `moves` of `titlebar.rs`, beside the branch of macOS: `start_window_move` on a press
   that moves, `zoom_window` on a double-click, `show_window_menu` on a right-click.
4. The buttons, in `button` of `titlebar.rs`: `minimize_window`, `zoom_window`, and
   `Workspace::ask_to_close`, which saves and asks. `window_controls()` says what the system can do.
   Draw no buttons while the system keeps its own frame.
5. The shadow takes 20 points at each side of the window. Each file that uses `viewport_size()` takes
   it for the visible window, so sheets, dialogs, toasts, and tours are then in the wrong place. The
   saved size in `placement.rs` must not grow by the shadow at each start.
6. The side and the order of the buttons that the desktop wants (`cx.button_layout()`).
7. Copy and paste with format, in `linux.rs` and `linux/`.
8. Packages, all from one build: `.deb`, then `.rpm`, then AUR. The program and the package are
   `lanjut-desktop`, because the older app has the package name `lanjut`. People see "Lanjut Desktop".

The parts for Linux are in `crates/app/src/linux.rs`, `linux/`, and `scale/native_linux.rs`. The shared
files have only short `cfg(target_os = "linux")` lines. Keep it so, because the same files build on
Windows and macOS.

## Faults of GPUI to test first

[Issue 1075](https://github.com/zed-industries/gpui/issues/1075) is open. GPUI holds a lock while it
calls the app, and a second call in that time is a panic:

- A frame that sets a close handler, on Wayland. The app had this. `linux::on_close` now waits for the
  end of the frame.
- A close handler that removes the window or sets a callback by itself. Ours only saves, asks, and sets
  a flag. Nobody tested a close while a question is open.
- An observer of the button layout that asks the app for something. Step 6 needs this: wait for the end
  of the update first.

## Order of the distributions

1. Ubuntu
2. Debian and Linux Mint, with the same `.deb`
3. Fedora, with an `.rpm`
4. Arch, with a package in the AUR
