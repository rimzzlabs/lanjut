//! `lanjut.exe --smoke-test`: opens the real window hidden and without focus,
//! draws the library and the editor with sample résumés, edits, saves, and
//! exports. It works in a folder of its own, never on the person's data.

mod browsing;
mod code;
mod editing;
mod forms;
mod imports;
mod keys;
mod limits;
mod locks;
mod menus;
mod profiles;
mod reach;
mod speed;
mod tracker;
mod unsaved;
mod writing;

use std::cell::Cell;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::{Duration, Instant};

use gpui::{
    AnyWindowHandle, App, AppContext as _, AsyncApp, Context, Entity, Focusable as _, Keystroke,
    Window, px,
};
use gpui_component::{Root, WindowExt as _, input::InputState};
use lanjut_core::fonts::{FILES, FaceId};
use lanjut_core::layout::pages;
use lanjut_core::model::{Resume, sample};
use lanjut_core::store::Store;
use lanjut_core::templates::Template;

use crate::create::Start;
use crate::editor::{Editor, EditorEvent, Input, Part, Tab};
use crate::field::Field;
use crate::files::Format;
use crate::library::LibraryView;
use crate::theme::Choice;
use crate::workspace::{Sheet, Workspace};
use crate::{faces, init, window_options};

type Check<T = ()> = Result<T, String>;

/// The frame of the window takes 16 by 39 of it.
const WIDTH: i32 = 1456;
const HEIGHT: i32 = 939;
const ANIMATION: Duration = Duration::from_millis(400);
const TIMEOUT: Duration = Duration::from_secs(200);

pub const SMOKE: &str = "--smoke-test";
pub const MEASURE: &str = "--measure";
const PICTURES: &str = "--screenshots=";
/// The parts do not need each other, and each has a data folder of its own.
const PARTS: [&str; 13] = [
    "pages", "editor", "profiles", "tracker", "limits", "unsaved", "writing", "reach", "imports",
    "code", "locks", "forms", "keys",
];

fn text(error: impl std::fmt::Display) -> String {
    error.to_string()
}

fn ensure(holds: bool, what: &str) -> Check {
    if holds { Ok(()) } else { Err(what.into()) }
}

fn window_number(window: &Window) -> Check<isize> {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    match HasWindowHandle::window_handle(window)
        .map_err(text)?
        .as_raw()
    {
        RawWindowHandle::Win32(handle) => Ok(handle.hwnd.get()),
        _ => Err("the window is not a Windows window".into()),
    }
}

/// Gives the hidden window the size of a real one. GPUI sets the size of a
/// window only when it first shows, and its own resize would activate it. Call
/// it outside an update, because GPUI hears of the new size at once.
#[allow(unsafe_code)] // A call to Windows, with the handle of an open window.
fn size_hidden(number: isize) -> Check {
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::WindowsAndMessaging::{
        SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOZORDER, SetWindowPos,
    };
    let handle = HWND(number as *mut _);
    let flags = SWP_NOACTIVATE | SWP_NOMOVE | SWP_NOZORDER;
    unsafe { SetWindowPos(handle, None, 0, 0, WIDTH, HEIGHT, flags) }.map_err(text)
}

struct Smoke {
    window: AnyWindowHandle,
    workspace: Entity<Workspace>,
    folder: PathBuf,
    /// Where to write pictures of the frames, for development.
    pictures: Option<PathBuf>,
}

impl Smoke {
    fn update<R>(
        &self,
        cx: &mut AsyncApp,
        act: impl FnOnce(&Entity<Workspace>, &mut Window, &mut App) -> R,
    ) -> Check<R> {
        cx.update_window(self.window, |_, window, cx| {
            act(&self.workspace, window, cx)
        })
        .map_err(text)
    }

    /// Draws a whole frame, although nobody sees the window.
    async fn draw(&self, name: &str, cx: &mut AsyncApp) -> Check {
        // A frame can ask for another one, such as after it measured text.
        for _ in 0..3 {
            self.update(cx, |_, window, cx| {
                window.refresh();
                window.draw(cx).clear(cx);
            })?;
            cx.background_executor()
                .timer(Duration::from_millis(30))
                .await;
        }
        self.settled(cx).await?;
        println!("drew {name}");
        self.picture(name, cx)
    }

