# Lanjut on macOS

This page is for people who build the desktop app on a Mac. The app is made for Windows first, and on
macOS nothing is released yet.

## Build and run

Install [rustup](https://rustup.rs) and the Xcode Command Line Tools. Full Xcode is not necessary,
because the shaders compile when the app starts. Run these in `apps/desktop`:

```bash
cargo build
LANJUT_DATA_DIR="$(mktemp -d)" ./target/debug/lanjut
```

Without `LANJUT_DATA_DIR`, the data is in `~/Library/Application Support/Lanjut`.

## The package

Run this from the root of the repository on a Mac with Apple silicon. It needs the packages of `pnpm install`, for the licenses:

```bash
bun apps/desktop/scripts/mac-package.ts
```

It makes `apps/desktop/target/package/Lanjut-Desktop-<version>-arm64.dmg`, with Lanjut Desktop.app and a link to Applications.
The app comes from the `ship` profile, which makes it smaller and takes far longer to build. `--no-build` takes the build that is there.

- The image has the format ULMO (lzma). Lanjut needs macOS 11 or newer: GPUI compiles its shaders when the app starts, and older versions refuse them.
- `macos/Info.plist` holds the name and the identifier, `org.lanjut.desktop`. The version comes from `Cargo.toml`, and the icon from `favicon.svg` of the web app.
- The older Lanjut app (`com.rimzzlabs.lanjut`) is `Lanjut.app`, with its own data folder. The new app is `Lanjut Desktop.app`, so both can stay in Applications. Finder shows the file name. The menu bar, the Dock, and the window say Lanjut.
- The signature is ad hoc, so macOS refuses the first start of a downloaded copy. The person can allow it in System Settings, Privacy & Security, with "Open Anyway".
- A release without this question needs a membership of the Apple Developer Program, a "Developer ID Application" certificate, a signature with a time stamp, and a notarization of the image with `xcrun notarytool` and `xcrun stapler`.

## The name, and the move from the older Lanjut

On Linux, this app has the name of the older Lanjut, replaces it, and brings its documents over at the first start
(`LINUX.md`, "The move from the older Lanjut"). On macOS nothing of this is done. To do it:

- The older app is `Lanjut.app` with the identifier `com.rimzzlabs.lanjut`. An update replaces it only with the
  same file name. Its updater takes a `.app.tar.gz` with a signature, from `latest.json` of the newest release.
- This app has the identifier `org.lanjut.desktop`. Decide if it takes the older one. With another identifier,
  macOS sees another app: the place in the Dock and the permissions start anew.
- The values have the form of WebKit, as on Linux, so `webkit.rs`, `steps.rs`, and `bring.rs` can stay as they are.
  `files.rs` is for Linux only now, and `rusqlite` too (`crates/core/Cargo.toml`).

Look at these on a Mac first, with invented résumés in the real 0.26.2 and 1.8.2:

1. Where is `IndexedDB.sqlite3`? We expect it under `~/Library/WebKit/com.rimzzlabs.lanjut/WebsiteData`. Nobody has looked.
2. Are the names of the tables and the version of the values the same as on Linux? `webkit.rs` reads versions up to 17.
3. Can this app read that folder without a question from macOS?
4. How does it see that the older app is open? `/proc/locks` is only on Linux.

## The window

The window has the buttons of macOS, and the app draws none. The bar of the page is at the top edge, and
its empty parts move the window. A double-click there does what the person chose in the system settings.

The sheet of a new résumé leaves the buttons free at its left (`panels.rs`). Below 1024 points it covers the
window, and its title starts beside the buttons (`create/narrow.rs`).

## The menu bar

The menus are in `menu_bar.rs`, and only macOS has them.

| Menu   | Items                                                                                          |
| ------ | ---------------------------------------------------------------------------------------------- |
| Lanjut | Services, Hide Lanjut (Cmd+H), Hide Others (Option+Cmd+H), Show All, Quit Lanjut (Cmd+Q)       |
| File   | Save (Cmd+S), Close Tab (Cmd+W), Close Window (Shift+Cmd+W)                                    |
| Edit   | Undo (Cmd+Z), Redo (Shift+Cmd+Z), Cut (Cmd+X), Copy (Cmd+C), Paste (Cmd+V), Select All (Cmd+A) |
| Window | Minimize (Cmd+M), Zoom, Enter Full Screen (Ctrl+Cmd+F)                                         |

- A key goes to the window first. The menu acts only when nothing in the window took the key.
- Close Tab closes the window when no résumé is on screen. It does nothing while a dialog, a sheet, or a
  tour is open.
- Quit, Close Window, and Close Tab save first. If the save fails, they ask, and only one question is open
  at a time.
- Quit in the menu of the Dock icon, a log out, a restart, and a shutdown do not ask. GPUI tells the app
  only when it already ends. The app then saves one last time, for 2 seconds at most
  (`last_save.rs`, the same as on Windows). Work that cannot be saved then is lost, and the last good file stays.
- The names follow the language of the app. They are the words of macOS (the `.loctable` files of AppKit, and
  the menus of its apps), so a few differ from the words inside the app.
- GPUI knows the Window menu only by its English name, so `mac/window_menu.rs` tells macOS which one it is.
- macOS adds a full screen item of its own, in the language of the Mac. `mac/window_menu.rs` turns it off for
  the running app, so only the item of the app shows. No setting of the Mac changes.
- Globe+F (fn+F) is the key of that item of macOS, so `menu_bar.rs` binds it too. The menu shows Ctrl+Cmd+F,
  because that binding comes first. A key that stays down changes full screen only once.

## The keys

Cmd does what Ctrl does on Windows. The keys are in `keys.rs`, and the bindings are in `main.rs`.

| Keys                            | What they do                                     |
| ------------------------------- | ------------------------------------------------ |
| Cmd+Z, Cmd+Shift+Z or Cmd+Y     | Undo, redo                                       |
| Cmd+S                           | Save                                             |
| Cmd+C, Cmd+X, Cmd+V, Cmd+A      | Copy, cut, paste, select all                     |
| Cmd+Shift+V                     | Paste without the format, in a long text         |
| Cmd+B, Cmd+I, Cmd+K             | Bold, italic, link                               |
| Option+Left or Right            | Go one word                                      |
| Cmd+Left or Right               | Go to the start or the end of the line           |
| Cmd+Up or Down                  | Go to the start or the end of the text           |
| Option+Backspace, Cmd+Backspace | Delete the word, delete to the start of the line |
| Option+Shift+Left or Right      | Move a résumé tab that has the focus             |

Shift with a key that moves the caret extends the selection. Option with a letter types a special
character.

## The font of the code

Code shows in Geist Mono, as on the web, because a Mac has no Cascadia Mono. The app already carries the font for
the templates. `mac/code_font.rs` loads it before the first window.

## The clipboard

GPUI reads and writes the plain text and the document of the app itself. `mac/clipboard.rs` reads the
`public.html` of other programs, so a paste keeps bold, italic, lists, and links. HTML over 4 MiB, or in an
encoding other than UTF-8 and marked UTF-16, comes in as plain text. After a copy or a cut
in a long text, `add_clipboard_html` puts HTML beside the text that GPUI wrote and clears nothing, so another
program keeps the format too.

A program that writes no HTML, such as TextEdit, gives `public.rtf`. `mac/clipboard/rtf.rs` makes HTML of it, so the
paste keeps the same things: bold, italic, links, and lists with their levels and numbers. macOS reads the RTF, and
the app writes the HTML, because the HTML writer of macOS loses the first number of a list and needs seconds for a
long one. Before that, only the few words of RTF that count are kept: the reader of macOS never comes back from some
damaged color tables. RTF over 1 MiB without its pictures, or broken RTF, comes in as plain text. The order is: the
document of the app, HTML, RTF, plain text. The tests use a clipboard of their own, never the one of the person.

## What does not work yet

- GPUI 0.3.0 can leave its tasks, the autosave too, without a turn while the window draws
  (zed-industries/gpui#233). `mac/turns.rs` gives them one after 0.1 seconds. Remove it when GPUI has the fix
  (zed-industries/gpui#728) and a measurement shows no late save.
- The UI size is not offered: GPUI cannot change the scale of a window on macOS. A saved size stays in the
  settings. `CAN_RESIZE` in `scale/native_mac.rs` turns the setting, its keys, and Cmd with the wheel on again.
- The animation setting "System" does not read "Reduce motion" of macOS.
- `--smoke-test` and `--measure` stop with an error.

The macOS code is in `mac.rs`, `mac/`, `menu_bar.rs`, `menu_bar/`, `last_save.rs`, `editor/last_save.rs`, `rich/menu_bar.rs`, `keys.rs`, `scale/native_mac.rs`, and
`smoke_mac.rs`, in `crates/app/src`.
