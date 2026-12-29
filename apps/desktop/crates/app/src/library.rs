//! The list of résumés, with what a person does to a whole résumé.

use std::collections::HashMap;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;

use gpui::{
    AnyElement, App, AppContext as _, Context, EventEmitter, ExternalPaths, Image, ImageFormat,
    InteractiveElement as _, IntoElement, ParentElement as _, PathPromptOptions, Render,
    SharedString, Styled as _, Window, div, img, prelude::FluentBuilder as _, px,
};
use gpui_component::{
    ActiveTheme as _, Sizable as _, WindowExt as _,
    alert::Alert,
    button::{Button, ButtonVariant, ButtonVariants as _},
    dialog::DialogFooter,
    h_flex,
    input::{Input, InputState},
    menu::{DropdownMenu as _, PopupMenuItem},
    notification::Notification,
    scroll::ScrollableElement as _,
    v_flex,
};
use gpui_kit_assets::IconName;
use lanjut_core::layout::{Template, pages};
use lanjut_core::model::{Resume, now_iso};
use lanjut_core::scene::Scene;
use lanjut_core::store::{BadFile, Library, SaveError, Store};

use crate::copy::{self, library as text};
use crate::create::CreateForm;
use crate::files::{self, Format};
use crate::theme::Choice;
use crate::{faces, page, problems, theme, when};

static LOGO: &[u8] = include_bytes!("../../../../web/public/favicon.svg");

pub enum LibraryEvent {
    Open(String),
    Theme(Choice),
}

pub struct LibraryView {
    store: Rc<Store>,
    library: Library,
    error: Option<String>,
    /// The first page of each résumé, by id, with the edit that it shows.
    thumbnails: HashMap<String, (String, Arc<Scene>)>,
    theme: Choice,
    logo: Arc<Image>,
}

impl EventEmitter<LibraryEvent> for LibraryView {}

fn shown_title(resume: &Resume) -> &str {
    let title = resume.title.trim();
    if title.is_empty() {
        text::UNTITLED
    } else {
        title
    }
}

impl LibraryView {
    pub fn new(store: Rc<Store>, theme: Choice, cx: &mut Context<Self>) -> Self {
        let mut view = Self {
            store,
            library: Library::default(),
            error: None,
            thumbnails: HashMap::new(),
            theme,
            logo: Arc::new(Image::from_bytes(ImageFormat::Svg, LOGO.to_vec())),
        };
        view.reload(cx);
        view
    }

    pub fn library(&self) -> &Library {
        &self.library
    }

    pub fn reload(&mut self, cx: &mut Context<Self>) {
        match self.store.load() {
            Ok(library) => {
                self.library = library;
                self.error = None;
            }
            Err(error) => self.error = Some(error.to_string()),
        }
        let resumes = &self.library.resumes;
        self.thumbnails.retain(|id, (edited, _)| {
            resumes
                .iter()
                .any(|resume| resume.id == *id && resume.updated_at == *edited)
        });
        cx.notify();
    }

    fn thumbnail(&mut self, resume: &Resume, cx: &mut Context<Self>) -> Arc<Scene> {
        if let Some((_, scene)) = self.thumbnails.get(&resume.id) {
            return scene.clone();
        }
        let first = pages(resume, Template::of(resume))
            .into_iter()
            .next()
            .unwrap_or_default();
        faces::load([&first], cx);
        let scene = Arc::new(first);
        self.thumbnails.insert(
            resume.id.clone(),
            (resume.updated_at.clone(), scene.clone()),
        );
        scene
    }

    fn after(
        &mut self,
        result: Result<(), SaveError>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Err(error) = result {
            files::failed(copy::save::FAILED, problems::save_error(&error), window, cx);
        }
        self.reload(cx);
    }

    pub fn ask_create(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let form = cx.new(|cx| CreateForm::new(window, cx));
        let view = cx.entity();
        window.open_dialog(cx, move |dialog, _, _| {
            let (submit, view) = (form.clone(), view.clone());
            let create = Rc::new(move |window: &mut Window, cx: &mut App| {
                let resume = submit.read(cx).resume(cx);
                view.update(cx, |view, cx| view.create(&resume, window, cx));
            });
            let confirm = create.clone();
            dialog
                .title(copy::create::TITLE)
                .child(form.clone())
                .on_ok(move |_, window, cx| {
                    confirm(window, cx);
                    true
                })
                .footer(footer(copy::create::CREATE, create))
        });
    }

