//! The first moment of the app, and a start that fails.

use gpui::Styled as _;

use lanjut_core::store::Store;

use super::*;
use crate::scale;
use crate::splash::{self, Splash};

/// The frames of 16 ms in which a start is over, once the files are read. Two
/// or three of them go by before that.
const SHORT: usize = 38;

/// Starts the app again in the window that is there.
pub(super) fn start_in(folder: PathBuf, window: &mut Window, cx: &mut App) -> Entity<Splash> {
    let opened = splash::open(Some(&folder));
    let splash = cx.new(|cx| Splash::new(Some(folder), opened, window, cx));
    let shown = splash.clone();
    window.replace_root(cx, |window, cx| {
        gpui_component::Root::new(shown, window, cx).font(crate::theme::window_font())
    });
    splash
}

impl Smoke {
    /// In the dark, with a key that skips it, and without motion.
    async fn other_splashes(&self, cx: &mut AsyncApp) -> Check {
        let store = Store::open(&self.folder).map_err(text)?;
        let over = |shown: &Entity<Splash>, cx: &mut AsyncApp| {
            shown.read_with(cx, |splash, _| splash.is_over())
        };
        let save = |key: &str, value: &str| store.save_setting(key, value.into()).map_err(text);
        save(crate::theme::SETTING, "dark")?;
        let shown = self.show_splash(self.folder.clone(), cx)?;
        self.film("splash-dark", 90, cx).await?;
        self.rest(cx).await?;
        ensure(over(&shown, cx), "the dark splash never ends")?;
        self.picture("film-splash-dark-rest", cx)?;
        // The Alt that GPUI sends as it brings a window to the front.
        let shown = self.show_splash(self.folder.clone(), cx)?;
        self.film("splash-alt-a", 12, cx).await?;
        self.update(cx, |_, window, cx| {
            for modifiers in [gpui::Modifiers::alt(), gpui::Modifiers::default()] {
                let event = gpui::ModifiersChangedEvent {
                    modifiers,
                    capslock: window.capslock(),
                };
                window.dispatch_event(gpui::PlatformInput::ModifiersChanged(event), cx);
            }
        })?;
        self.film("splash-alt-b", 14, cx).await?;
        ensure(!over(&shown, cx), "a lone Alt skips the splash")?;
        self.rest(cx).await?;
        ensure(over(&shown, cx), "the splash never ends after an Alt")?;
        // A key in the middle of it.
        let shown = self.show_splash(self.folder.clone(), cx)?;
        self.film("splash-skip-a", 12, cx).await?;
        self.update(cx, |_, window, cx| {
            window.dispatch_keystroke(gpui::Keystroke::parse("space").unwrap_or_default(), cx);
        })?;
        self.film("splash-skip-b", 14, cx).await?;
        ensure(over(&shown, cx), "a key does not skip the splash")?;
        // Without motion it stands still, and fades.
        save(crate::motion::SETTING, "off")?;
        let shown = self.show_splash(self.folder.clone(), cx)?;
        self.film("splash-still", 40, cx).await?;
        self.rest(cx).await?;
        ensure(over(&shown, cx), "the still splash never ends")?;
        save(crate::motion::SETTING, "on")?;
        save(crate::theme::SETTING, "light")
    }

    /// On a tall screen with the size that Automatic gives it there. The first
    /// frame has that size already.
    async fn large_splash(&self, cx: &mut AsyncApp) -> Check {
        self.update(cx, |_, window, _| {
            scale::choose(scale::Choice::Percent(128));
            scale::install(window);
        })?;
        self.resize_both(2560, 1400, cx).await?;
        for _ in 0..50 {
            if scale::is_settled() {
                break;
            }
            cx.background_executor()
                .timer(Duration::from_millis(10))
                .await;
        }
        ensure(scale::is_settled(), "the window did not take its size")?;
        let room = |cx: &mut AsyncApp| self.update(cx, |_, window, _| window.viewport_size());
        let before = room(cx)?;
        self.show_splash(self.folder.clone(), cx)?;
        self.film("splash-128", 90, cx).await?;
        self.rest(cx).await?;
        self.picture("film-splash-128-rest", cx)?;
        ensure(room(cx)? == before, "the size jumped in the splash")?;
        self.update(cx, |_, window, _| {
            scale::choose(scale::Choice::Percent(100));
            scale::install(window);
        })?;
        self.resize_both(1440, 900, cx).await
    }

    /// While the files are read, which ends only after this update, the whole
    /// mark comes in and stays. Then it goes.
    async fn slow_splash(&self, cx: &mut AsyncApp) -> Check {
        let shown = self.show_splash(self.folder.clone(), cx)?;
        self.update(cx, |_, window, cx| {
            for _ in 0..70 {
                window.refresh();
                window.draw(cx).clear(cx);
                std::thread::sleep(Duration::from_millis(16));
            }
        })?;
        self.picture("splash-slow", cx)?;
        let over = |cx: &mut AsyncApp| shown.read_with(cx, |splash, _| splash.is_over());
        ensure(!over(cx), "the splash went before the files were read")?;
        self.film("splash-slow", SHORT, cx).await?;
        ensure(over(cx), "the splash of a slow start stays too long")
    }

    fn show_splash(&self, folder: PathBuf, cx: &mut AsyncApp) -> Check<Entity<Splash>> {
        self.update(cx, |_, window, cx| start_in(folder, window, cx))
    }

    pub(super) async fn splash(&self, cx: &mut AsyncApp) -> Check {
        let shown = self.show_splash(self.folder.clone(), cx)?;
        self.film("splash", SHORT, cx).await?;
        let over = |cx: &mut AsyncApp| shown.read_with(cx, |splash, _| splash.is_over());
        ensure(over(cx), "a library that is ready waits for the splash")?;
        self.rest(cx).await?;
        self.picture("film-splash-rest", cx)?;
        self.slow_splash(cx).await?;
        self.other_splashes(cx).await?;
        self.large_splash(cx).await?;
        // A folder that cannot be, because a file has its place.
        let file = self.folder.join("a-file");
        std::fs::write(&file, "").map_err(text)?;
        let failed = self.show_splash(file.join("data"), cx)?;
        self.rest(cx).await?;
        self.picture("start-failed", cx)?;
        ensure(
            !failed.read_with(cx, |splash, _| splash.is_over()),
            "a start without a folder went on",
        )
    }
}
