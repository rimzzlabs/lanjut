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

It makes `apps/desktop/target/package/lanjut_<version>_amd64.deb`, for Ubuntu 22.04 and newer and
for Debian 13. The first build took about 7 minutes with 12 cores. `--no-build` takes the build that is there.

| To      | Run                                                                   |
| ------- | --------------------------------------------------------------------- |
| Install | `sudo apt install ./lanjut_<version>_amd64.deb`                       |
| Start   | Open "Lanjut" from the list of apps, or run `lanjut`                  |
| Upgrade | Close the app, then install the `.deb` with the higher version number |
| Remove  | `sudo apt remove lanjut`                                              |

- The résumés are in `~/.local/share/Lanjut`. The package has no script, so an upgrade and a removal never
  touch them.
- For a second build of the same version, add `--again=2` to the command of the package. It makes
  `2.0.0+2`, and apt takes that as an upgrade. With the same version number, apt leaves the package out
  when its size in the control file is the same too.
- The package has the name `lanjut`, as the app before it (up to 1.8). So its version must be higher than
  the last one of that app, and apt replaces it. The program is `/usr/bin/lanjut` and the entry is
  `Lanjut.desktop`, as before, so an icon in the dock stays. The next part says what happens to the résumés.
- The app id of the window is `lanjut` (`linux::APP_ID`), and the entry has it as `StartupWMClass`. The
  desktop finds the name and the icon of a window by it. A test compares them.
- The build runs in a container of Ubuntu 22.04 (`linux/Dockerfile`), as the person and not as root. The
  script stops if the program needs a glibc above 2.35, holds the smoke test, or is not stripped.
- `dpkg-shlibdeps` names the libraries that the program links. `OPENS` in the script names those that it
  opens when it runs: OpenGL and Wayland. All the names are the same in Ubuntu 22.04, 24.04, and
  26.04 and in Debian 13.
- `usr/lib/lanjut` holds three small libraries for the keyboard, from Ubuntu 22.04 (`CARRIED` in the script).
  The program takes them and not the ones of the system. The next part says why.
- Nothing is signed or published.

### The update from the older app

The older app (up to 1.8) looks for updates by itself. It asks for `latest.json` of the newest release on GitHub,
downloads the `.deb`, checks its signature, and runs `pkexec dpkg -i` (`tauri-plugin-updater` 2.11.0).

- **dpkg installs no missing library.** The program is then there and cannot start. So each library in `Depends`
  must be one that the older app already needed. A new Ubuntu 26.04 desktop has no `libxkbcommon-x11-0`, and so
  the package carries it. `scripts/test-deb.sh` with the older `.deb` checks this in a plain system. Run it after
  each change of `Depends`.
- A plain Ubuntu 22.04 with the older app has no `libvulkan1`, but each desktop of it that we looked at does. So
  that library is in `Recommends`, and dpkg does not stop on it. Without it, the app draws with OpenGL in X11.
  In Wayland it then opened no window on our virtual screen.
- **For a release:** `latest.json` needs the new version and an entry for each kind of package, with a signature by
  the key of the older app. Without that key no older app takes the update. A person with the AppImage or the
  `.rpm` needs an entry of that kind, which nobody makes yet.
- The real updater was not tested with this package. It takes only files with that signature, and its address is
  fixed in the program.

`scripts/test-deb.sh` tests the package in a new container. It installs, starts, upgrades, and removes the
app, also over the older one. Its first lines show how to run it.

## The move from the older Lanjut

The older Lanjut (up to 1.8) kept its documents in the storage of a web view, in
`~/.local/share/com.rimzzlabs.lanjut`, or under `$XDG_DATA_HOME`. At the first start, the new app brings
them over by itself, behind the splash. The person does nothing. One message says how many résumés came.

The code is in `crates/core/src/older/`:

| File        | What it does                                                                          | For             |
| ----------- | ------------------------------------------------------------------------------------- | --------------- |
| `files.rs`  | Finds the databases, copies them, and reads the records with SQLite (`rusqlite`)      | Linux and macOS |
| `webkit.rs` | Reads one value in the form of WebKit                                                 | Linux and macOS |
| `steps.rs`  | Brings a document from schema 23 to 28. The first desktop version wrote 23            | Each system     |
| `bring.rs`  | Merges the records into the library, keeps the raw ones, and remembers what came over | Each system     |

macOS does the same with another folder. [MACOS.md](MACOS.md) says what is different there.

- **The older files never change.** The app copies each database with the `-wal` file beside it, because an
  app that runs or that crashed can have all its data there. If a file changes during the copy, the app
  copies again. Only the copy is opened, and it goes away after that.
