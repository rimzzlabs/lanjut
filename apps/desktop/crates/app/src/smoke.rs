//! `lanjut.exe --smoke-test`: opens the real window hidden and without focus,
//! draws the library and the editor with sample résumés, edits, saves, and
//! exports. It works in a folder of its own, never on the person's data.

mod answers;
mod asks;
mod bars;
mod browsing;
mod buttons;
mod changes;
mod code;
mod cover_locks;
mod cover_motion;
mod cover_text;
mod covers;
mod edge_keys;
mod editing;
mod ending;
mod first;
mod folds;
mod forms;
#[cfg(feature = "screenshots")]
mod fresh;
mod glides;
mod imports;
mod keys;
mod limits;
mod locks;

mod drags;
mod head;
mod hovers;
mod letters;
mod looks;
mod marks;
mod menus;
mod morph;
mod morph_more;
mod names;
mod narrow;
mod narrow_focus;
mod nav;
mod old_note;
mod own_words;
mod page;
mod page_contacts;
mod page_gone;
mod page_locks;
mod page_points;
mod page_rest;
mod page_values;
mod points;
mod profiles;
mod reach;
mod report;
mod returns;
#[cfg(feature = "screenshots")]
mod rings;
mod row_press;
mod rows;
mod run;
mod similar;
mod sizes;
mod slides;
mod speed;
mod splash;
mod toasts;
mod tongues;
mod tours;
mod tracker;
mod unsaved;
mod window;
mod words;
mod writing;

pub use run::{run, run_all};

use std::cell::Cell;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::{Duration, Instant};

use gpui::{
    AnyWindowHandle, App, AppContext as _, AsyncApp, Context, Entity, Focusable as _, Keystroke,
    Window, px,
};
use gpui_component::{WindowExt as _, input::InputState};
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
use crate::titlebar::STRIP;
use crate::workspace::{Sheet, Workspace};
use crate::{faces, init};

type Check<T = ()> = Result<T, String>;

/// The frame of the window takes 16 by 8 of it.
const WIDTH: i32 = 1456;
const HEIGHT: i32 = 908 + speed::LOWER as i32;
const ANIMATION: Duration = Duration::from_millis(400);
const TIMEOUT: Duration = Duration::from_secs(400);

pub const SMOKE: &str = "--smoke-test";
pub const MEASURE: &str = "--measure";
const PICTURES: &str = "--screenshots=";
/// The parts do not need each other, and each has a data folder of its own.
const PARTS: [&str; 49] = [
    "pages",
    "editor",
    "profiles",
    "tracker",
    "limits",
    "unsaved",
    "writing",
    "answers",
    "points",
    "similar",
    "reach",
    "report",
    "imports",
    "code",
    "locks",
    "forms",
    "keys",
    "words",
    "rows",
    "marks",
    "slides",
    "buttons",
    "head",
    "folds",
    "letters",
    "covers",
    "cover-text",
    "cover-locks",
    "cover-motion",
    "morph",
    "splash",
    "changes",
    "morph-more",
    "hovers",
    "looks",
    "names",
    "nav",
    "returns",
    "rings",
    "rings-beside",
    "sizes",
    "drags",
    "glides",
    "toasts",
    "bars",
    "asks",
    "asks-more",
    "own-words",
    "ending",
];

fn text(error: impl std::fmt::Display) -> String {
    error.to_string()
}

fn ensure(holds: bool, what: &str) -> Check {
    if holds { Ok(()) } else { Err(what.into()) }
}

struct Smoke {
    window: AnyWindowHandle,
    workspace: Entity<Workspace>,
    folder: PathBuf,
    /// Where to write pictures of the frames, for development.
    pictures: Option<PathBuf>,
}

impl Smoke {
    /// How far an edge can be from its place because it stands on a whole pixel
    /// of the screen. It is nothing at a round scale.
    fn snap(&self, cx: &mut AsyncApp) -> Check<f32> {
        self.update(cx, |_, window, _| {
            let scale = window.scale_factor();
            if scale.fract() == 0.0 {
                0.0
            } else {
                0.5 / scale
            }
        })
    }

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
        self.shows_what_is_new(cx).await?;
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
        self.shows_what_is_new(cx).await?;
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
                return self.rest(cx).await;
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

