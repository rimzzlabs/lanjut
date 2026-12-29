//! The Lanjut palette (`design.md`, Theme) on the component theme.

use gpui::{App, Hsla, Rgba, Window, WindowAppearance, px};
use gpui_component::{ActiveTheme as _, Theme, ThemeMode};

use crate::copy;

pub const FONT: &str = "Inter";
/// The key in the settings file.
pub const SETTING: &str = "theme";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Choice {
    #[default]
    System,
    Light,
    Dark,
}

impl Choice {
    pub const ALL: [Self; 3] = [Self::System, Self::Light, Self::Dark];

    pub const fn id(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::Light => "light",
            Self::Dark => "dark",
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::System => copy::theme::SYSTEM,
            Self::Light => copy::theme::LIGHT,
            Self::Dark => copy::theme::DARK,
        }
    }

    pub fn parse(id: &str) -> Self {
        Self::ALL
            .into_iter()
            .find(|choice| choice.id() == id)
            .unwrap_or_default()
    }

    fn is_dark(self, window: &Window) -> bool {
        match self {
            Self::Light => false,
            Self::Dark => true,
            Self::System => matches!(
                window.appearance(),
                WindowAppearance::Dark | WindowAppearance::VibrantDark
            ),
        }
    }
}

/// A CSS `oklch()` color.
fn oklch(lightness: f32, chroma: f32, hue: f32) -> Hsla {
    let (sin, cos) = hue.to_radians().sin_cos();
    let (a, b) = (chroma * cos, chroma * sin);
    let l = (lightness + 0.396_337_78 * a + 0.215_803_76 * b).powi(3);
    let m = (lightness - 0.105_561_346 * a - 0.063_854_17 * b).powi(3);
    let s = (lightness - 0.089_484_18 * a - 1.291_485_5 * b).powi(3);
    let gamma = |linear: f32| {
        let linear = linear.clamp(0.0, 1.0);
        if linear <= 0.003_130_8 {
            12.92 * linear
        } else {
            1.055 * linear.powf(1.0 / 2.4) - 0.055
        }
    };
    Rgba {
        r: gamma(4.076_741_7 * l - 3.307_711_6 * m + 0.230_969_94 * s),
        g: gamma(-1.268_438 * l + 2.609_757_4 * m - 0.341_319_4 * s),
        b: gamma(-0.004_196_086_3 * l - 0.703_418_6 * m + 1.707_614_7 * s),
        a: 1.0,
    }
    .into()
}

fn gray(lightness: f32) -> Hsla {
    oklch(lightness, 0.0, 0.0)
}

struct Palette {
    background: Hsla,
    card: Hsla,
    foreground: Hsla,
    muted: Hsla,
    muted_foreground: Hsla,
    accent: Hsla,
    accent_active: Hsla,
    border: Hsla,
    input: Hsla,
    primary_hover: Hsla,
    primary_ink: Hsla,
    danger: Hsla,
}

fn palette(dark: bool) -> Palette {
    if dark {
        return Palette {
            background: gray(0.17),
            card: gray(0.205),
            foreground: gray(0.97),
            muted: gray(0.269),
            muted_foreground: gray(0.71),
            accent: gray(0.269),
            accent_active: gray(0.32),
            border: gpui::white().opacity(0.12),
            input: gpui::white().opacity(0.16),
            primary_hover: oklch(0.57, 0.195, 262.0),
            primary_ink: oklch(0.72, 0.14, 258.0),
            danger: oklch(0.704, 0.191, 22.216),
        };
    }
    Palette {
        background: gray(0.975),
        card: gray(1.0),
        foreground: gray(0.2),
        muted: gray(0.95),
        muted_foreground: gray(0.48),
        accent: gray(0.935),
        accent_active: gray(0.89),
        border: gray(0.89),
        input: gray(0.64),
        primary_hover: oklch(0.47, 0.2, 262.0),
        primary_ink: oklch(0.52, 0.2, 262.0),
        danger: oklch(0.577, 0.245, 27.325),
    }
}

pub fn apply(choice: Choice, window: &mut Window, cx: &mut App) {
    let dark = choice.is_dark(window);
    let mode = if dark {
        ThemeMode::Dark
    } else {
        ThemeMode::Light
    };
    Theme::change(mode, Some(window), cx);
    let p = palette(dark);
    let primary = oklch(0.52, if dark { 0.195 } else { 0.2 }, 262.0);
    Theme::update(cx, |theme| {
        theme.font_family = FONT.into();
        theme.font_size = px(14.0);
        theme.radius = px(8.0);
        theme.radius_lg = px(12.0);
        theme.shadow = false;
        let c = &mut theme.colors;
        c.background = p.background;
        c.foreground = p.foreground;
        c.muted = p.muted;
        c.muted_foreground = p.muted_foreground;
        c.accent = p.accent;
        c.accent_foreground = p.foreground;
        c.secondary = p.accent;
        c.secondary_hover = p.accent_active;
        c.secondary_active = p.accent_active;
        c.secondary_foreground = p.foreground;
        c.button = p.card;
        c.button_hover = p.accent;
        c.button_active = p.accent_active;
        c.button_foreground = p.foreground;
        c.border = p.border;
        c.input = p.input;
        c.popover = p.card;
        c.popover_foreground = p.foreground;
        c.group_box = p.card;
        c.group_box_foreground = p.foreground;
        c.primary = primary;
        c.primary_hover = p.primary_hover;
        c.primary_active = p.primary_hover;
        c.primary_foreground = gpui::white();
        c.button_primary = primary;
        c.button_primary_hover = p.primary_hover;
        c.button_primary_active = p.primary_hover;
        c.button_primary_foreground = gpui::white();
        c.link = p.primary_ink;
        c.link_hover = p.primary_ink;
        c.link_active = p.primary_ink;
        c.ring = p.primary_ink;
        c.caret = p.foreground;
        c.selection = primary.opacity(0.3);
        c.switch_thumb = gpui::white();
        c.danger = p.danger;
        c.drag_border = p.primary_ink;
    });
}

/// The surface of cards, menus and dialogs.
pub fn card(cx: &App) -> Hsla {
    cx.theme().popover
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn oklch_gives_the_colors_that_design_md_names() {
        let hex = |color: Hsla| {
            let color = Rgba::from(color);
            [color.r, color.g, color.b].map(|part| (part * 255.0).round() as u8)
        };
        assert_eq!(hex(oklch(0.52, 0.2, 262.0)), [0x1f, 0x5e, 0xd9]);
        assert_eq!(hex(gray(1.0)), [255, 255, 255]);
    }

    #[test]
    fn an_unknown_theme_follows_windows() {
        assert_eq!(Choice::parse("sepia"), Choice::System);
        assert_eq!(Choice::parse("dark"), Choice::Dark);
    }
}
