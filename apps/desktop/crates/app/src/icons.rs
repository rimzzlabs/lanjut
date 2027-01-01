//! The Phosphor icons of the web app (`scripts/generate-interface.ts`), beside
//! the icons that the components bring.

use std::borrow::Cow;

use gpui::{AssetSource, Result, SharedString, Styled as _, Svg, px, svg};
use gpui_kit_assets::AllAssets;

static ICONS: &[(&str, &[u8])] = include!(concat!(env!("OUT_DIR"), "/icons.rs"));

/// The marks of the two donation sites, and the window in each theme, drawn with
/// the sizes and colors of `profile-theme-mockup.tsx` of the web.
static PICTURES: [(&str, &[u8]); 5] = [
    (
        "lanjut/theme-light.svg",
        include_bytes!("../assets/themes/light.svg"),
    ),
    (
        "lanjut/theme-dark.svg",
        include_bytes!("../assets/themes/dark.svg"),
    ),
    (
        "lanjut/theme-system.svg",
        include_bytes!("../assets/themes/system.svg"),
    ),
    (
        "lanjut/saweria.png",
        include_bytes!("../assets/brands/saweria.png"),
    ),
    (
        "lanjut/sociabuzz.png",
        include_bytes!("../assets/brands/sociabuzz.png"),
    ),
];

pub struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        // The icons of the link platforms are the ones that a résumé prints.
        let platform = path
            .strip_prefix("platform/")
            .and_then(|name| lanjut_core::icons::svg(name.trim_end_matches(".svg")));
        if let Some(platform) = platform {
            return Ok(Some(Cow::Borrowed(platform.as_bytes())));
        }
        match ICONS
            .iter()
            .chain(&PICTURES)
            .find(|(name, _)| *name == path)
        {
            Some((_, bytes)) => Ok(Some(Cow::Borrowed(bytes))),
            None => AllAssets.load(path),
        }
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        let own = ICONS.iter().map(|(name, _)| *name);
        let mut names: Vec<_> = own
            .filter(|name| name.starts_with(path))
            .map(SharedString::from)
            .collect();
        names.extend(AllAssets.list(path)?);
        Ok(names)
    }
}

/// The path of an icon, by its Phosphor name in kebab case.
pub fn path(name: &str) -> SharedString {
    debug_assert!(
        ICONS
            .iter()
            .any(|(path, _)| *path == format!("lanjut/{name}.svg")),
        "no icon {name}"
    );
    format!("lanjut/{name}.svg").into()
}

/// An icon at the 16px that the web app draws. It needs a text color, because
/// an icon does not take the color of the text around it.
pub fn icon(name: &str) -> Svg {
    svg().path(path(name)).size(px(16.0)).flex_none()
}

/// The icon of a link platform.
pub fn platform(id: &str) -> Svg {
    svg()
        .path(SharedString::from(format!("platform/{id}.svg")))
        .size(px(16.0))
        .flex_none()
}
