# Decisions

This document lists the decisions about Lanjut that the code cannot explain by itself, for developers. Each entry says what was decided, why, and what was rejected. The newest entry is first.

## 2027-01-02: The desktop app replaces the older Lanjut on macOS and brings its documents over

**Decision.** The Mac app is `Lanjut.app` with the identifier `com.rimzzlabs.lanjut`, as the versions up to 1.8. At the first start it reads the documents and the settings of the older app by itself, with the code that Linux has. `rusqlite` is now a dependency of `crates/core` on macOS too. `rustix` is a direct dependency there, to see that the older app is open.

**Why.**

- The reasons are those of the entry for Linux, below. A test with the real 0.26.2 and 1.8.2 on macOS 15.6 gave each record as their own web view reads it.
- WebKit writes the same tables and the same values on both systems. Only the folders differ.
- With the same identifier, macOS sees an update of one app. What it stores by identifier stays with that app. A change after the first release costs more than now.
- macOS did not ask the person when an app with another identifier read such a folder.
- macOS has no `/proc/locks`. `fcntl` with `F_GETLK` names the lock that SQLite holds, and it does not change the file.

**What follows.**

- On macOS, a part of the data stays in the `-wal` file also after the older app ends in the right way. A copy of the database alone would lose the last edits.
- The program for macOS grows by SQLite, as on Linux.
- On macOS, the note with the steps for a backup now shows only when the files are damaged. On Windows it still shows at the first start.
- The preferences file and the graphics cache of the older app are now those of the new app too. A test on a Mac with the older app needs care (`apps/desktop/MACOS.md`, "Test a first start safely").
- The mutex of the Windows app keeps the name `org.lanjut.desktop`. It is not an identifier of macOS.
- `Lanjut Desktop.app` from an earlier test build stays in Applications. The person deletes it.

**Rejected.**

- The identifier `org.lanjut.desktop`: macOS then sees a new app. The older updater and the move work with it too.
- A look at the list of running programs for the older app: a second copy of this app has the same name, and the web view writes in a process of its own.
- A list of the open files of all programs: the lock already says it.
- The folder `~/Library/WebKit/lanjut` too: only a build without its `.app` wrote there, and no release did.

## 2027-01-02: The desktop app replaces the older Lanjut on Linux and brings its documents over

This replaces two decisions below: the one about the note on Linux, and the name in the one about the package.

**Decision.** The new app is the next version of Lanjut. On Linux its package, its program, its icon, and its app id are `lanjut`, and its entry is `Lanjut.desktop`, as in the versions up to 1.8. At the first start it reads the documents of the older app by itself, from the files of the web view, and merges them into the library. It works on a copy, so the older files never change. `rusqlite` 0.44 with its own SQLite is a dependency of `crates/core`, for Linux only.

**Why.**

- A person who updates wants to find their documents. Most would not export, restore, or read steps. They would leave.
- The updater of the older app takes the newest release, so an update with the same name reaches the people who have the older one.
- WebKitGTK keeps IndexedDB in SQLite, in a form that its source describes. A test with the real 0.26.2 and 1.8.2 gave each record as their own web view reads it.
- While the older app runs, and after a crash, its data is in the `-wal` file beside the database. SQLite itself reads that in the right way. A small reader of our own could lose a résumé there.
- The desktop versions wrote schema 23 to 27 only, so five steps are enough. A test compares each one with the code of the web app.

**What follows.**

- The version must be higher than the last one of the older app. `Cargo.toml` says 2.0.0 for now.
- The program grows by about 2 MB. The Windows program does not get SQLite.
- The note with the steps for a backup is the last way out on Linux, when the files are damaged. Windows still shows it, because nothing reads its files yet. For macOS, see the entry above.
- `lanjut-mcp`, the program for AI assistants, goes away with the update.
- The updater of the older app calls `dpkg -i`, which installs no missing library. So the package carries `libxkbcommon`, `libxkbcommon-x11`, and `libxcb-xkb` of Ubuntu 22.04: a new Ubuntu 26.04 desktop has no `libxkbcommon-x11-0`, and the program could not start there. The program takes our three always, because parts of two versions cannot work together. They get no update from the system.
- The app knows the forms of WebKit up to version 17. The older app is the last one that writes them, but a newer web view under it can still change them.

**Rejected.**