- **What comes over:** résumés with their photos, profiles, the active profile, the text that a PDF import
  could not place, and the language, the theme, the motion, the view of the library, the folded sidebar, the
  Developer mode, and the tours that the person saw. A setting of the new app stays.
- **What does not:** the last open résumé, the state of the old updater, and the old copies that the app made
  before a schema change. They stay in the older folder. No desktop version had cover letters or job
  applications.
- **A library that is not empty:** the documents merge by their id, and the newer edit stays.
- **`older.json`** in the data folder says that the move is done, and lists each document that came. So a
  document that the person deletes does not come back. A start that was stopped has no such file, and the next
  start does the move again.
- **The older app is still open:** SQLite holds a lock on its documents or its settings then, which
  `/proc/locks` lists. The app
  waits for 2 seconds, takes what is there, and asks the person to close the older one. The next start looks
  again and takes the last changes.
- **A document that cannot be read** never stops the others. The library names it, as it does for each file
  that it cannot open. `older/` in the data folder keeps every document as the older app stored it.
- **Files that are damaged:** the app takes each record that it can still reach, says that some documents are
  missing, and tries again at the next start. Only then, and with an empty library, the note with the steps
  for a backup shows (`old_lanjut.rs`). Those steps need the older app, which the update replaced. The
  AppImage of [release 1.8.2](https://github.com/rimzzlabs/lanjut/releases/tag/v1.8.2) starts beside this one.
- With `LANJUT_DATA_DIR`, the app is a test, and it does not look at the older folder.

The fixtures in `crates/core/tests/fixtures/older` are what the real 0.26.2 and 1.8.2 wrote, with invented
résumés. `dump.json` in each is what their own web view read.
The files with `mac-` are from macOS, and the tests read all of them on both systems.

### The program for AI assistants

Version 1.8 also had `/usr/bin/lanjut-mcp`, for AI assistants. This app has nothing like it, so the update
removes that program. An assistant that was set up with it then says that it cannot start the server "lanjut".
The person removes that entry from the settings of the assistant. Their documents do not change.

### Windows

Nothing reads the older files there yet, so the note with the steps still shows. This is what we know. It
comes from Chromium on Linux with the same records, and nobody has looked at a Windows PC:

- The documents should be in `%LOCALAPPDATA%\com.rimzzlabs.lanjut\EBWebView\Default\IndexedDB\http_tauri.localhost_0.indexeddb.leveldb`.
  That is a LevelDB database and not SQLite. The newest records are in its `.log` file and the others in
  `.ldb` files, which are packed with Snappy.
- The values have the form of V8 (`ValueSerializer`), with a header of Blink before them. Chromium can pack a
  large value, such as a résumé with a photo, or put it in a file of its own in `.indexeddb.blob`.
- The settings are in `Local Storage\leveldb` beside that folder.
- So Windows needs its own source of `Record`s: a reader for LevelDB, Snappy, and V8. The rest is there
  (`steps.rs` and `bring.rs`).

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

The `.deb` 2.0.0 was tested in clean containers of Ubuntu 22.04, 24.04, and 26.04 and of Debian 13
(`test-deb.sh`). dpkg alone puts it over the older 1.8.2, as the updater does, and no file of the older app
stays. It then starts in X11, in X11 with OpenGL, and in Wayland, upgrades, and leaves no file behind. The one
fault is the black window of the table above. Nobody has installed 2.0.0 on a real desktop yet.

The move was tested in containers of Ubuntu 24.04 and 26.04, from the real 0.26.2 and the real 1.8.2, with
invented documents that those versions made. The windows were on a virtual screen in X11:

| Part                       | What the test showed                                                                                                                                                                                         |
| -------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| First start                | Each value of each résumé and profile is the same as in the web view of the older app, with photos and dates. Only the planned changes are there: the links, the text about a company, and the schema number |
| Settings                   | The theme, the motion, the language, the view, the folded sidebar, and the active profile come over                                                                                                          |
| The older files            | Their checksums are the same before and after                                                                                                                                                                |
| Second start               | A résumé that was deleted stays away                                                                                                                                                                         |
| A library with résumés     | They stay, with their settings, and the older ones come beside them                                                                                                                                          |
| A stop in the middle       | The app was killed 41 times while it wrote. The next start brought all the documents, and none twice                                                                                                         |
| The older app is open      | The move does not say that it is done, and the person reads why. This also holds while the older app shows its splash only. The next start finishes it                                                       |
| A damaged database         | The documents that can be read come. With none, the note with the steps shows                                                                                                                                |
| A document nobody can read | It stays as a raw file, and the library names it                                                                                                                                                             |

On the real Ubuntu 26.04 (GNOME, 2560 by 1440 at 100 percent), a person installed the packages before this
one with apt (`lanjut-desktop` 0.1.0 and `0.1.0+2`) and started them. `dpkg -V` found no change in the files,
and the person said that the UI size and the splash feel right. In GNOME Shell 50, with no monitor, the
window belonged to the entry of that package, in Wayland and in X11.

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

The file dialogs were tested in the same way, with the program of the package and the real portal of
GNOME, in Wayland and in X11:

| Part             | What the test showed                                                                                                                                            |
| ---------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Save             | A PDF, a DOCX, and a JSON land in the folder of the dialog, with the name that the app suggests. `pdftotext` reads the whole résumé from the PDF                |
| Open             | A JSON comes back with every word. A PDF comes back as a new résumé. It has no links behind the names of companies, because the PDF shows only the names        |
| Cancel           | The dialog closes, and nothing changes                                                                                                                          |
| Without a portal | A note says "The export did not finish" or "The file dialog did not open", with the reason in the words of the system. It does not say which package is missing |

The splash was measured from the first frame that GNOME shows. In Wayland, on a free graphics card, the
mark moves after 0.12 seconds, goes to the sidebar after 1.02, and is there after 1.27. On a card that
another program uses fully, it goes at about the same time and is there after 2.4 seconds.

The UI size was tested in the same way, on a screen of 2560 by 1440, in Wayland and in X11:

| Part                | What the test showed                                                                                                                                                                                                                    |
| ------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Automatic           | 128 percent there, and 100 percent on a second screen of 1366 by 768. It changes when the window goes to the other screen                                                                                                               |
| Change              | By the list in Settings, by Preferences, by Ctrl with plus, minus, and 0, and by Ctrl with the wheel, while the app runs. The letters stay sharp. The page keeps its size on the screen, and grows only when it is below the least size |
| Least size          | 900 by 600 points of the app, so 1152 by 768 at 128 percent                                                                                                                                                                             |
| Frame               | The shadow, the edges, half a screen, the maximized window, the drag, and the menu of the window are right at 128 percent. The saved size stays the same over three starts                                                              |
| Input method        | GNOME and IBus get the place of the caret, to the point, in a field of one line and in a long text. Wayland was also read at 100 and 200 percent                                                                                        |
| Clipboard and files | Copy, cut, and paste with format, and a picture that is dropped on the photo, work at 128 percent                                                                                                                                       |

## What does not work

| Part                            | Today                                                                                                                                                                      |
| ------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Frame of the system             | Where the system keeps its own frame, as on X11 without a compositor, the strip stays there without buttons, and it is empty. Nobody saw this on a real desktop            |
| Resize inside the edge          | Over the strip and the sheets, only the outer 4 points of an edge resize the window. gpui-component puts its edge below them                                               |
| Paste from a program that hangs | In a field of one line, GPUI reads the clipboard by itself. The window then stands still for 4 seconds in Wayland, and for up to 4 seconds for each type in X11            |
| Least size in Wayland           | After a change to a smaller UI size, the window cannot get as small as it could. The next start corrects it, because Wayland takes the least size only as the window opens |
| A screen that stands            | In Wayland, Automatic takes it as one that lies, because GPUI does not say that the screen is turned                                                                       |
| Saved place in X11              | After a resize at the left or the upper edge, the old position is saved until the next move. GPUI leaves the position out of a resize                                      |
| Reduced motion                  | The app does not read the setting of the desktop, so "System" shows every motion                                                                                           |
| No font on the system           | The app ends with a panic in `gpui_component::init`. The `.deb` depends on one. The next packages need one too (seen on Arch without `ttf-dejavu`)                         |

Nobody tested: KDE, fractional scaling, an input method with a list of words, such as one for Chinese,
most of the keys, Mint, and how fast the app is. The frame has had no test on sway, or with the Ubuntu extensions of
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

These parts are done: the look at the real Ubuntu, one title bar, the drag, the buttons, the shadow, copy and paste with format, the `.deb`, the UI size, and the move from the older Lanjut. `docs/decisions.md` says why the app draws its own frame, and how it gets to
the clipboard.

1. The side and the order of the buttons that the desktop wants (`cx.button_layout()`).
2. The next packages: `.rpm`, then AUR. `scripts/linux-package.ts` builds once (`build`) and puts the files of a package in one folder (`stage`). Each format is then one more function beside `deb`.

The parts for Linux are in `crates/app/src/linux.rs`, `linux/`, and `scale/native_linux.rs`. The frame
is `linux/frame.rs`, and the clipboard is `linux/clipboard.rs` with one file for each system. The UI size
is `linux/layer.rs` with its folder (see `docs/decisions.md`). Its test `lists.rs` compares it with the
traits of GPUI, so run the tests after each update of GPUI. A shared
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