    /// Waits for the pages that other threads lay out and draw.
    async fn settled(&self, cx: &mut AsyncApp) -> Check {
        for _ in 0..500 {
            let done = self.update(cx, |workspace, window, cx| {
                window.refresh();
                window.draw(cx).clear(cx);
                workspace.read(cx).is_drawn(cx) && crate::sheet::is_idle(cx)
            })?;
            if done {
                // The fade of the sheets that came last.
                cx.background_executor()
                    .timer(Duration::from_millis(130))
                    .await;
                return self.update(cx, |_, window, cx| {
                    window.refresh();
                    window.draw(cx).clear(cx);
                });
            }
            cx.background_executor()
                .timer(Duration::from_millis(10))
                .await;
        }
        Err("the pages were not drawn in time".into())
    }

    #[cfg(feature = "screenshots")]
    fn picture(&self, name: &str, cx: &mut AsyncApp) -> Check {
        let Some(folder) = &self.pictures else {
            return Ok(());
        };
        let image = self
            .update(cx, |_, window, _| window.render_to_image())?
            .map_err(text)?;
        image.save(folder.join(format!("{name}.png"))).map_err(text)
    }

    #[cfg(not(feature = "screenshots"))]
    fn picture(&self, _: &str, _: &mut AsyncApp) -> Check {
        ensure(self.pictures.is_none(), "this build cannot write pictures")
    }

    fn editor(&self, cx: &mut AsyncApp) -> Check<Entity<Editor>> {
        self.update(cx, |workspace, _, cx| {
            let workspace = workspace.read(cx);
            let editor = workspace.editor.clone();
            editor.filter(|_| workspace.page == crate::workspace::Page::Editor)
        })?
        .ok_or_else(|| "no editor is open".into())
    }

    /// Gives the window its size and the light theme.
    async fn prepare(&self, cx: &mut AsyncApp) -> Check {
        let number = self.update(cx, |_, window, _| window_number(window))??;
        size_hidden(number)?;
        cx.background_executor()
            .timer(Duration::from_millis(100))
            .await;
        let width = self.update(cx, |_, window, _| window.viewport_size().width)?;
        ensure(width > px(600.0), "the hidden window has no room to draw")?;
        self.update(cx, |workspace, window, cx| {
            workspace.update(cx, |workspace, cx| {
                workspace.set_theme(Choice::Light, window, cx);
            });
        })
    }

    async fn check(&self, part: &str, cx: &mut AsyncApp) -> Check {
        self.prepare(cx).await?;
        if part == locks::SECOND {
            return self.second(cx).await;
        }
        self.draw("library-empty", cx).await?;
        self.library(cx).await?;
        match part {
            "pages" => {
                self.menus(cx).await?;
                self.dialogs(cx).await?;
                self.browse(cx).await?;
                self.set_dark(cx)?;
                self.draw("library-dark", cx).await?;
                self.update(cx, |workspace, window, cx| {
                    workspace.update(cx, |workspace, cx| workspace.show_templates(window, cx));
                })?;
                self.draw("template-dark", cx).await?;
                self.trouble(cx).await?;
                self.fonts(cx)
            }
            "editor" => {
                self.editing(cx).await?;
                self.order(cx).await?;
                self.tabs(cx).await?;
                self.sections(cx).await?;
                self.exports(cx)?;
                self.set_dark(cx)?;
                self.dark(cx).await
            }
            "profiles" => self.people(cx).await,
            "tracker" => self.applications(cx).await,
            "reach" => self.reach(cx).await,
            "imports" => {
                self.open_sample(cx).await?;
                self.imports(cx).await
            }
            "locks" => {
                self.open_sample(cx).await?;
                self.locks(cx).await
            }
            "forms" => self.forms(cx).await,
            "keys" => self.keys(cx).await,
            "code" => {
                self.open_sample(cx).await?;
                self.code_mode(cx).await
            }
            "limits" => {
                self.open_sample(cx).await?;
                self.digits_only(cx)?;
                self.limits(cx).await
            }
            "unsaved" => {
                self.open_sample(cx).await?;
                self.unsaved_work(cx).await
            }
            "writing" => {
                self.open_sample(cx).await?;
                self.writing(cx).await
            }
            _ => Err(format!("there is no part {part}")),
        }
    }

