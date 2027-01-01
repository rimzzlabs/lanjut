//! The photo of the header: a file, a drop, or a paste, and how it prints.

use std::path::Path;
use std::rc::Rc;
use std::sync::Arc;

use gpui::{
    App, ClipboardEntry, Context, Div, ExternalPaths, Image, InteractiveElement as _, ObjectFit,
    ParentElement as _, PathPromptOptions, Styled as _, StyledImage as _, Window, img,
    prelude::FluentBuilder as _, px,
};
use gpui_component::{ActiveTheme as _, h_flex, input, v_flex};
use lanjut_core::photo;
use serde_json::Number;

use super::{Editor, Part, PastePhoto, Tab};
use crate::control::Control;
use crate::copy::editor::personal as text;
use crate::slider::{Scale, slider};
use crate::toast;
use crate::ui::{self, Look};
use crate::word::Word;

const PREVIEW: f32 = 56.0;
const PLACES: [&str; 3] = ["top", "center", "bottom"];

const SIZE: Scale = Scale {
    low: 40.0,
    high: 96.0,
    step: 2.0,
};
const RADIUS: Scale = Scale {
    low: 0.0,
    high: 50.0,
    step: 1.0,
};

fn read(number: Option<&Number>, fallback: f64) -> f64 {
    number.and_then(Number::as_f64).unwrap_or(fallback)
}

/// Whether the name of a file is that of an image, as a browser reads it.
fn is_image(path: &Path) -> bool {
    const ENDINGS: [&str; 12] = [
        "png", "jpg", "jpeg", "jfif", "webp", "gif", "bmp", "ico", "tif", "tiff", "avif", "svg",
    ];
    let ending = path.extension().unwrap_or_default();
    ENDINGS
        .iter()
        .any(|known| ending.eq_ignore_ascii_case(known))
}

fn whole(value: f64) -> Option<Number> {
    Some((value.round() as i64).into())
}

/// A small button whose icon has the room of a text, as these have on the web.
fn small(id: &'static str, look: Look, icon: &str, label: Word, cx: &App) -> Control {
    ui::small(ui::button(id, look, cx))
        .accessibility_label(label)
        .child(
            ui::content()
                .gap(px(4.0))
                .child(ui::plain_icon(icon, cx))
                .child(label),
        )
}

impl Editor {
    /// Puts an image file in the header. Gives whether it could be read.
    pub fn set_photo(&mut self, bytes: &[u8], window: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some(photo) = photo::from_file(bytes) else {
            toast::show(toast::error(text::PHOTO_ERROR), window, cx);
            return false;
        };
        self.change(window, cx, |resume| resume.header.photo = Some(photo));
        true
    }

    fn read_photo(&mut self, path: &Path, window: &mut Window, cx: &mut Context<Self>) {
        // A file that cannot be read is no image either.
        let bytes = std::fs::read(path).unwrap_or_default();
        self.set_photo(&bytes, window, cx);
    }