- A hidden web view that reads the older data: the package would need WebKitGTK again, only for the first start.
- A last version of the older app that writes a file: a person who skips that version finds an empty library.
- The documents through a backup that the person makes: see the first reason.

## 2027-01-02: The note about the older Lanjut shows on Linux too

Replaced by the entry above: the app now reads the older files on Linux.

**Decision.** On Linux, the desktop app asks whether `com.rimzzlabs.lanjut` exists beside its own data folder, by the same rule of XDG. It never opens that folder. Only the older app writes a backup, as on Windows and macOS.

**Why.**

- The `.deb` and the AppImage of the older app keep their data there. A test with the real packages showed that they follow the same rule as this app for `XDG_DATA_HOME`.
- The backup of 0.26.2 and the one of 1.8.2 are the same, and this app restores each field of them. So a person with 0.19.0 or newer needs no update first.

**Rejected.**

- A reader for the files of the web view: their format belongs to WebKit, and it can change with each version of the system.

## 2027-01-02: The splash of the desktop app stays for 1.2 seconds on Linux

**Decision.** On Linux, the clock of the splash starts at the first frame that a person can see. The mark, the name, and the tagline then come in completely, rest for a moment, and go to the sidebar. With a small library this takes 1.2 seconds. `Pace` in `splash.rs` holds the numbers, and `Pace::HERE` is the one place that chooses them. Windows and macOS keep their time.

**Why.**

- The clock started with the first drawing. GNOME showed the window 10 to 40 ms later, and then zoomed it in for 165 ms. A small library was ready before that, so the splash went away while GNOME still opened the window.

**What follows.**

- The wait goes by real time. A library that takes longer to read does not add it on top. On a computer that draws few frames, the parts still come in completely before they go.
- A click, a key, and reduced motion skip the wait.

**Rejected.**

- A wait for the end of the GNOME animation: no program hears of it, and other desktops have another one or none.
- The same time on all systems now: that is a choice of its own. To make it, set `Pace::HERE` to `CALM`.

## 2027-01-02: The UI size on Linux is a layer around the Linux platform of GPUI

**Decision.** `crates/app/src/linux/layer.rs` and `linux/layer/` stand between GPUI and its Linux platform. The layer gives GPUI the scale of the desktop times the UI size. It changes each place and each size that goes through it: the window, the pointer, the scroll, dropped files, the input method, the menu of the window, the least size, and the shadow. All the other calls go through as they are. `futures-channel` is now a direct dependency on Linux, in the version that GPUI has, because the file dialogs answer with its type.

**Why.**

- On Windows, the app tells its window another DPI, and GPUI follows. Linux has no such message: Wayland gives a scale to the surface, and X11 gives one when the app starts.
- The traits `Platform` and `PlatformWindow` of GPUI are public, and `Application::with_platform` takes any platform. So this needs no change in GPUI.
- The letters are drawn at their real size, so they stay sharp. The size changes while the app runs.

**What follows.**

- A new version of GPUI can add a method with a body to a trait. The compiler says nothing then. The test `linux/layer/lists.rs` reads the traits in the source of GPUI and fails for a method that the layer does not have, and for one with a place or a size that goes through unchanged.
- The Linux window asks the text field for the place of the caret by itself, past the layer. `Placed` (`linux/layer/input.rs`) gives it the points of the desktop.
- Screens keep the points of the desktop. Only the code that places the window reads them. Their trait also needs the crate `uuid`, which the app does not have.
- Wayland takes the least size only when the window opens. After a smaller UI size, the old one stays until the next start. After a larger one, a window that is too small grows 0.4 seconds after the last pull.

**Rejected.**

- A UI size that counts from the next start, through `GPUI_X11_SCALE_FACTOR`: it works on X11 only, and a person sees no change when they choose one.
- A patch or a fork of GPUI: it is smaller, but each new version of GPUI needs it again, and Windows and macOS would build from it too.

## 2027-01-02: The desktop app on Linux is the package `lanjut-desktop`, built on Ubuntu 22.04

The name is replaced by the first entry of this page: the package is `lanjut`. The rest of this entry stays.

**Decision.** `apps/desktop/scripts/linux-package.ts` builds the program in a container of Ubuntu 22.04 and makes a `.deb` for amd64. The package, the program, the desktop entry, the icon, and the app id of the window have one name: `lanjut-desktop`. Windows and macOS keep the app id `Lanjut`. The package has no maintainer script.

