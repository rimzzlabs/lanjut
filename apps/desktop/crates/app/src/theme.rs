//! The Lanjut palette (`design.md`, Theme) on the component theme.

use std::borrow::Cow;

use gpui::{App, Global, Hsla, Rgba, Window, WindowAppearance, px};
use gpui_component::{ActiveTheme as _, Theme, ThemeMode};

use crate::copy;
use crate::motion;
use crate::moving::Moving;
use crate::word::Word;

pub const FONT: &str = "Inter";
/// Inter has no Chinese signs. Left alone, Windows takes each sign from another
/// font, so one word has two weights.
const CHINESE: &str = "Microsoft YaHei UI";
/// The face of the wordmark and the titles.
pub const BRAND: &str = "Plus Jakarta Sans";
/// The faces of the interface that no résumé uses. Inter Medium loads with the
/// rest of Inter, because the text system keeps the faces that it finds first.
pub const INTERFACE_FACES: [&[u8]; 2] = [
    include_bytes!("../assets/fonts/Inter-Medium.ttf"),
    include_bytes!("../assets/fonts/PlusJakartaSans-Bold.ttf"),
];
/// The key in the settings file.
pub const SETTING: &str = "theme";

/// The font of the whole window, with its lists and dialogs.
pub fn window_font() -> gpui::Font {
    gpui::Font {
        fallbacks: Some(gpui::FontFallbacks::from_fonts(vec![CHINESE.into()])),
        ..gpui::font(FONT)
    }
}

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

    pub const fn label(self) -> Word {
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

    pub fn is_dark(self, window: &Window) -> bool {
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
pub fn oklch(lightness: f32, chroma: f32, hue: f32) -> Hsla {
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

#[derive(Clone, Copy)]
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

/// The shades of the web app that the component theme has no name for.
#[derive(Clone, Copy)]
pub struct Extra {
    pub dark: bool,
    pub sidebar: Hsla,
    pub sidebar_hover: Hsla,
    /// The raised mark of the active sidebar item.
    pub sidebar_mark: Hsla,
    pub primary_top: Hsla,
    pub outline: Hsla,
    pub outline_hover: Hsla,
    pub outline_border: Hsla,
    pub ghost_hover: Hsla,
    /// The fill of a text field.
    pub field: Hsla,
    /// The strip behind the résumé tabs.
    pub strip: Hsla,
}

impl Global for Extra {}

fn extra_of(dark: bool, p: &Palette) -> Extra {
    if dark {
        return Extra {
            dark,
            sidebar: gray(0.19),
            sidebar_hover: gray(0.269),
            sidebar_mark: gpui::white().opacity(0.08),
            primary_top: oklch(0.558, 0.179, 262.0),
            outline: gpui::white().opacity(0.048),
            outline_hover: gpui::white().opacity(0.08),
            outline_border: p.input,
            ghost_hover: p.muted.opacity(0.5),
            field: gpui::white().opacity(0.048),
            strip: p.background,
        };
    }
    Extra {
        dark,
        sidebar: gray(0.975),
        sidebar_hover: gray(0.935),
        sidebar_mark: gpui::white(),
        primary_top: oklch(0.558, 0.184, 262.0),
        outline: p.card,
        outline_hover: p.muted,
        outline_border: p.border,
        ghost_hover: p.muted,
        field: gpui::transparent_black(),
        strip: p.border,
    }
}

pub fn extra(cx: &App) -> Extra {
    *cx.global::<Extra>()
}

pub fn load_fonts(cx: &App) {
    let faces = INTERFACE_FACES.map(Cow::Borrowed).to_vec();
    // Without them the window falls back to the next weight.
    cx.text_system().add_fonts(faces).ok();
}

/// All the colors of the app at one moment.
#[derive(Clone, Copy)]
struct Shades {
    palette: Palette,
    extra: Extra,
    primary: Hsla,
}

/// The colors on their way from one theme to the other.
struct Turn {
    from: Shades,
    now: Shades,
    to: Shades,
    share: Moving,
}

impl Global for Turn {}

pub fn mixed(from: Hsla, to: Hsla, share: f32) -> Hsla {
    let (from, to) = (Rgba::from(from), Rgba::from(to));
    let mix = |from: f32, to: f32| (to - from).mul_add(share, from);
    // A color that shows nothing takes the hue of the other one.
    let hue = |at: &Rgba, other: &Rgba| if at.a == 0.0 { *other } else { *at };
    let (a, b) = (hue(&from, &to), hue(&to, &from));
    Rgba {
        r: mix(a.r, b.r),
        g: mix(a.g, b.g),
        b: mix(a.b, b.b),
        a: mix(from.a, to.a),
    }
    .into()
}

impl Shades {
    fn of(dark: bool) -> Self {
        let palette = palette(dark);
        Self {
            palette,
            extra: extra_of(dark, &palette),
            primary: oklch(0.52, if dark { 0.195 } else { 0.2 }, 262.0),
        }
    }

    fn between(from: &Self, to: &Self, share: f32) -> Self {
        let (p, q) = (&from.palette, &to.palette);
        let (e, f) = (&from.extra, &to.extra);
        let mix = |from: Hsla, to: Hsla| mixed(from, to, share);
        Self {
            palette: Palette {
                background: mix(p.background, q.background),
                card: mix(p.card, q.card),
                foreground: mix(p.foreground, q.foreground),
                muted: mix(p.muted, q.muted),
                muted_foreground: mix(p.muted_foreground, q.muted_foreground),
                accent: mix(p.accent, q.accent),
                accent_active: mix(p.accent_active, q.accent_active),
                border: mix(p.border, q.border),
                input: mix(p.input, q.input),
                primary_hover: mix(p.primary_hover, q.primary_hover),
                primary_ink: mix(p.primary_ink, q.primary_ink),
                danger: mix(p.danger, q.danger),
            },
            extra: Extra {
                dark: if share < 0.5 { e.dark } else { f.dark },
                sidebar: mix(e.sidebar, f.sidebar),
                sidebar_hover: mix(e.sidebar_hover, f.sidebar_hover),
                sidebar_mark: mix(e.sidebar_mark, f.sidebar_mark),
                primary_top: mix(e.primary_top, f.primary_top),
                outline: mix(e.outline, f.outline),
                outline_hover: mix(e.outline_hover, f.outline_hover),
                outline_border: mix(e.outline_border, f.outline_border),
                ghost_hover: mix(e.ghost_hover, f.ghost_hover),
                field: mix(e.field, f.field),
                strip: mix(e.strip, f.strip),
            },
            primary: mix(from.primary, to.primary),
        }
    }
}

/// Goes to a theme. The first one is there at once, and a later one comes in
/// over the colors that show now.
pub fn apply(choice: Choice, window: &mut Window, cx: &mut App) {
    let dark = choice.is_dark(window);
    let to = Shades::of(dark);
    let turn = cx.try_global::<Turn>();
    if turn.is_some_and(|turn| turn.to.extra.dark == dark) {
        return;
    }
    let from = turn.map_or(to, |turn| turn.now);
    let mut share = Moving::new(0.0, motion::PAGE, 0.004);
    share.to(1.0);
    if cx.try_global::<Turn>().is_none() {
        share.finish();
    }
    let mode = if dark {
        ThemeMode::Dark
    } else {
        ThemeMode::Light
    };
    Theme::change(mode, Some(window), cx);
    crate::placement::tint(window, to.palette.background);
    Theme::update(cx, |theme| {
        theme.font_family = FONT.into();
        theme.font_size = px(14.0);
        theme.radius = px(12.8);
        theme.radius_lg = px(16.0);
        theme.shadow = false;
        theme.notification.width = px(356.0);
        theme.notification.margins = gpui_component::Edges::all(px(24.0));
        // Its stack ends 2 px below that.
        theme.notification.margins.bottom = px(26.0);
        theme.notification.placement = gpui::Anchor::BottomRight;
        theme.motion.distance_short = gpui::rems(0.5);
        theme.motion.easing_enter = crate::motion::ask_ease();
        theme.motion.duration_normal = crate::motion::ASK_IN;
        theme.scrollbar_mode = gpui_component::scroll::ScrollbarMode::Scrolling;
    });
    let now = Shades::between(&from, &to, share.value());
    show(&now, cx);
    cx.set_global(Turn {
        from,
        now,
        to,
        share,
    });
    window.refresh();
}

/// Moves the colors on by one frame. Call it before the frame is drawn.
pub fn step(window: &Window, cx: &mut App) {
    let at = cx.background_executor().now();
    let Some(turn) = cx.try_global::<Turn>() else {
        return;
    };
    if turn.share.rests() {
        return;
    }
    let turn = cx.global_mut::<Turn>();
    turn.share.step(at);
    turn.now = Shades::between(&turn.from, &turn.to, turn.share.value());
    let (now, rests) = (turn.now, turn.share.rests());
    show(&now, cx);
    if !rests {
        crate::moving::ask_frame(window);
    }
}

/// Whether every view must be drawn anew, because its colors change.
pub fn is_turning(cx: &App) -> bool {
    cx.try_global::<Turn>()
        .is_some_and(|turn| !turn.share.rests())
}

fn show(shades: &Shades, cx: &mut App) {
    let (p, primary) = (&shades.palette, shades.primary);
    cx.set_global(shades.extra);
    Theme::update(cx, |theme| {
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
        // Only the tooltips of the library take these two. They are dark in the
        // light theme, as on the web. Our own surfaces take `card`.
        c.popover = p.foreground;
        c.popover_foreground = p.background;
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
        // `asks::backdrop` draws the one of the dialogs.
        c.overlay = gpui::transparent_black();
        c.switch = p.input;
        c.switch_thumb = gpui::white();
        c.danger = p.danger;
        c.drag_border = p.primary_ink;
        c.scrollbar_thumb = p.border;
        c.scrollbar_thumb_hover = p.input.opacity(0.6);
    });
}

/// A `#rrggbb` color of a résumé.
pub fn hex(color: &str) -> Hsla {
    let [r, g, b] = lanjut_core::colors::rgb(color);
    gpui::rgb(u32::from_be_bytes([0, r, g, b])).into()
}

/// The brand blue, the same in both themes.
pub fn accent() -> Hsla {
    oklch(0.52, 0.2, 262.0)
}

/// The surface of cards, menus and dialogs.
pub fn card(cx: &App) -> Hsla {
    cx.theme().group_box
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
