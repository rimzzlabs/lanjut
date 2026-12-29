//! `lanjut.exe --smoke-test`: opens the real window hidden and without focus,
//! draws the library and the editor with sample résumés, edits, saves, and
//! exports. It works in a folder of its own, never on the person's data.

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
use lanjut_core::layout::{Template, pages};
use lanjut_core::model::{Resume, sample};
use lanjut_core::store::Store;

use crate::create::Start;
use crate::editor::{Editor, Input, Panel};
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
const TIMEOUT: Duration = Duration::from_secs(50);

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
        println!("drew {name}");
        self.picture(name, cx)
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
        self.update(cx, |workspace, _, cx| workspace.read(cx).editor.clone())?
            .ok_or_else(|| "no editor is open".into())
    }

    async fn check(&self, cx: &mut AsyncApp) -> Check {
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
        })?;
        self.draw("library-empty", cx).await?;
        self.library(cx).await?;
        self.dialogs(cx).await?;
        self.editing(cx).await?;
        self.sections(cx).await?;
        self.exports(cx)?;
        self.update(cx, |workspace, window, cx| {
            workspace.update(cx, |workspace, cx| {
                workspace.set_theme(Choice::Dark, window, cx);
            });
        })?;
        self.draw("editor-dark", cx).await?;
        self.update(cx, |workspace, window, cx| {
            workspace.update(cx, |workspace, cx| workspace.close(window, cx));
        })?;
        self.draw("library-dark", cx).await?;
        self.trouble(cx).await?;
        self.fonts(cx)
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
                library.update(cx, |library, cx| library.create(&resume, window, cx));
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
            workspace.show_settings(window, cx);
        })
        .await?;
        self.overlay("menu-profile", cx, |workspace, window, cx| {
            workspace.close_settings(window, cx);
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
            workspace.create(Start::Sample, None, window, cx);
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

    /// A damaged file, a template that this app cannot draw, and a file that
    /// another program changed.
    async fn trouble(&self, cx: &mut AsyncApp) -> Check {
        let store = Store::open(&self.folder).map_err(text)?;
        let damaged = store.resume_path("damaged");
        std::fs::write(&damaged, "{ not json").map_err(text)?;
        let mut other = sample("en", "Another template");
        other.template_id = "not-in-this-app".into();
        store
            .save_resume(&other, None)
            .map_err(|_| "could not save")?;
        self.update(cx, |workspace, window, cx| {
            workspace.update(cx, |workspace, cx| workspace.close(window, cx));
        })?;
        cx.background_executor().timer(ANIMATION).await;
        self.draw("library-damaged", cx).await?;
        let listed = self.update(cx, |workspace, _, cx| {
            workspace
                .read(cx)
                .library
                .read(cx)
                .library()
                .bad_files
                .len()
        })?;
        ensure(listed == 1, "the damaged file is not listed")?;

        self.update(cx, |workspace, window, cx| {
            workspace.update(cx, |workspace, cx| workspace.open(&other.id, window, cx));
        })?;
        self.draw("editor-other-template", cx).await?;
        let editor = self.editor(cx)?;
        let mut theirs = store
            .read_resume(&other.id)
            .map_err(text)?
            .and_then(Result::ok)
            .ok_or("the résumé is gone")?;
        theirs.title = "Their version".into();
        store
            .save_resume(&theirs, theirs.revision)
            .map_err(|_| "could not save")?;
        self.type_text(&editor, "Mine", cx)?;
        let conflict = self.update(cx, |_, _, cx| {
            editor.update(cx, |editor, cx| !editor.save(cx) && editor.has_conflict())
        })?;
        ensure(conflict, "a save replaced the work of another program")?;
        self.draw("editor-conflict", cx).await?;
        self.update(cx, |_, window, cx| {
            editor.update(cx, |editor, cx| editor.keep_as_copy(window, cx));
        })?;
        let library = store.load().map_err(text)?;
        let has = |test: &dyn Fn(&Resume) -> bool| library.resumes.iter().any(test);
        ensure(
            has(&|resume| resume.title == "Their version")
                && has(&|resume| resume.header.fields.plain("firstName") == "Mine"),
            "one of the two versions is gone",
        )?;
        ensure(damaged.is_file(), "the damaged file is gone")
    }

    async fn editing(&self, cx: &mut AsyncApp) -> Check {
        let store = Store::open(&self.folder).map_err(text)?;
        let library = store.load().map_err(text)?;
        let resume = library
            .resumes
            .iter()
            .find(|resume| resume.language == "en")
            .ok_or("the sample is not on disk")?;
        let id = resume.id.clone();
        self.update(cx, |workspace, window, cx| {
            workspace.update(cx, |workspace, cx| workspace.open(&id, window, cx));
        })?;
        self.draw("editor-header", cx).await?;
        let editor = self.editor(cx)?;
        let started = Instant::now();
        self.type_text(&editor, "Smoke", cx)?;
        println!("one edit took {:?}", started.elapsed());
        self.draw("editor-edited", cx).await?;
        // The autosave writes after a pause.
        cx.background_executor()
            .timer(Duration::from_millis(1200))
            .await;
        let stored = store
            .read_resume(&id)
            .map_err(text)?
            .and_then(Result::ok)
            .ok_or("the résumé is gone")?;
        ensure(
            stored.header.fields.plain("firstName") == "Smoke",
            "the edit was not saved",
        )?;
        // Ctrl+Z in a focused text field goes to the document's own undo.
        let input = self
            .first_name(&editor, cx)?
            .ok_or("the form has no first name")?;
        self.update(cx, |_, window, cx| {
            input.update(cx, |input, cx| input.focus(window, cx));
        })?;
        self.draw("editor-focused", cx).await?;
        let undo = Keystroke::parse("ctrl-z").map_err(text)?;
        self.update(cx, |_, window, cx| window.dispatch_keystroke(undo, cx))?;
        let undone = self.update(cx, |_, _, cx| {
            let first = Field::Header("firstName").read(editor.read(cx).resume());
            first.as_deref() == Some(input.read(cx).value().as_ref())
                && first.as_deref() != Some("Smoke")
                && editor.read(cx).session.can_redo()
        })?;
        ensure(undone, "Ctrl+Z did not undo in the document and the field")
    }

    fn first_name(
        &self,
        editor: &Entity<Editor>,
        cx: &mut AsyncApp,
    ) -> Check<Option<Entity<InputState>>> {
        self.update(cx, |_, _, cx| {
            match editor.read(cx).inputs.get(&Field::Header("firstName")) {
                Some((Input::Line(state), _)) => Some(state.clone()),
                _ => None,
            }
        })
    }

    /// Types into the first name as a keyboard does, and not through the model.
    fn type_text(&self, editor: &Entity<Editor>, value: &str, cx: &mut AsyncApp) -> Check {
        let field = Field::Header("firstName");
        let state = self
            .first_name(editor, cx)?
            .ok_or("the form has no first name")?;
        self.update(cx, |_, window, cx| {
            state.update(cx, |state, cx| {
                state.replace_all(value.to_string(), window, cx)
            });
        })?;
        let reached = self.update(cx, |_, _, cx| {
            field.read(editor.read(cx).resume()).as_deref() == Some(value)
        })?;
        ensure(reached, "typing did not reach the résumé")
    }

    /// Opens every card of the form once.
    async fn sections(&self, cx: &mut AsyncApp) -> Check {
        let editor = self.editor(cx)?;
        let sections = self.update(cx, |_, _, cx| editor.read(cx).resume().sections.clone())?;
        let panels = std::iter::once((Panel::Document, None, "document".to_string())).chain(
            sections.into_iter().map(|section| {
                let entry = section.entries.first().map(|entry| entry.id.clone());
                (Panel::Section(section.id), entry, section.type_id)
            }),
        );
        for (panel, entry, name) in panels {
            self.update(cx, |_, _, cx| {
                editor.update(cx, |editor, cx| {
                    editor.panel = Some(panel);
                    editor.entry = entry;
                    cx.notify();
                });
            })?;
            self.draw(&format!("form-{name}"), cx).await?;
        }
        let pages = self.update(cx, |_, _, cx| {
            editor.read(cx).preview().read(cx).page_count()
        })?;
        ensure(pages > 0, "the preview has no page")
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
    smoke.check(cx).await
}

fn pictures_folder() -> Option<PathBuf> {
    let argument = std::env::args().find_map(|argument| {
        argument
            .strip_prefix("--screenshots=")
            .map(ToString::to_string)
    })?;
    Some(argument.into())
}

fn remove(folder: &Path) {
    if let Err(error) = std::fs::remove_dir_all(folder) {
        eprintln!("could not remove {}: {error}", folder.display());
    }
}

/// Gives the exit code of the program.
pub fn run() -> i32 {
    let folder = std::env::temp_dir().join(format!("lanjut-smoke-{}", std::process::id()));
    let store = match Store::open(&folder) {
        Ok(store) => store,
        Err(error) => {
            eprintln!("smoke test failed: {error}");
            return 1;
        }
    };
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
                let done = start(window, workspace, data, pictures_folder(), cx).await;
                outcome.set(done);
                cx.update(|cx| cx.quit());
            })
            .detach();
        });
    remove(&folder);
    match result.replace(Ok(())) {
        Ok(()) => {
            println!("smoke test passed");
            0
        }
        Err(error) => {
            eprintln!("smoke test failed: {error}");
            1
        }
    }
}
