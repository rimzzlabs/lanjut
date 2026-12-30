//! A profile as a picture: its photo, or its initials.

use std::collections::HashMap;
use std::sync::Arc;

use gpui::{
    AnyElement, App, Global, Image, ImageFormat, IntoElement as _, ObjectFit, Styled as _,
    StyledImage as _, img, px,
};
use lanjut_core::backup::Profile;
use lanjut_core::photo::{self, PhotoKind};

use crate::{copy, ui};

/// The photos by profile, with the text that each was read from.
#[derive(Default)]
struct Photos(HashMap<String, (String, Option<Arc<Image>>)>);

impl Global for Photos {}

pub fn image(source: &str) -> Option<Arc<Image>> {
    let (kind, bytes) = photo::decode(source)?;
    let format = match kind {
        PhotoKind::Png => ImageFormat::Png,
        PhotoKind::Jpeg => ImageFormat::Jpeg,
    };
    Some(Arc::new(Image::from_bytes(format, bytes)))
}

fn photo_of(profile: &Profile, cx: &mut App) -> Option<Arc<Image>> {
    let source = profile.header.photo.as_deref()?;
    let photos = cx.default_global::<Photos>();
    match photos.0.get(&profile.id) {
        Some((of, image)) if of == source => image.clone(),
        _ => {
            let image = image(source);
            let entry = (source.to_owned(), image.clone());
            photos.0.insert(profile.id.clone(), entry);
            image
        }
    }
}

/// The name that a profile shows, or "Guest" before there is one.
pub fn label(profile: &Profile) -> String {
    let name = profile.display_name();
    if name.is_empty() {
        copy::shell::GUEST.into()
    } else {
        name
    }
}

pub fn avatar(profile: &Profile, size: f32, cx: &mut App) -> AnyElement {
    match photo_of(profile, cx) {
        Some(photo) => img(photo)
            .size(px(size))
            .flex_none()
            .rounded_full()
            .object_fit(ObjectFit::Cover)
            .into_any_element(),
        None => ui::avatar(&label(profile), size, cx).into_any_element(),
    }
}