    pub fn create(&mut self, resume: &Resume, window: &mut Window, cx: &mut Context<Self>) {
        let result = self.store.save_resume(resume, None).map(|_| ());
        let created = result.is_ok();
        self.after(result, window, cx);
        if created {
            cx.emit(LibraryEvent::Open(resume.id.clone()));
        }
    }

    fn ask_rename(&mut self, resume: &Resume, window: &mut Window, cx: &mut Context<Self>) {
        let title = resume.title.clone();
        let input = cx.new(|cx| InputState::new(window, cx).default_value(title));
        let (view, id) = (cx.entity(), resume.id.clone());
        window.open_dialog(cx, move |dialog, _, _| {
            let (state, view, id) = (input.clone(), view.clone(), id.clone());
            let rename = Rc::new(move |window: &mut Window, cx: &mut App| {
                let title = state.read(cx).value().trim().to_string();
                if !title.is_empty() {
                    view.update(cx, |view, cx| view.rename(&id, &title, window, cx));
                }
            });
            let confirm = rename.clone();
            dialog
                .title(copy::rename::TITLE)
                .child(Input::new(&input).aria_label(copy::create::NAME))
                .on_ok(move |_, window, cx| {
                    confirm(window, cx);
                    true
                })
                .footer(footer(copy::rename::SAVE, rename))
        });
    }

    fn rename(&mut self, id: &str, title: &str, window: &mut Window, cx: &mut Context<Self>) {
        let Some(resume) = self.library.resumes.iter().find(|resume| resume.id == id) else {
            return;
        };
        let mut next = resume.clone();
        next.title = title.into();
        next.updated_at = now_iso();
        let expected = Some(resume.revision.unwrap_or(0));
        let result = self.store.save_resume(&next, expected).map(|_| ());
        self.after(result, window, cx);
    }

    fn duplicate(&mut self, resume: &Resume, window: &mut Window, cx: &mut Context<Self>) {
        let copy = resume.duplicate(&text::copy_of(shown_title(resume)));
        let result = self.store.save_resume(&copy, None).map(|_| ());
        self.after(result, window, cx);
    }

    pub fn ask_delete(&mut self, resume: &Resume, window: &mut Window, cx: &mut Context<Self>) {
        let (view, id) = (cx.entity(), resume.id.clone());
        let title = text::delete_title(shown_title(resume));
        window.open_alert_dialog(cx, move |alert, _, _| {
            let (view, id) = (view.clone(), id.clone());
            alert
                .title(title.clone())
                .description(text::DELETE_BODY)
                .show_cancel(true)
                .cancel_text(copy::create::CANCEL)
                .ok_text(text::DELETE)
                .ok_variant(ButtonVariant::Danger)
                .on_ok(move |_, window, cx| {
                    view.update(cx, |view, cx| {
                        let result = view.store.delete_resume(&id);
                        view.after(result, window, cx);
                    });
                    true
                })
        });
    }

