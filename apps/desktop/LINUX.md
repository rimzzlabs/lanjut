# Lanjut on Linux

This page is for the person or the agent who goes on with the desktop app on Linux. Nothing is
released. What works comes from three places: containers on GitHub with a software driver, a first look
by a person on a real Ubuntu, and a test of the window on a screen with no monitor. Each part below
says which one.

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

- The fifth command makes two invented résumés. They come with the animations off, because the pictures
  of the workflow need that. Put `on` after the folder to see the animations:
  `cargo run -p lanjut-core --example invented -- /tmp/lanjut-move on`. Take a new folder for it, because
  the command adds its résumés to what is there. Without `LANJUT_DATA_DIR`, the data is in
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

On a real Ubuntu 26.04 (GNOME, AMD RX 6600 with the RADV driver), a person saw the app open and draw
correctly in Wayland and in X11. That was before the app had a frame of its own. In X11 it then showed
two title bars.

The frame of the app was tested on the same computer, in Wayland and in X11, in a second GNOME Shell 50
with no monitor. A script moved the pointer there and took pictures. Nobody tried it by hand yet:

| Part                | What the test showed                                                                                                                                                                                                  |
| ------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Title bar           | One strip with one set of buttons                                                                                                                                                                                     |
| Drag                | The strip, the bar of the page, and the brand move the window. A press on a control does not. A drag to the top or to a side of the screen fills it or half of it, and a drag away from there gives the old size back |
| Double-click, menu  | A double-click on the strip fills the screen, and a second one goes back. A right-click shows the menu of the window at the pointer                                                                                   |
| Buttons             | Minimize, maximize, restore, and close. With an edit that the app cannot save, close asks first. A second close, by the button or by the system, is safe while the question is open                                   |
| Resize              | At the right edge, at the lower edge, at the upper left corner, and at the free edge of a window on one half of the screen. The least size is 900 by 600 without the shadow                                           |
| Saved place         | The size stays the same after many starts. On X11 the position comes back as the desktop wants it, and Wayland gives no position to an app. A window on one half of the screen keeps the place of before              |
| Sheets and the rest | The create sheet, the feedback sheet, dialogs, menus, the settings, a toast, a tour, and the splash are in the right place. On one half of the screen, only the create sheet and the settings were looked at          |

Written for Linux, and not tried in a real window: the message when a file dialog does not open.

## What does not work

| Part                     | Today                                                                                                                                                                                        |
| ------------------------ | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Frame of the system      | Where the system keeps its own frame, as on X11 without a compositor, the strip stays there without buttons, and it is empty. Nobody saw this on a real desktop                              |
| Resize inside the edge   | Over the strip and the sheets, only the outer 4 points of an edge resize the window. gpui-component puts its edge below them                                                                 |
| Paste and copy of format | Plain text only. GPUI 0.3.0 has no `text/html` on Linux (`linux::clipboard_html` gives nothing)                                                                                              |
| UI size                  | Hidden, as on macOS (`scale/native_linux.rs`)                                                                                                                                                |
| Reduced motion           | The app does not read the setting of the desktop, so "System" shows every motion                                                                                                             |
| Older résumés            | The note about the older Lanjut does not show: `old_lanjut.rs` knows only the folders of Windows and macOS. Lanjut 1.8 had a `.deb`, an `.rpm`, and an AppImage, so a Linux folder can exist |
| No font on the system    | The app ends with a panic in `gpui_component::init`. A package needs a font as a dependency (seen on Arch without `ttf-dejavu`)                                                              |

Nobody tested: KDE, fractional scaling, two screens, the file dialogs, an input method, copy and paste,
most of the keys, Mint, and how fast the app is. The frame has had no test on a real screen, on sway, or
with the Ubuntu extensions of GNOME, such as its tiling assistant.

## Open faults

On Ubuntu 22.04, the window stays black on X11 with the Vulkan software driver (Mesa 23.2), also after
30 seconds. `vkcube` draws on the same screen with the same driver, so the driver is not broken as a
whole. OpenGL and Wayland are right there. The cause is open. A real graphics card uses another driver,
so look there first. Until then, this one job on GitHub fails.

On Arch with X11, the first window was taller than the screen, so its lower edge was cut. The cause is
open (`placement.rs`).

## Next steps, in this order

Steps 1 to 5 are done: the look at the real Ubuntu, one title bar, the drag, the buttons, and the
shadow. `docs/decisions.md` says why the app draws its own frame.

6. The side and the order of the buttons that the desktop wants (`cx.button_layout()`).
7. Copy and paste with format, in `linux.rs` and `linux/`.
8. Packages, all from one build: `.deb`, then `.rpm`, then AUR. The program and the package are
   `lanjut-desktop`, because the older app has the package name `lanjut`. People see "Lanjut Desktop".

The parts for Linux are in `crates/app/src/linux.rs`, `linux/`, and `scale/native_linux.rs`. The frame is
`linux/frame.rs`. A shared file never asks `viewport_size()` for the room of the page, because that
counts the shadow too. It asks `visible.rs`. The shared
files have only short `cfg(target_os = "linux")` lines. Keep it so, because the same files build on
Windows and macOS.

## Faults of GPUI to know

[Issue 1075](https://github.com/zed-industries/gpui/issues/1075) is open. GPUI holds a lock while it
calls the app, and a second call in that time is a panic:

- A frame that sets a close handler, on Wayland. The app had this. `linux::on_close` now waits for the
  end of the frame.
- A close handler that removes the window or sets a callback by itself. Ours only saves, asks, and sets
  a flag. A close while a question is open works, in Wayland and in X11.
- An observer of the button layout that asks the app for something. Step 6 needs this: wait for the end
  of the update first.

An X11 window can be on the screen before the desktop hears of its shadow. GNOME then makes the window
larger by the shadow. `linux::frame` says the size of the shadow first, and puts the size back once if
that came too late.

## Order of the distributions

1. Ubuntu
2. Debian and Linux Mint, with the same `.deb`
3. Fedora, with an `.rpm`
4. Arch, with a package in the AUR