**Why.**

- The older Lanjut app has the package, the program, and the icon `lanjut`, and the entry `Lanjut.desktop`. GNOME finds the entry of a window by its app id. With the app id `Lanjut`, GNOME gave the new window the name and the icon of the older app.
- A program needs the glibc of its build or a newer one. Ubuntu 22.04 has the oldest glibc of the systems that we support (2.35).
- The triggers of dpkg update the list of apps and the icons. Without a script of our own, no upgrade or removal can touch the résumés.

**What follows.**

- The script puts the files in one folder first, and then makes the `.deb` from it. An `.rpm` and an AUR package can take the same folder.
- The libraries that the program opens when it runs are a list in the script, because no tool finds them. A new one must be added by hand.
- The package depends on a font, because the app ends with a panic without one.
- The copyright file holds all the license texts in full. lintian wants a reference for some of them, but the other formats and systems do not have those files.

**Rejected.**

- The name `lanjut` with a higher version: apt would replace the older app, and the new app cannot read its résumés.
- A build on the computer of the developer: the program then needs the glibc of that computer.
- `debhelper` or `cargo-deb`: one more tool, for a package with no script and a few files.
- An AppImage, a Flatpak, or a Snap: not needed for the first package.

## 2027-01-02: The desktop app reads and writes HTML on the Linux clipboard beside GPUI

**Decision.** GPUI 0.3.0 has only plain text and pictures on the Linux clipboard. The desktop app adds `text/html` by itself, in `linux/clipboard/`:

- A copy in Wayland goes through the connection of GPUI, with a queue of events of its own.
- A paste in Wayland asks a new data device. GNOME tells a new device nothing, so there the app reads the clipboard that GNOME gives to X11 programs.
- In X11, a copy with format has a window and a connection of its own, and so has each paste.

`wayland-client` and `x11rb` are now direct dependencies. GPUI has both already, in the same versions.

**Why.**

- In Wayland, only the program with the keyboard can use the clipboard, and the compositor knows a program by its connection.
- GPUI keeps its plain text, its pictures, and the dropped files. If a step of ours fails, the plain text of GPUI is there.

**What follows.**

- There is one unsafe call: libwayland takes a guest on a connection by its pointer only. The guest ends before GPUI closes the connection.
- The data of other programs has limits: 4 MB, 1 second for the HTML, and 2 seconds for the first sign of the other program. The reads run beside the window.
- In GNOME on Wayland without Xwayland, a paste has no format.
- After the app closes, GNOME keeps the plain words of the last copy, and not the HTML.

**Rejected.**

- A second connection in Wayland: the compositor gives it no clipboard, because it has no window with the keyboard.
- A data device that stays: GNOME tells only one device of a program about the clipboard, so GPUI then hears nothing.
- A data-control protocol: GNOME 50 does not offer one.
- A patch or a fork of GPUI: each new version of GPUI needs it again.
- A program such as `wl-copy`: each package then needs it too, and it needs a window of its own in GNOME to get the keyboard.

## 2027-01-02: The desktop app draws its own window frame on Linux

**Decision.** On Linux only, the desktop app asks for a client frame (`WindowDecorations::Client`). The app then draws the shadow, the edge, the title strip, and the three buttons. If the system keeps its own frame, the app draws no buttons.

**Why.**

- GNOME on Wayland draws no frame for an app. Without a client frame, the window has no working buttons there.
- On X11, the frame of the system came on top of the strip of the app, so a person saw two title bars.
- The strip is part of the design on Windows and macOS. With a client frame, the app looks the same on the three systems.

**What follows.**

- The shadow is inside the window of GPUI. Each part that needs the room of the page asks `visible.rs`, not `viewport_size()`.
- The saved place is the page without its shadow, and `shadow` says if the app drew one. So the size does not grow at each start.
- A window that is maximized, or that stands at an edge of the screen, keeps its last free place.

**Rejected.**

- The frame of the system: GNOME on Wayland has none, and on X11 two title bars show.
- No strip on Linux, with the frame of the system on X11 only: the app then has two layouts on one system, and GNOME on Wayland still needs the strip.
- To save the size with its shadow: the page then changes its size when the system changes the frame.
- To guess at each start if a shadow comes, and to correct the size later: the window would jump in front of the person. One such correction stays, for X11 only, where GNOME can add the shadow to the size by itself.
