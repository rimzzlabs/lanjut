# Lanjut on Linux

This page is for the person or the agent who goes on with the desktop app on Linux. Nothing is released.
What works comes from three places: containers on GitHub with a software driver, a look by a person on a
real Ubuntu, and tests by a script on a screen with no monitor. Each part below says which one.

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

## The package

Run this from the root of the repository. It needs Docker, Bun, rustup, and the packages of
`pnpm install`, for the licenses:

```bash
bun apps/desktop/scripts/linux-package.ts
```

It makes `apps/desktop/target/package/lanjut-desktop_<version>_amd64.deb`, for Ubuntu 22.04 and newer and
for Debian 13. The first build took about 7 minutes with 12 cores. `--no-build` takes the build that is there.

| To      | Run                                                                   |
| ------- | --------------------------------------------------------------------- |
| Install | `sudo apt install ./lanjut-desktop_<version>_amd64.deb`               |
| Start   | Open "Lanjut Desktop" from the list of apps, or run `lanjut-desktop`  |
| Upgrade | Close the app, then install the `.deb` with the higher version number |
| Remove  | `sudo apt remove lanjut-desktop`                                      |

- The résumés are in `~/.local/share/Lanjut`. The package has no script, so an upgrade and a removal never
  touch them. To take a build with the same version number again, use `sudo apt reinstall` with the file.
- The older Lanjut app has the package `lanjut`, with its own program, entry, icon, and data. Both can be
  installed at the same time.
- The name of the desktop entry, the icon, and the app id of the window are all `lanjut-desktop`
  (`linux::APP_ID`). The desktop finds the name and the icon of a window by it. A test compares them.
- The build runs in a container of Ubuntu 22.04 (`linux/Dockerfile`), as the person and not as root. The
  script stops if the program needs a glibc above 2.35, holds the smoke test, or is not stripped.
- `dpkg-shlibdeps` names the libraries that the program links. `OPENS` in the script names those that it
  opens when it runs: OpenGL, Vulkan, and Wayland. All the names are the same in Ubuntu 22.04, 24.04, and
  26.04 and in Debian 13.
- Nothing is signed or published.

`scripts/test-deb.sh` tests the package in a new container. It installs, starts, upgrades, and removes the
app, also beside the older one. Its first lines show how to run it.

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
correctly in Wayland and in X11. In X11 it showed two title bars then. After the app got a frame of its
own, the person tried the window on the same desktop again and said "good".

The `.deb` was tested in clean containers of Ubuntu 22.04, 24.04, and 26.04 and of Debian 13. It installs
with apt, starts in X11, in X11 with OpenGL, and in Wayland, upgrades, and leaves no file behind. It also
installs beside the older Lanjut 0.26.2, in both orders. The one fault is the black window of the table
above. In GNOME Shell 50, with no monitor, the window belongs to "Lanjut Desktop" in Wayland and in X11,
also with the older app installed. Nobody installed the package on a real desktop yet.

The frame of the app was tested on the same computer, in Wayland and in X11, in a second GNOME Shell 50
with no monitor. A script moved the pointer there and took pictures. The person did not go through this
list one by one:

| Part                | What the test showed                                                                                                                                                                                                  |
| ------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Title bar           | One strip with one set of buttons                                                                                                                                                                                     |
| Drag                | The strip, the bar of the page, and the brand move the window. A press on a control does not. A drag to the top or to a side of the screen fills it or half of it, and a drag away from there gives the old size back |
| Double-click, menu  | A double-click on the strip fills the screen, and a second one goes back. A right-click shows the menu of the window at the pointer                                                                                   |
| Buttons             | Minimize, maximize, restore, and close. With an edit that the app cannot save, close asks first. A second close, by the button or by the system, is safe while the question is open                                   |
| Resize              | At the right edge, at the lower edge, at the upper left corner, and at the free edge of a window on one half of the screen. The least size is 900 by 600 without the shadow                                           |
| Saved place         | The size stays the same after many starts. On X11 the position comes back as the desktop wants it, and Wayland gives no position to an app. A window on one half of the screen keeps the place of before              |
| Sheets and the rest | The create sheet, the feedback sheet, dialogs, menus, the settings, a toast, a tour, and the splash are in the right place. On one half of the screen, only the create sheet and the settings were looked at          |

Copy and paste with format was tested in the same way, with a clipboard of its own. A person then tried paste, copy, cut, and a picture on the real desktop (Ubuntu 26.04, GNOME), with a browser, and all of it worked. What the test showed:

| Part               | What the test showed                                                                                                                                                                                 |
| ------------------ | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Paste              | Bold, italic, a link, and a list come in from Firefox and LibreOffice Writer, in Wayland and in X11. Plain text comes in from GNOME Text Editor (Wayland only). Paste without format gives the words |
| Copy               | Firefox and Writer get bold, italic, the link, and the list, in Wayland and in X11. GNOME Text Editor gets the words (Wayland only)                                                                  |
| In the app         | A copy from a long text keeps its format. A copy from a field of one line has no HTML, also after a copy with format                                                                                 |
| Pictures           | A picture on the clipboard becomes the photo, in Wayland and in X11. A file that is dropped on the window still arrives (Wayland only)                                                               |
| Programs that hang | A paste in a long text stops after 2 seconds, and the next paste works                                                                                                                               |
| The end            | After the app closes, the words of the last copy stay on the clipboard, without their format                                                                                                         |
| No X server        | In GNOME on Wayland, a paste gives the words only                                                                                                                                                    |

Written for Linux, and not tried in a real window: the message when a file dialog does not open.

## What does not work

| Part                            | Today                                                                                                                                                                                        |
| ------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Frame of the system             | Where the system keeps its own frame, as on X11 without a compositor, the strip stays there without buttons, and it is empty. Nobody saw this on a real desktop                              |
| Resize inside the edge          | Over the strip and the sheets, only the outer 4 points of an edge resize the window. gpui-component puts its edge below them                                                                 |
| Paste from a program that hangs | In a field of one line, GPUI reads the clipboard by itself. The window then stands still for 4 seconds in Wayland, and for up to 4 seconds for each type in X11                              |
| UI size                         | Hidden, as on macOS (`scale/native_linux.rs`)                                                                                                                                                |
| Reduced motion                  | The app does not read the setting of the desktop, so "System" shows every motion                                                                                                             |
| Older résumés                   | The note about the older Lanjut does not show: `old_lanjut.rs` knows only the folders of Windows and macOS. Lanjut 1.8 had a `.deb`, an `.rpm`, and an AppImage, so a Linux folder can exist |
| No font on the system           | The app ends with a panic in `gpui_component::init`. The `.deb` depends on one. The next packages need one too (seen on Arch without `ttf-dejavu`)                                           |

Nobody tested: KDE, fractional scaling, two screens, the file dialogs, an input method, most of the
keys, Mint, and how fast the app is. The frame has had no test on sway, or with the Ubuntu extensions of
GNOME, such as its tiling assistant. Copy and paste with format has had no test outside GNOME 50. On
sway and KDE, a paste should take another way than in GNOME, and nobody saw that way work.

## Open faults

On Ubuntu 22.04, the window stays black on X11 with the Vulkan software driver (Mesa 23.2), also after
30 seconds. `vkcube` draws on the same screen with the same driver, so the driver is not broken as a
whole. OpenGL and Wayland are right there. The cause is open. A real graphics card uses another driver,
so look there first. Until then, this one job on GitHub fails.

On Arch with X11, the first window was taller than the screen, so its lower edge was cut. The cause is
open (`placement.rs`).

## Next steps, in this order

These parts are done: the look at the real Ubuntu, one title bar, the drag, the buttons, the shadow, copy and paste with format, and the `.deb`. `docs/decisions.md` says why the app draws its own frame, and how it gets to
the clipboard.

1. The side and the order of the buttons that the desktop wants (`cx.button_layout()`).
2. The next packages: `.rpm`, then AUR. `scripts/linux-package.ts` builds once (`build`) and puts the files of a package in one folder (`stage`). Each format is then one more function beside `deb`.

The parts for Linux are in `crates/app/src/linux.rs`, `linux/`, and `scale/native_linux.rs`. The frame
is `linux/frame.rs`, and the clipboard is `linux/clipboard.rs` with one file for each system. A shared
file never asks `viewport_size()` for the room of the page, because that counts the shadow too. It asks
`visible.rs`. The shared files have only short `cfg(target_os = "linux")` lines. Keep it so, because the
same files build on Windows and macOS.

## Faults of GPUI to know

[Issue 1075](https://github.com/zed-industries/gpui/issues/1075) is open. GPUI holds a lock while it
calls the app, and a second call in that time is a panic:

- A frame that sets a close handler, on Wayland. The app had this. `linux::on_close` now waits for the
  end of the frame.
- A close handler that removes the window or sets a callback by itself. Ours only saves, asks, and sets
  a flag. A close while a question is open works, in Wayland and in X11.
- An observer of the button layout that asks the app for something. The first of the next steps needs
  this: wait for the end of the update first.

An X11 window can be on the screen before the desktop hears of its shadow. GNOME then makes the window
larger by the shadow. `linux::frame` says the size of the shadow first, and puts the size back once if
that came too late.

GNOME tells only one data device of a program what is on the clipboard. A second device that stays takes
this away from GPUI, and then no paste works in the whole app. `linux/clipboard/wayland.rs` makes a
device for each copy and each paste, and releases it at once.

## Order of the distributions

1. Ubuntu
2. Debian and Linux Mint, with the same `.deb`
3. Fedora, with an `.rpm`
4. Arch, with a package in the AUR