    fn ask_import(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let answer = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: true,
            prompt: None,
        });
        cx.spawn_in(window, async move |this, cx| {
            if let Ok(Ok(Some(paths))) = answer.await {
                this.update_in(cx, |this, window, cx| this.import(&paths, window, cx))
                    .ok();
            }
        })
        .detach();
    }

    fn import(&mut self, paths: &[PathBuf], window: &mut Window, cx: &mut Context<Self>) {
        for path in paths {
            match files::import_file(&self.store, path) {
                Ok(imported) => {
                    window.push_notification(Notification::success(imported.message), cx);
                    for note in imported.notes {
                        window.push_notification(Notification::info(note).autohide(false), cx);
                    }
                }
                Err(message) => files::failed(copy::import::FAILED, message, window, cx),
            }
        }
        self.reload(cx);
    }

    fn top_bar(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let view = cx.entity();
        let current = self.theme;
        h_flex()
            .h(px(60.0))
            .flex_none()
            .px_6()
            .gap_2()
            .border_b_1()
            .border_color(cx.theme().border)
            .child(img(self.logo.clone()).size(px(28.0)))
            .child(
                div()
                    .flex_1()
                    .text_lg()
                    .font_weight(gpui::FontWeight::BOLD)
                    .child(copy::APP),
            )
            .child(
                Button::new("theme")
                    .ghost()
                    .icon(IconName::SunMoon)
                    .accessibility_label(copy::theme::LABEL)
                    .tooltip(copy::theme::LABEL)
                    .dropdown_menu(move |menu, _, _| {
                        Choice::ALL.into_iter().fold(menu, |menu, choice| {
                            let view = view.clone();
                            menu.item(
                                PopupMenuItem::new(choice.label())
                                    .checked(choice == current)
                                    .on_click(move |_, _, cx| {
                                        view.update(cx, |view, cx| {
                                            view.theme = choice;
                                            cx.emit(LibraryEvent::Theme(choice));
                                            cx.notify();
                                        });
                                    }),
                            )
                        })
                    }),
            )
            .child(
                Button::new("import")
                    .outline()
                    .icon(IconName::Upload)
                    .label(text::IMPORT)
                    .tooltip(text::IMPORT_HINT)
                    .on_click(cx.listener(|this, _, window, cx| this.ask_import(window, cx))),
            )
            .child(
                Button::new("new")
                    .primary()
                    .icon(IconName::Plus)
                    .label(text::NEW)
                    .on_click(cx.listener(|this, _, window, cx| this.ask_create(window, cx))),
            )
    }

    fn details(&self, resume: &Resume) -> String {
        let edited = text::edited(&when::since(&resume.updated_at));
        let owner = (self.library.profiles.len() > 1)
            .then(|| {
                self.library
                    .profiles
                    .iter()
                    .find(|profile| Some(&profile.id) == resume.profile_id.as_ref())
                    .map(lanjut_core::backup::Profile::display_name)
            })
            .flatten();
        match owner {
            Some(owner) => format!("{owner} · {edited}"),
            None => edited,
        }
    }

    fn menu(&self, resume: &Resume, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        type Act = fn(&mut LibraryView, &Resume, &mut Window, &mut Context<LibraryView>);
        let (view, resume) = (cx.entity(), resume.clone());
        Button::new(SharedString::from(format!("more-{}", resume.id)))
            .ghost()
            .small()
            .icon(IconName::Ellipsis)
            .accessibility_label(text::MORE)
            .dropdown_menu(move |menu, window, cx| {
                let item = |label: &'static str, act: Act| {
                    let (view, resume) = (view.clone(), resume.clone());
                    PopupMenuItem::new(label).on_click(move |_, window, cx| {
                        view.update(cx, |view, cx| act(view, &resume, window, cx));
                    })
                };
                let exported = resume.clone();
                menu.item(item(text::RENAME, Self::ask_rename))
                    .item(item(text::DUPLICATE, Self::duplicate))
                    .submenu(copy::editor::EXPORT, window, cx, move |menu, _, _| {
                        Format::ALL.into_iter().fold(menu, |menu, format| {
                            let resume = exported.clone();
                            menu.item(PopupMenuItem::new(format.label()).on_click(
                                move |_, window, cx| {
                                    files::export(resume.clone(), format, window, cx);
                                },
                            ))
                        })
                    })
                    .separator()
                    .item(item(text::DELETE, Self::ask_delete).danger())
            })
    }

    fn card(&mut self, resume: &Resume, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let scene = self.thumbnail(resume, cx);
        let title = shown_title(resume).to_string();
        let id = resume.id.clone();
        let open = Button::new(SharedString::from(format!("open-{id}")))
            .ghost()
            .w_full()
            .h_auto()
            .p_0()
            .accessibility_label(text::open(&title))
            .child(page::page(scene))
            .on_click(cx.listener(move |_, _, _, cx| {
                cx.emit(LibraryEvent::Open(id.clone()));
            }));
        v_flex()
            .w(px(232.0))
            .flex_none()
            .rounded(cx.theme().radius_lg)
            .border_1()
            .border_color(cx.theme().border)
            .bg(theme::card(cx))
            .overflow_hidden()
            .child(div().p_2().bg(cx.theme().muted).child(open))
            .child(
                h_flex()
                    .p_2()
                    .pl_3()
                    .gap_1()
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w_0()
                            .child(
                                div()
                                    .truncate()
                                    .text_sm()
                                    .font_weight(gpui::FontWeight::SEMIBOLD)
                                    .child(title),
                            )
                            .child(
                                div()
                                    .truncate()
                                    .text_xs()
                                    .text_color(cx.theme().muted_foreground)
                                    .child(self.details(resume)),
                            ),
                    )
                    .child(self.menu(resume, cx)),
            )
    }

    fn empty(&self, cx: &mut Context<Self>) -> AnyElement {
        v_flex()
            .py(px(96.0))
            .items_center()
            .gap_3()
            .child(
                div()
                    .text_xl()
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .child(text::EMPTY_TITLE),
            )
            .child(
                div()
                    .max_w(px(440.0))
                    .text_center()
                    .text_color(cx.theme().muted_foreground)
                    .child(text::EMPTY_BODY),
            )
            .child(
                h_flex()
                    .pt_2()
                    .gap_2()
                    .child(
                        Button::new("empty-new")
                            .primary()
                            .label(text::NEW)
                            .on_click(
                                cx.listener(|this, _, window, cx| this.ask_create(window, cx)),
                            ),
                    )
                    .child(
                        Button::new("empty-import")
                            .outline()
                            .label(text::IMPORT)
                            .on_click(
                                cx.listener(|this, _, window, cx| this.ask_import(window, cx)),
                            ),
                    ),
            )
            .into_any_element()
    }

    fn bad_files(&self, cx: &mut Context<Self>) -> Option<impl IntoElement + use<>> {
        let files = &self.library.bad_files;
        if files.is_empty() {
            return None;
        }
        let row = |(index, file): (usize, &BadFile)| {
            let path = file.path.clone();
            let name = path.file_name().unwrap_or_default().to_string_lossy();
            h_flex()
                .gap_3()
                .child(
                    v_flex()
                        .flex_1()
                        .min_w_0()
                        .child(div().truncate().text_sm().child(name.to_string()))
                        .child(
                            div()
                                .text_xs()
                                .text_color(cx.theme().muted_foreground)
                                .child(problems::problem(&file.problem)),
                        ),
                )
                .child(
                    Button::new(("show-file", index))
                        .outline()
                        .small()
                        .label(text::SHOW_FILE)
                        .on_click(move |_, _, cx| cx.reveal_path(&path)),
                )
        };
        Some(
            v_flex()
                .gap_3()
                .child(Alert::warning("bad-files", text::BAD_FILES_BODY).title(text::BAD_FILES))
                .children(files.iter().enumerate().map(row)),
        )
    }
}

