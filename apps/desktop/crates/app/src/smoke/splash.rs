//! The first moment of the app, and a start that fails.

use gpui::Styled as _;

use super::*;
use crate::splash::{self, Splash};

impl Smoke {
    pub(super) async fn splash(&self, cx: &mut AsyncApp) -> Check {
        let show = |folder: PathBuf, cx: &mut AsyncApp| {
            self.window
                .update(cx, |_, window, cx| {
                    let opened = splash::open(Some(&folder));
                    let splash = cx.new(|cx| Splash::new(Some(folder), opened, window, cx));
                    let shown = splash.clone();
                    window.replace_root(cx, |window, cx| {
                        gpui_component::Root::new(shown, window, cx)
                            .font(crate::theme::window_font())
                    });
                    splash
                })
                .map_err(text)
        };
        let shown = show(self.folder.clone(), cx)?;
        self.film("splash", 60, cx).await?;
        let over = |cx: &mut AsyncApp| shown.read_with(cx, |splash, _| splash.is_over());
        ensure(over(cx), "the splash never ends")?;
        self.rest(cx).await?;
        self.picture("film-splash-rest", cx)?;
        // A folder that cannot be, because a file has its place.
        let file = self.folder.join("a-file");
        std::fs::write(&file, "").map_err(text)?;
        let failed = show(file.join("data"), cx)?;
        self.rest(cx).await?;
        self.picture("start-failed", cx)?;
        ensure(
            !failed.read_with(cx, |splash, _| splash.is_over()),
            "a start without a folder went on",
        )
    }
}
