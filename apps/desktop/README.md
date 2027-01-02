# Lanjut for Windows

The native desktop app, in Rust with [GPUI](https://www.gpui.rs/). It has no webview, and it needs no
account. It reaches the network only from the feedback form, and never with the text of a résumé: a
report goes to lanjut.org when the person presses Send, and the words of its title go there when the
typing pauses, to look for similar issues. It is not released yet: there is no signed build and no
download.

## What works

- The library: create a résumé from a sample or a blank page, rename, duplicate, export, and delete
  after a question.
- The editor, laid out as in the web app: a tab for each open résumé, the page on a desk with the
  readiness meter, undo, redo, and the section order, and a side panel with Content, Layout, Styling,
  and Document. The person can set the photo, the links, colors, fonts, sizes, spacing, and contact
  labels. Undo and redo go through every change of the document (Ctrl+Z, Ctrl+Y).
- Rich text shows as it prints, with bold, italic, lists, and links.
- The live A4 preview, in all 20 templates of the web app. A résumé with a template that this app does
  not know keeps its template id, shows in Awal, and says so.
- The template page: the looks of the web gallery by field of work, one of them at full size on the
  sample person or on a saved résumé, and a button that gives a new or a saved résumé that look.
- Import of a PDF, of the web app's JSON or YAML file, and of a profile backup. Text of a PDF that finds
  no place stays beside the résumé until the person dismisses it. Export to PDF, `.docx`, plain text,
  JSON, and YAML.
- Editing on the page: from a window of 1280 px, a click on a printed text puts the caret there. Dates
  and levels open a list, and contacts open their fields.
- The code mode: the open résumé as Markdown, YAML, or JSON, beside its page. Developer mode in the
  preferences adds the switch to the editor.
- Two running copies of the app: one of them edits a résumé or a profile at a time, and the other one
  offers "Edit here".
- Cover letters for each résumé, in the editor and on the page, with their downloads.
- Profiles with their backup, and the job tracker with its keyword match.
- A light and a dark theme.
- A UI size from 80 to 200 percent, like the zoom of a browser: in Settings, in Preferences,
  with Ctrl and plus, minus, or 0, and with Ctrl and the wheel. Automatic goes by the screen:
  100 percent up to 1920 by 1080, 128 at 2560 by 1440, and at most 150. It adds less to a scale
  of the system, and nothing from 150 percent on. macOS does not have it.
- Its own title bar, a window that remembers its size and place, and motion for each page change
  (`MOTION.md` lists what moves and what does not yet).
- Guided tours of the library, the templates, and the editor.
- The seven languages of the web app, for the interface and for each résumé on its own. The first
  start takes the first language of Windows that the app has. The words come from
  `packages/i18n/messages` at build time. Texts that only this app has are in
  `src/copy` and `src/feedback/words.rs` in all seven languages (`Word::Ours`), and
  `--smoke-test=own-words` draws them. The reason of a system error stays as the system gives it.

## Build and run

Install [rustup](https://rustup.rs) and the Visual Studio C++ build tools with a Windows SDK. rustup
reads the pinned version from `rust-toolchain.toml`. Run these in `apps/desktop`:

| Command                                                                  | What it does                                                                                                                           |
| ------------------------------------------------------------------------ | -------------------------------------------------------------------------------------------------------------------------------------- |
| `cargo run`                                                              | Build and open the app                                                                                                                 |
| `cargo build --release`                                                  | Build `target/release/lanjut.exe`                                                                                                      |
| `cargo build --release --features smoke`                                 | The same with the smoke test and `--measure`, which the other builds leave out                                                         |
| `cargo build --profile ship`                                             | Build `target/ship/lanjut.exe`, the smallest one, for people. It takes far longer                                                      |
| `cargo test --workspace`                                                 | Run the tests                                                                                                                          |
| `cargo clippy --workspace --all-targets --features smoke -- -D warnings` | Lint                                                                                                                                   |
| `lanjut.exe --smoke-test`                                                | Check the main flows in hidden windows, then exit                                                                                      |
| `lanjut.exe --smoke-test=words`                                          | Check one part only. `src/smoke.rs` names the parts                                                                                    |
| `lanjut.exe --ui-size=128 --smoke-test=words`                            | Check a part at another UI size                                                                                                        |
| `lanjut.exe --smoke-test=tongue-de-900x600 --screenshots=<folder>`       | Draw the main screens in a language and at a window size, for a look beside the web                                                    |
| `lanjut.exe --smoke-test=tongue-tour-de-900x600 --screenshots=<folder>`  | Draw each step of the guided tours in the same way                                                                                     |
| `lanjut.exe --measure`                                                   | Print the frame times of the main flows                                                                                                |
| `lanjut.exe --smoke-test --screenshots=<dir> --compare`                  | In a build with `--features screenshots`, which holds `smoke` too: also save each picture where a kept part differs from a new drawing |
| `bun apps/desktop/scripts/installer.ts`                                  | From the repo root: build the app and `target/installer/Lanjut-<version>-x64-setup.exe`                                                |
| `scripts/test-installer.ps1`                                             | Test the installer with names and folders of its own, after `installer.ts`                                                             |
| `bun apps/desktop/scripts/linux-package.ts`                              | From the repo root, on Linux: build the app and its `.deb`. See [LINUX.md](LINUX.md)                                                   |

moon does not run these tasks, and CI does not build this app yet.

## The installer

One file installs Lanjut for the person who opens it, with no administrator, in the seven languages.
`installer/lanjut.iss` describes it, and [Inno Setup 7](https://jrsoftware.org/isinfo.php) builds it.

- The app goes to `%LOCALAPPDATA%\Programs\Lanjut`, with the entry `Lanjut Desktop` in the
  Start menu and in the installed apps of Windows. The window still says Lanjut. The older Lanjut (1.8) has an
  entry `Lanjut`, which this installer never replaces or removes. The installed file is
  `lanjut-desktop.exe`, because the older setup ends each `lanjut.exe` that runs. An update and an uninstall touch only that folder, so the résumés stay.
  On Linux and macOS, this app already has the name of the older one and replaces it. For the same on Windows, change the
  name of the entry and of the file, and let the setup remove the older app: its NSIS setup and its MSI
  (upgrade code `d74b5259-696f-51ba-b46e-b015a9db0a89`). Bring the documents over first (LINUX.md, "Windows").
- The app holds the mutex `org.lanjut.desktop` while it runs (`src/running.rs`). An update and an
  uninstall ask the person to close every Lanjut window first, so Lanjut can save and ask.
- The exe holds the Visual C++ runtime (`.cargo/config.toml`), because a clean PC does not have it.
  `installer.ts` stops if the exe still needs it. A `RUSTFLAGS` variable replaces that setting.
- `scripts/licenses.ts` writes `THIRD-PARTY-LICENSES.txt`: the crates, the Rust library, the icons, and
  the data of other projects. It lies beside the exe, with `LICENSE.txt` and `OFL.txt`.
- `installer.ts` builds the `ship` profile with no smoke test, and takes no exe that holds one. Run the smoke
  test first on `cargo build --profile ship --features smoke`, which differs by that feature only.
  `test-installer.ps1` then starts the real exe.
- Nothing is signed yet, so Windows warns before the installer opens. `--sign=<tool>` signs the app, the
  installer, and the uninstaller with a sign tool of Inno Setup.
- The tests set `LANJUT_MUTEX` and `LANJUT_DATA_DIR`, so they never meet a real Lanjut.

When Windows ends the session, or an installer ends the app, Lanjut saves one last time, for 2 seconds at
most (`src/last_save.rs`). `--smoke-test=ending` sends the messages of Windows to a second hidden copy.

## Where the data is

Each résumé is a JSON file in `%APPDATA%\Lanjut\resumes`. It is the web app's document with the same
`schemaVersion`. Set `LANJUT_DATA_DIR` to use another folder.

- Fields that the app does not know stay in the file.
- A file that is damaged, or that a newer version wrote, stays as it is. The library lists it.
- A save replaces the file in one step, and only when nobody else changed it since it was read.
- The older Lanjut (up to 1.8) kept its documents in the storage of a web view. On Linux and macOS, the
  first start brings them over (`crates/core/src/older/`, and "The move from the older Lanjut" in
  [LINUX.md](LINUX.md) and [MACOS.md](MACOS.md)). Windows has no reader yet: the app asks only whether that folder exists, and an empty library
  then tells how to bring the résumés over (`src/old_lanjut.rs`). `--smoke-test=old-note` uses an invented folder.

## The two crates

- `crates/core`: the document, storage, interchange, layout, and exports. It has no window code.
- `crates/app`: the window. All the copy of the interface is in `src/copy.rs` and
  `src/copy/`.
  A button that stands in a bar, or at the foot of a dialog, goes through `src/bar.rs`: in each
  language it is at most 10 percent wider than in English, or 14 px for a short word. The
  shorter words are in `src/bar/short.rs`, and `--smoke-test=bars` measures them all. "Save",
  "Cancel" and the dialogs about work that can get lost show the whole word of the web (`WHOLE`), and
  `--smoke-test=asks` and `asks-more` check that each word is whole and inside its dialog.

The layout gives a list of marks for each page (`scene.rs`). The preview and the PDF draw the same
marks, so they cannot differ. For the edits on the page, the layout also tells the place in the
document of each printed line (`spot.rs`). That adds no mark.

No test copies to the clipboard of the person. `scripts/own-clipboard.ps1` runs the one test that
copies for real, in a window station with a clipboard of its own.

## Keep it in step with the web app

`crates/core` mirrors `packages/resume/src`. After a change there, write the fixtures again from the
repo root and run the tests:

```bash
bun apps/desktop/scripts/generate-fixtures.ts
bun apps/desktop/scripts/generate-parity-fixtures.ts
bun apps/desktop/scripts/generate-search-fixtures.ts
bun apps/desktop/scripts/generate-letter-fixtures.ts
bun apps/desktop/scripts/generate-letter-page-fixtures.ts
bun apps/desktop/scripts/generate-list-key-fixtures.ts
bun apps/desktop/scripts/generate-interface.ts
bun apps/desktop/scripts/generate-moments.ts
bun apps/desktop/scripts/generate-phone-fixtures.ts
npx biome check --write apps/desktop
```

The phone data (`crates/app/assets/phone`) comes from libphonenumber-js, and its licenses stand beside
it.

The fixtures are the web code's own output, so a test fails where the two differ. A higher
`CURRENT_SCHEMA_VERSION` needs the same step in `crates/core`, which has no migration ladder yet: it
refuses a document from before version 28.
