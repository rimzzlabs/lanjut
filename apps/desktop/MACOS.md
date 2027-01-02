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

It makes `apps/desktop/target/package/Lanjut-<version>-arm64.dmg`, with Lanjut.app and a link to Applications.
The app comes from the `ship` profile, which makes it smaller and takes far longer to build. `--no-build` takes the build that is there.

- The image has the format ULMO (lzma). Lanjut needs macOS 11 or newer: GPUI compiles its shaders when the app starts, and older versions refuse them.
- `macos/Info.plist` holds the name and the identifier, `com.rimzzlabs.lanjut`. The version comes from `Cargo.toml`, and the icon from `favicon.svg` of the web app.
- The file is `Lanjut.app`, as for the older Lanjut (up to 1.8). A person who drags it to Applications replaces the older app. Finder asks first.
- The signature is ad hoc, so macOS refuses the first start of a downloaded copy. The person can allow it in System Settings, Privacy & Security, with "Open Anyway".
- A release without this question needs a membership of the Apple Developer Program, a "Developer ID Application" certificate, a signature with a time stamp, and a notarization of the image with `xcrun notarytool` and `xcrun stapler`.

## The move from the older Lanjut

At the first start, this app brings the documents and the settings of the older Lanjut (up to 1.8) over by
itself. The code and its rules are the same as on Linux: [LINUX.md](LINUX.md), "The move from the older Lanjut".
Only two things are different, the folder (`usual_folder` in `old_lanjut.rs`) and the sign that the older app is
open (`is_open` in `files.rs`).

We looked at the real 0.26.2 and 1.8.2 on macOS 15.6 with invented résumés. Each ran as a copy with an
identifier of its own and a home folder of its own.

| Question                      | What we saw                                                                                                                                        |
| ----------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------- |
| Where are the documents?      | `~/Library/WebKit/<identifier>/WebsiteData/Default/<hash>/<hash>/IndexedDB/<hash>/IndexedDB.sqlite3`                                               |
| Where are the settings?       | `LocalStorage/localstorage.sqlite3`, beside that `IndexedDB` folder. Linux has a `.localstorage` file for each address                             |
| Are the tables the same?      | Yes. The name of the database is plain text here, and UTF-16 on Linux. `is_ours` reads both                                                        |
| Are the values the same?      | Yes. `webkit.rs`, `steps.rs`, and `bring.rs` have no change for macOS                                                                              |
| Does macOS ask the person?    | No. An app with another identifier, which Launch Services started, read a folder of that kind in the real `~/Library/WebKit`                       |
| Is the older app open?        | SQLite holds a lock for as long as the database is open. `fcntl` with `F_GETLK` names it, and locks nothing. The lock goes when the older app ends |
| Is all the data in the files? | No. Much of it is in the `-wal` file beside the database, also after the person quits the older app. So the app always copies that file too        |

- **The identifier in the path is a conclusion.** The copy with the identifier `org.lanjut.oldtest.v182` wrote
  to a folder with that name. The older app has `com.rimzzlabs.lanjut`, so its folder is
  `~/Library/WebKit/com.rimzzlabs.lanjut`. A folder with that name exists on a Mac with the older app.
- An older macOS can have other folders between `WebsiteData` and the database. The app looks for the file name,
  and not for the path. Nobody has tested an older macOS.
- A folder `~/Library/WebKit/lanjut` comes from a build of the older app without its `.app`, which only
  developers have. The app does not look there.
- `HOME` gives both the folder of the older app and the library of this app. With `LANJUT_DATA_DIR`, the app is a
  test, and it does not look at the older folder.

The fixtures `mac-0.26.2.zip` and `mac-1.8.2.zip` in `crates/core/tests/fixtures/older` are what the two apps wrote.
The tests read them on Linux too.

### The identifier

This app has the identifier of the older one, `com.rimzzlabs.lanjut`. So macOS sees an update of one app, and not
a second app. The move itself does not read the identifier.

macOS stores two things by that name, in the places where the older app has them too:

- `~/Library/Preferences/com.rimzzlabs.lanjut.plist`. The new app adds one key,
  `NSAutoFillHeuristicControllerEnabled`.
- A cache for the graphics, in the folder that `getconf DARWIN_USER_CACHE_DIR` prints.

We saw no saved window state and no cookies. Nobody has tested what the Dock does with an icon of the older app.

### Test a first start safely

`LANJUT_DATA_DIR` turns the move off, so a test of the move needs a home folder of its own. **A temporary `HOME` is
not enough.** macOS still writes the two things above in the real home. On a Mac that has the older app, they belong
to that app.

1. Make a temporary folder with `Library/WebKit/com.rimzzlabs.lanjut` in it.
2. Unpack a `mac-` fixture, and copy its `closed/WebsiteData` into that folder.
3. Write down the `stat` times of the real folders.
4. Write a sandbox profile, `block.sb`. Replace `<home>` and `<cache>` with full paths. Take `<cache>` from
   `getconf DARWIN_USER_CACHE_DIR`, put `/private` before it, and remove the last slash.

   ```
   (version 1)
   (allow default)
   (deny network-outbound (remote ip))
   (deny user-preference-write)
   (deny file-write* (subpath "<home>") (subpath "<cache>"))
   (deny file-read* file-write*
     (subpath "<home>/Library/WebKit")
     (subpath "<home>/Library/Application Support/com.rimzzlabs.lanjut")
     (subpath "<home>/Library/Application Support/Lanjut"))
   ```

5. Start the program itself, and not with `open`, which does not use the profile:

   ```bash
   sandbox-exec -f block.sb /usr/bin/env -u LANJUT_DATA_DIR HOME=<temporary> \
     CFFIXED_USER_HOME=<temporary> TMPDIR=<temporary>/ <path>/Lanjut.app/Contents/MacOS/lanjut
   ```

6. Compare the `stat` times.

**The block has one gap.** One start with the block made an empty file, `com.apple.metalfe/modules.timestamp`, in
the real graphics cache. The block holds the app only, and probably a helper process of macOS wrote the file. The
documents, the preferences, and the cookies did not change. To leave that cache alone too, give the copy of the app
another `CFBundleIdentifier` and sign it again with `codesign --force -s -`.

### The update from the older app

The older app looks for updates by itself (`tauri-plugin-updater` 2.11.0). This is what its source does on macOS:

- It reads `latest.json` of the newest release on GitHub, and takes the entry for its kind of Mac.
- It downloads the `.app.tar.gz` and checks its signature with the key in the older app.
- It unpacks the archive without its first folder, moves the running app away, and puts the new one at the same
  path. So the name in the archive does not count, and the app keeps the file name that it had.
- It does not look at the identifier.

**For a release:**

1. `Cargo.toml` needs a version above the last one of the older app.
2. Make `Lanjut_aarch64.app.tar.gz` from the `Lanjut.app` of the image, with `Lanjut.app` as its only top folder.
   Set `COPYFILE_DISABLE=1` for `tar`. Without it, `tar` can add files that break the signature of the app.
3. Sign the archive with the updater key of the older app. Without that key, no older app takes the update.
4. Put `darwin-aarch64` and `darwin-aarch64-app` in `latest.json`, with the address and the text of the `.sig` file.
5. Decide about Macs with Intel. The older app ran there too, and this package is for Apple silicon only. Without
   an entry for `darwin-x86_64`, the older app stays there.

The real updater was not tested with this package. It takes only files with that signature, and its address is
fixed in the program.

The older app had `lanjut-mcp` for AI assistants inside its `.app`, and the update removes it. LINUX.md says what
that does ("The program for AI assistants").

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