    fn browse_photo(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let answer = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: None,
        });
        let id = self.resume().id.clone();
        cx.spawn_in(window, async move |this, cx| {
            let answer = answer.await;
            #[cfg(target_os = "linux")]
            crate::linux::tell_if_refused(&answer, cx);
            let Ok(Ok(Some(paths))) = answer else {
                return;
            };
            this.update_in(cx, |this, window, cx| {
                if let Some(path) = paths.first()
                    && this.resume().id == id
                {
                    this.read_photo(path, window, cx);
                }
            })
            .ok();
        })
        .detach();
    }

    /// Takes an image from the clipboard while the personal form is open.
    pub(super) fn paste_photo(
        &mut self,
        _: &PastePhoto,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.takes_photo(window, cx) {
            cx.propagate();
        }
    }

    /// The Edit menu of macOS pastes a photo first, as the key does.
    pub(super) fn on_menu_paste(
        &mut self,
        _: &input::Paste,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !crate::keys::in_input(window) && self.takes_photo(window, cx) {
            cx.stop_propagation();
        }
    }

    fn takes_photo(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let open = self.tab == Tab::Content && self.part == Some(Part::Personal);
        if !open {
            return false;
        }
        #[cfg(target_os = "linux")]
        let item = crate::linux::clipboard_item(cx);
        #[cfg(not(target_os = "linux"))]
        let item = cx.read_from_clipboard();
        let image = item.and_then(|item| {
            item.into_entries().find_map(|entry| match entry {
                ClipboardEntry::Image(image) => Some(image),
                _ => None,
            })
        });
        let Some(image) = image else {
            return false;
        };
        if self.set_photo(image.bytes(), window, cx) {
            toast::show(toast::success(text::PHOTO_PASTED), window, cx);
        }
        true
    }

    fn photo_image(&mut self) -> Option<Arc<Image>> {
        let source = self.session.resume().header.photo.as_deref()?;
        if let Some((of, image)) = &self.photo
            && of == source
        {
            return Some(image.clone());
        }
        let image = crate::avatar::image(source)?;
        self.photo = Some((source.to_owned(), image.clone()));
        Some(image)
    }

    fn photo_settings(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let resume = self.resume();
        let size = read(resume.photo_size.as_ref(), 56.0);
        let radius = read(resume.photo_radius.as_ref(), 0.0);
        let align = resume.photo_align.as_deref().unwrap_or("top");
        let place = PLACES.iter().position(|place| *place == align).unwrap_or(0);
        let (sizes, corners, places) = (cx.entity(), cx.entity(), cx.entity());
        let size = slider(
            "photo-size",
            text::PHOTO_SIZE,
            size,
            SIZE,
            Some(Rc::new(move |value, window, cx| {
                sizes.update(cx, |this, cx| {
                    this.adjust(window, cx, |resume| resume.photo_size = whole(value));
                });
            })),
            window,
            cx,
        );
        let radius = slider(
            "photo-radius",
            text::PHOTO_RADIUS,
            radius,
            RADIUS,
            Some(Rc::new(move |value, window, cx| {
                corners.update(cx, |this, cx| {
                    this.adjust(window, cx, |resume| resume.photo_radius = whole(value));
                });
            })),
            window,
            cx,
        );
        v_flex()
            .w_full()
            .gap(px(8.0))
            .child(ui::setting(text::PHOTO_SIZE, size, cx))
            .child(ui::setting(text::PHOTO_RADIUS, radius, cx))
            .child(ui::setting(
                text::PHOTO_ALIGN,
                ui::segmented(
                    "photo-place",
                    &text::PHOTO_PLACES,
                    place,
                    move |index, window, cx| {
                        places.update(cx, |this, cx| {
                            this.change(window, cx, |resume| {
                                resume.photo_align = Some(PLACES[index].into());
                            });
                        });
                    },
                    cx,
                ),
                cx,
            ))
    }

    pub(super) fn photo_field(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let image = self.photo_image();
        let has = image.is_some();
        // A profile shows it as its picture.
        let radius = if self.of_profile {
            50.0
        } else {
            read(self.resume().photo_radius.as_ref(), 0.0) as f32
        };
        let ring = cx.theme().ring;
        let label = if has {
            text::PHOTO_REPLACE
        } else {
            text::PHOTO_ADD
        };
        let buttons = h_flex()
            .gap(px(12.0))
            .children(image.map(|image| {
                img(image)
                    .size(px(PREVIEW))
                    .flex_none()
                    .object_fit(ObjectFit::Cover)
                    .rounded(px(PREVIEW * radius / 100.0))
            }))
            .child(
                small("photo", Look::Outline, "image", label, cx)
                    .on_click(cx.listener(|this, _, window, cx| this.browse_photo(window, cx))),
            )
            .when(has, |this| {
                this.child(
                    small("remove-photo", Look::Ghost, "trash", text::PHOTO_REMOVE, cx).on_click(
                        cx.listener(|this, _, window, cx| {
                            this.change(window, cx, |resume| resume.header.photo = None);
                        }),
                    ),
                )
            });
        v_flex()
            .w_full()
            .gap(px(12.0))
            .rounded(px(ui::RADIUS_MD))
            .drag_over::<ExternalPaths>(move |style, _, _, _| style.bg(ring.opacity(0.15)))
            .on_drop(cx.listener(|this, paths: &ExternalPaths, window, cx| {
                if let Some(path) = paths.paths().iter().find(|path| is_image(path)) {
                    this.read_photo(path, window, cx);
                }
            }))
            .child(ui::label(text::PHOTO))
            .child(buttons)
            .when(has && !self.of_profile, |this| {
                this.child(self.photo_settings(window, cx))
            })
            .child(
                v_flex()
                    .gap(px(4.0))
                    .when(!self.of_profile, |this| {
                        this.child(ui::hint(text::PHOTO_DROP, cx))
                    })
                    .child(ui::hint(text::PHOTO_HINT, cx)),
            )
    }
}