    #[cfg(not(feature = "screenshots"))]
    #[expect(
        clippy::unused_async,
        reason = "only a build with pictures compares them"
    )]
    async fn shows_what_is_new(&self, _: &mut AsyncApp) -> Check {
        Ok(())
    }

    fn editor(&self, cx: &mut AsyncApp) -> Check<Entity<Editor>> {
        self.update(cx, |workspace, _, cx| {
            let workspace = workspace.read(cx);
            let editor = workspace.editor.clone();
            editor.filter(|_| workspace.page == crate::workspace::Page::Editor)
        })?
        .ok_or_else(|| "no editor is open".into())
    }

    async fn check(&self, part: &str, cx: &mut AsyncApp) -> Check {
        self.prepare(cx).await?;
        match part {
            locks::SECOND => return self.second(cx).await,
            tours::PART => return self.guided(cx).await,
            first::PART => return self.first_start(cx).await,
            old_note::PART => return self.old_note(cx).await,
            cover_locks::SECOND => return self.cover_second(cx).await,
            page_locks::SECOND => return self.page_second(cx).await,
            ending::SECOND => return self.to_be_ended(cx).await,
            _ => {}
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
            "points" => self.sub_points(cx).await,
            "answers" => self.formatted_answers(cx).await,
            "similar" => self.similar(cx).await,
            "reach" => self.reach(cx).await,
            "report" => self.report_sheet(cx).await,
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
            "rows" => self.rows(cx).await,
            "marks" => self.marks(cx).await,
            "slides" => self.slides(cx).await,
            "buttons" => self.buttons(cx).await,
            "head" => self.heads(cx).await,
            "folds" => self.folds(cx).await,
            "letters" => self.letters(cx).await,
            "covers" => {
                self.open_sample(cx).await?;
                self.covers(cx).await
            }
            "cover-locks" => {
                self.open_sample(cx).await?;
                self.cover_locks(cx).await
            }
            "cover-motion" => {
                self.open_sample(cx).await?;
                self.cover_motion(cx).await
            }
            "cover-text" => {
                self.open_sample(cx).await?;
                self.cover_text(cx).await
            }
            "morph" => self.morph(cx).await,
            "splash" => self.splash(cx).await,
            "changes" => self.changes(cx).await,
            "morph-more" => self.morph_more(cx).await,
            "hovers" => self.hovers(cx).await,
            "looks" => self.looks(cx).await,
            "names" => self.names(cx).await,
            "nav" => self.nav(cx).await,
            "returns" => self.returns(cx).await,
            #[cfg(feature = "screenshots")]
            "rings" => self.rings(cx).await,
            #[cfg(feature = "screenshots")]
            "rings-beside" => self.rings_beside(cx).await,
            #[cfg(not(feature = "screenshots"))]
            "rings" | "rings-beside" => Ok(()),
            "sizes" => self.sizes(cx).await,
            sizes::PICTURES => self.size_pictures(cx).await,
            _ if part.starts_with(tongues::PICTURES) => self.tongue(part, cx).await,
            "drags" => self.drags(cx).await,
            "glides" => self.glides_all(cx).await,
            "toasts" => self.toasts_part(cx).await,
            "words" => self.words(cx).await,
            "bars" => self.bar_widths(cx).await,
            "asks" => self.whole_asks(cx).await,
            "asks-more" => self.more_asks(cx).await,
            "own-words" => self.own_words(cx).await,
            "ending" => self.ending(cx).await,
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
            "narrow" => {
                self.open_sample(cx).await?;
                self.narrow(cx).await
            }
            _ if part.starts_with("page") && part != "pages" => {
                self.open_sample(cx).await?;
                self.page_part(part, cx).await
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

    /// One picture in the light theme and one in the dark.
    async fn draw_both(&self, name: &str, cx: &mut AsyncApp) -> Check {
        self.draw(name, cx).await?;
        let theme = self.update(cx, |workspace, _, cx| workspace.read(cx).theme)?;
        self.set_dark(cx)?;
        self.draw(&format!("{name}-dark"), cx).await?;
        self.update(cx, |workspace, window, cx| {
            workspace.update(cx, |workspace, cx| workspace.set_theme(theme, window, cx));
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
        ensure(
            count == 3,
            &format!("the library lists {count} résumés, and not the 3 new ones"),
        )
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
        self.draw_both("sheet-preferences", cx).await?;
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