    fn set_dark(&self, cx: &mut AsyncApp) -> Check {
        self.update(cx, |workspace, window, cx| {
            workspace.update(cx, |workspace, cx| {
                workspace.set_theme(Choice::Dark, window, cx);
            });
        })
    }

    /// Opens two résumés, and stays on the second one.
    async fn open_sample(&self, cx: &mut AsyncApp) -> Check {
        self.update(cx, |workspace, window, cx| {
            workspace.update(cx, |workspace, cx| {
                let all = workspace.library.read(cx).resumes();
                for resume in all.iter().take(2) {
                    workspace.open(&resume.id, window, cx);
                }
            });
        })?;
        self.draw("opened", cx).await
    }

    async fn library(&self, cx: &mut AsyncApp) -> Check {
        let samples = [
            ("en", Template::Awal),
            ("id", Template::Ketat),
            ("zh", Template::Klasik),
        ];
        for (language, template) in samples {
            let mut resume = sample(language, &format!("Sample {language}"));
            resume.template_id = template.id().into();
            self.update(cx, |workspace, window, cx| {
                let library = workspace.read(cx).library.clone();
                library.update(cx, |library, cx| library.create(&resume, &[], window, cx));
            })?;
            self.draw(&format!("editor-{}", template.id()), cx).await?;
            self.editor(cx)?;
            self.update(cx, |workspace, window, cx| {
                workspace.update(cx, |workspace, cx| workspace.close(window, cx));
            })?;
        }
        self.draw("library", cx).await?;
        let count = self.update(cx, |workspace, _, cx| {
            workspace.read(cx).library.read(cx).library().resumes.len()
        })?;
        ensure(count == 3, "the library does not list the new résumés")
    }

    /// Shows one thing over the library and gives it time to come in.
    async fn overlay(
        &self,
        name: &str,
        cx: &mut AsyncApp,
        show: impl FnOnce(&mut Workspace, &mut Window, &mut Context<Workspace>),
    ) -> Check {
        self.update(cx, |workspace, window, cx| {
            workspace.update(cx, |workspace, cx| show(workspace, window, cx));
        })?;
        // It comes in with an animation that starts with a frame.
        self.draw(name, cx).await?;
        cx.background_executor().timer(ANIMATION).await;
        self.draw(name, cx).await
    }

    async fn dialogs(&self, cx: &mut AsyncApp) -> Check {
        type Ask = fn(&mut LibraryView, &Resume, &mut Window, &mut Context<LibraryView>);
        let asks: [(&str, Ask); 3] = [
            ("dialog-rename", LibraryView::ask_rename),
            ("dialog-download", LibraryView::download),
            ("dialog-delete", LibraryView::ask_delete),
        ];
        for (name, ask) in asks {
            self.overlay(name, cx, |workspace, window, cx| {
                workspace.library.update(cx, |library, cx| {
                    let resume = library.resumes()[0].clone();
                    ask(library, &resume, window, cx);
                });
            })
            .await?;
            let open = self.update(cx, |_, window, cx| {
                let open = window.has_active_dialog(cx);
                window.close_all_dialogs(cx);
                open
            })?;
            ensure(open, "a dialog did not open")?;
        }
        self.overlay("menu-settings", cx, |workspace, window, cx| {
            workspace.show_settings(true, window, cx);
        })
        .await?;
        self.overlay("menu-profile", cx, |workspace, window, cx| {
            workspace.show_settings(false, window, cx);
            workspace.profile_open = true;
            cx.notify();
        })
        .await?;
        self.overlay("sheet-preferences", cx, |workspace, window, cx| {
            workspace.profile_open = false;
            workspace.show_sheet(Sheet::Preferences, window, cx);
        })
        .await?;
        let escape = Keystroke::parse("escape").map_err(text)?;
        self.update(cx, |_, window, cx| window.dispatch_keystroke(escape, cx))?;
        let closed = self.update(cx, |workspace, _, cx| workspace.read(cx).sheet.is_none())?;
        ensure(closed, "Escape did not close the sheet")?;
        self.overlay("library-folded", cx, |workspace, window, cx| {
            workspace.folded = true;
            workspace
                .library
                .update(cx, |library, cx| library.set_list(true, window, cx));
        })
        .await?;
        self.overlay("library-again", cx, |workspace, window, cx| {
            workspace.folded = false;
            workspace
                .library
                .update(cx, |library, cx| library.set_list(false, window, cx));
        })
        .await?;
        self.create_with_sheet(cx).await
    }

