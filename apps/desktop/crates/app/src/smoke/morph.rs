//! The page of a card becomes the page on the desk, and goes back. Pictures of
//! each frame show the way (`--screenshots`).

use super::speed::{at, press, release};
use super::*;
use crate::flight::{self, Place};
use crate::workspace::Page;

const FRAME: Duration = Duration::from_millis(16);

impl Smoke {
    /// Draws until nothing asks for one more frame.
    pub(super) async fn rest(&self, cx: &mut AsyncApp) -> Check {
        self.shows_what_is_new(cx).await?;
        for _ in 0..200 {
            let before = crate::moving::frames();
            self.update(cx, |_, window, cx| {
                window.refresh();
                window.draw(cx).clear(cx);
            })?;
            if crate::moving::frames() == before {
                return Ok(());
            }
            cx.background_executor()
                .timer(Duration::from_millis(8))
                .await;
        }
        Err("something never comes to rest".into())
    }

    /// Draws some frames of what moves, with a picture of each one.
    pub(super) async fn film(&self, name: &str, frames: usize, cx: &mut AsyncApp) -> Check {
        crate::moving::slow_down(Some(FRAME));
        for frame in 0..frames {
            // A hidden window gets no frame from Windows, so what moves in a
            // view that is kept would stand still.
            self.update(cx, |_, window, cx| {
                window.refresh();
                window.draw(cx).clear(cx);
            })?;
            self.picture(&format!("film-{name}-{frame:02}"), cx)?;
            cx.background_executor().timer(FRAME).await;
        }
        crate::moving::slow_down(None);
        Ok(())
    }

    /// The way of a sheet, there and back: it leaves its place empty, lands, and
    /// the picture at the end is the one at rest.
    async fn there(&self, name: &str, from: (f32, f32), cx: &mut AsyncApp) -> Check {
        self.press_at(from.0, from.1, cx)?;
        self.film(name, 34, cx).await?;
        self.rest(cx).await?;
        self.picture(&format!("film-{name}-rest"), cx)
    }

    /// The same way from a row of the list, from the last card of a long
    /// library, and from a desk that is scrolled.
    async fn other_ways(&self, cx: &mut AsyncApp) -> Check {
        self.update(cx, |workspace, window, cx| {
            let library = workspace.read(cx).library.clone();
            library.update(cx, |library, cx| library.set_list(true, window, cx));
        })?;
        self.rest(cx).await?;
        self.there("row", (900.0, 266.0), cx).await?;
        self.update(cx, |workspace, window, cx| {
            let library = workspace.read(cx).library.clone();
            library.update(cx, |library, cx| {
                library.set_list(false, window, cx);
                let resume = library.resumes()[0].clone();
                for _ in 0..14 {
                    library.copy(&resume, window, cx);
                }
            });
        })?;
        self.update(cx, |workspace, _, cx| {
            let editor = workspace.read(cx).editor.clone();
            if let Some(editor) = editor {
                let preview = editor.read(cx).preview().clone();
                preview.update(cx, |preview, cx| {
                    preview
                        .scroll()
                        .set_offset(gpui::point(px(0.0), px(-1500.0)));
                    cx.notify();
                });
            }
        })?;
        self.rest(cx).await?;
        self.picture("film-far-rest", cx)?;
        // The card of this résumé is in the last row now, out of view.
        self.there("far", (100.0, 116.0), cx).await?;
        let scrolled = self.update(cx, |workspace, _, cx| {
            workspace.read(cx).library.read(cx).scroll.offset().y < px(0.0)
        })?;
        ensure(scrolled, "the library did not scroll to the card")
    }

    /// A tile of the gallery becomes the open template, and goes back.
    async fn tile_ways(&self, cx: &mut AsyncApp) -> Check {
        self.press_at(100.0, 152.0, cx)?;
        self.film("page", 24, cx).await?;
        self.settled(cx).await?;
        self.there("tile", (640.0, 350.0), cx).await?;
        let open = self.update(cx, |workspace, _, cx| {
            let templates = workspace.read(cx).templates.clone();
            templates.is_some_and(|templates| templates.read(cx).open.is_some())
        })?;
        ensure(open, "the tile did not open")?;
        self.there("tile-back", (290.0, 103.0), cx).await
    }

    fn away(&self, id: &str, cx: &mut AsyncApp) -> Check<(bool, bool)> {
        self.update(cx, |_, _, cx| {
            (
                flight::is_away(&Place::Card(id.into()), cx),
                flight::is_away(&Place::Desk(0), cx),
            )
        })
    }

    pub(super) fn page_now(&self, cx: &mut AsyncApp) -> Check<Page> {
        self.update(cx, |workspace, _, cx| workspace.read(cx).page)
    }

    fn press_at(&self, x: f32, y: f32, cx: &mut AsyncApp) -> Check {
        self.update(cx, |_, window, cx| {
            window.dispatch_event(press(at(x, y)), cx);
            window.dispatch_event(release(at(x, y)), cx);
        })
    }

    pub(super) async fn morph(&self, cx: &mut AsyncApp) -> Check {
        self.rest(cx).await?;
        let id = self.update(cx, |workspace, _, cx| {
            workspace.read(cx).library.read(cx).resumes()[1].id.clone()
        })?;
        self.press_at(700.0, 300.0, cx)?;
        self.film("open", 34, cx).await?;
        ensure(self.page_now(cx)? == Page::Editor, "the card did not open")?;
        self.rest(cx).await?;
        self.picture("film-open-rest", cx)?;
        ensure(
            self.away(&id, cx)? == (false, false),
            "the page did not land",
        )?;
        // Back by the sidebar, and around in the middle.
        self.press_at(100.0, 116.0, cx)?;
        self.film("close", 34, cx).await?;
        self.rest(cx).await?;
        self.picture("film-close-rest", cx)?;
        self.press_at(700.0, 300.0, cx)?;
        self.film("turn-a", 6, cx).await?;
        ensure(self.away(&id, cx)? == (true, true), "the page does not fly")?;
        self.press_at(100.0, 116.0, cx)?;
        self.film("turn-b", 20, cx).await?;
        self.rest(cx).await?;
        ensure(
            self.page_now(cx)? == Page::Library,
            "it did not turn around",
        )?;
        ensure(self.away(&id, cx)? == (false, false), "the card is empty")?;
        self.other_ways(cx).await?;
        self.tile_ways(cx).await
    }
}