/// The two buttons under a dialog.
fn footer(
    label: &'static str,
    act: Rc<impl Fn(&mut Window, &mut App) + 'static>,
) -> impl IntoElement {
    DialogFooter::new()
        .child(
            Button::new("cancel")
                .outline()
                .label(copy::create::CANCEL)
                .on_click(|_, window, cx| window.close_dialog(cx)),
        )
        .child(
            Button::new("confirm")
                .primary()
                .label(label)
                .on_click(move |_, window, cx| {
                    window.close_dialog(cx);
                    act(window, cx);
                }),
        )
}

impl Render for LibraryView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let resumes = self.library.resumes.clone();
        let mut grid = h_flex().flex_wrap().items_start().gap_4();
        for resume in &resumes {
            grid = grid.child(self.card(resume, cx));
        }
        let content = v_flex()
            .w_full()
            .max_w(px(1024.0))
            .mx_auto()
            .p_6()
            .gap_6()
            .when_some(self.error.clone(), |this, error| {
                this.child(Alert::error("load-failed", error).title(text::LOAD_FAILED))
                    .child(
                        h_flex().child(
                            Button::new("load-again")
                                .outline()
                                .label(text::TRY_AGAIN)
                                .on_click(cx.listener(|this, _, _, cx| this.reload(cx))),
                        ),
                    )
            })
            .children(self.bad_files(cx))
            .when(resumes.is_empty() && self.error.is_none(), |this| {
                this.child(self.empty(cx))
            })
            .when(!resumes.is_empty(), |this| {
                this.child(
                    div()
                        .text_xl()
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .child(text::TITLE),
                )
                .child(grid)
            });
        v_flex()
            .id("library")
            .size_full()
            .on_drop(cx.listener(|this, paths: &ExternalPaths, window, cx| {
                this.import(paths.paths(), window, cx);
            }))
            .child(self.top_bar(cx))
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .child(div().size_full().child(content).overflow_y_scrollbar()),
            )
    }
}