    /// The two steps of the sheet make a résumé, and the editor takes the
    /// focus, so its keys work at once.
    async fn create_with_sheet(&self, cx: &mut AsyncApp) -> Check {
        self.overlay("sheet-create", cx, |workspace, window, cx| {
            workspace.create(Start::Sample, None, None, window, cx);
        })
        .await?;
        let sheet = self.update(cx, |workspace, _, cx| match &workspace.read(cx).sheet {
            Some(Sheet::Create(sheet)) => Some(sheet.clone()),
            _ => None,
        })?;
        let sheet = sheet.ok_or("the create sheet did not open")?;
        self.update(cx, |_, _, cx| {
            sheet.update(cx, |sheet, cx| sheet.go(true, cx));
        })?;
        self.draw("sheet-content", cx).await?;
        self.update(cx, |_, _, cx| {
            sheet.update(cx, |sheet, cx| sheet.submit(cx));
        })?;
        self.draw("editor-created", cx).await?;
        let editor = self.editor(cx)?;
        let (focused, closed) = self.update(cx, |workspace, window, cx| {
            let focused = editor.focus_handle(cx).contains_focused(window, cx);
            (focused, workspace.read(cx).sheet.is_none())
        })?;
        ensure(closed, "the sheet did not close")?;
        ensure(focused, "a new résumé opens without the focus")?;
        let resume = self.update(cx, |_, _, cx| editor.read(cx).resume().clone())?;
        self.update(cx, |workspace, window, cx| {
            workspace.update(cx, |workspace, cx| {
                workspace.close(window, cx);
                workspace
                    .library
                    .update(cx, |library, cx| library.delete(&resume, window, cx));
            });
        })?;
        let store = Store::open(&self.folder).map_err(text)?;
        let gone = store.read_resume(&resume.id).map_err(text)?.is_none();
        ensure(gone, "the résumé was not deleted")
    }

    fn exports(&self, cx: &mut AsyncApp) -> Check {
        let editor = self.editor(cx)?;
        let resume = self.update(cx, |_, _, cx| editor.read(cx).resume().clone())?;
        for template in Template::ALL {
            let mut resume = resume.clone();
            resume.template_id = template.id().into();
            let started = Instant::now();
            let count = pages(&resume, template).len();
            println!(
                "{} laid out {count} pages in {:?}",
                template.name(),
                started.elapsed()
            );
            for format in Format::ALL {
                let bytes = format.bytes(&resume)?;
                ensure(bytes.len() > 500, "an export is empty")?;
            }
        }
        Ok(())
    }

    /// Checks that Windows draws each face with the outlines that the layout
    /// measured. Another font of the same name would draw wrong glyphs.
    fn fonts(&self, cx: &mut AsyncApp) -> Check {
        self.update(cx, |_, _, cx| {
            let mut wrong = Vec::new();
            for (index, file) in FILES.iter().enumerate() {
                if faces::DRAWN_BOLDER.contains(&(file.family, file.weight)) {
                    continue;
                }
                faces::load_family(file.family, cx);
                let face = FaceId(index);
                if !faces::id(face, cx).is_some_and(|id| faces::matches(face, id, cx)) {
                    wrong.push(format!(
                        "{} {}{}",
                        file.family,
                        file.weight,
                        if file.italic { " italic" } else { "" }
                    ));
                }
            }
            if wrong.is_empty() {
                println!(
                    "{} of {} font faces match",
                    FILES.len() - faces::DRAWN_BOLDER.len(),
                    FILES.len()
                );
                Ok(())
            } else {
                Err(format!(
                    "Windows draws other fonts for: {}",
                    wrong.join(", ")
                ))
            }
        })?
    }
}

async fn start(
    window: gpui::Task<gpui::Result<gpui::WindowHandle<Root>>>,
    workspace: Rc<Cell<Option<Entity<Workspace>>>>,
    folder: PathBuf,
    pictures: Option<PathBuf>,
    part: &str,
    cx: &mut AsyncApp,
) -> Check {
    let window = window.await.map_err(text)?;
    let workspace = workspace.take().ok_or("the window has no content")?;
    let smoke = Smoke {
        window: window.into(),
        workspace,
        folder,
        pictures,
    };
    if part == MEASURE {
        smoke.measure(cx).await
    } else {
        smoke.check(part, cx).await
    }
}

fn pictures_folder() -> Option<PathBuf> {
    let argument = std::env::args()
        .find_map(|argument| argument.strip_prefix(PICTURES).map(ToString::to_string))?;
    Some(argument.into())
}

fn remove(folder: &Path) {
    if let Err(error) = std::fs::remove_dir_all(folder) {
        eprintln!("could not remove {}: {error}", folder.display());
    }
}

/// Runs every part, each as a program of its own. A few run at the same time,
/// because more windows than that can make Windows reset the graphics card.
pub fn run_all() -> i32 {
    let mut failed = Vec::new();
    for parts in PARTS.chunks(3) {
        let started = parts.iter().map(|part| {
            let mut program = std::process::Command::new(std::env::current_exe()?);
            program.arg(format!("{SMOKE}={part}"));
            program.args(std::env::args().filter(|argument| argument.starts_with(PICTURES)));
            program.spawn()
        });
        let started: Vec<_> = started.collect();
        for (part, program) in parts.iter().zip(started) {
            let done = program.and_then(|mut program| program.wait());
            if !done.is_ok_and(|done| done.success()) {
                failed.push(*part);
            }
        }
    }
    if failed.is_empty() {
        println!("smoke test passed");
        return 0;
    }
    eprintln!("smoke test failed in: {}", failed.join(", "));
    1
}

/// Runs one part, and gives the exit code of the program.
pub fn run(part: String) -> i32 {
    // The second window of a part works in the folder of the first.
    let given = std::env::args()
        .find_map(|argument| argument.strip_prefix(locks::FOLDER).map(PathBuf::from));
    let is_first = given.is_none();
    let own = || std::env::temp_dir().join(format!("lanjut-smoke-{}", std::process::id()));
    let folder = given.unwrap_or_else(own);
    let store = match Store::open(&folder) {
        Ok(store) => store,
        Err(error) => {
            eprintln!("smoke test failed: {error}");
            return 1;
        }
    };
    let done = part.clone();
    let result = Rc::new(Cell::new(Err("the app stopped early".to_string())));
    let outcome = result.clone();
    let data = folder.clone();
    gpui_platform::application()
        .with_assets(crate::icons::Assets)
        .run(move |cx| {
            init(cx);
            let workspace = Rc::new(Cell::new(None));
            let slot = workspace.clone();
            let window = cx.open_window(window_options(false, cx), move |window, cx| {
                let workspace = cx.new(|cx| Workspace::new(store, window, cx));
                slot.set(Some(workspace.clone()));
                cx.new(|cx| Root::new(workspace, window, cx))
            });
            let late = outcome.clone();
            cx.spawn(async move |cx| {
                cx.background_executor().timer(TIMEOUT).await;
                late.set(Err("it took too long".into()));
                cx.update(|cx| cx.quit());
            })
            .detach();
            cx.spawn(async move |cx| {
                let done = start(window, workspace, data, pictures_folder(), &part, cx).await;
                outcome.set(done);
                cx.update(|cx| cx.quit());
            })
            .detach();
        });
    if is_first {
        remove(&folder);
    }
    match result.replace(Ok(())) {
        Ok(()) => {
            println!("{done} passed");
            0
        }
        Err(error) => {
            eprintln!("{done} failed: {error}");
            1
        }
    }
}
