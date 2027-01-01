//! How a letter moves: from the résumé and back, the calendar, and the choice of
//! a download. Pictures of each frame show the way (`--screenshots`).

use super::speed::{at, moved, press, release};
use super::*;
use crate::editor::Tab;
use crate::editor::letter::LetterAct;
use crate::popup::Places;

impl Smoke {
    pub(super) async fn moves(&self, name: &str, frames: usize, cx: &mut AsyncApp) -> Check {
        self.film(name, frames, cx).await?;
        self.rest(cx).await?;
        self.picture(&format!("film-{name}-rest"), cx)
    }

    fn goes(&self, act: LetterAct, cx: &mut AsyncApp) -> Check {
        self.act(cx, |_, _, cx| cx.emit(EditorEvent::Letter(act)))
    }

    /// The hints at the recipient, as the pointer comes and goes.
    async fn film_hints(&self, cx: &mut AsyncApp) -> Check {
        // With no recipient at all the hints always show.
        self.set_company("Acme", cx)?;
        self.settled(cx).await?;
        self.rest(cx).await?;
        for (name, x, y) in [
            ("cover-hints", 320.0, 375.0),
            ("cover-hints-out", 600.0, 20.0),
        ] {
            self.update(cx, |_, window, cx| {
                window.dispatch_event(moved(at(x, y), false), cx);
            })?;
            self.fade_film(name, 5, cx).await?;
            self.rest(cx).await?;
            self.picture(&format!("film-{name}-rest"), cx)?;
            let is_over = self.act(cx, |editor, _, _| editor.page_is_hovered())?;
            ensure(
                is_over == (name == "cover-hints"),
                "the page does not know where the pointer is",
            )?;
        }
        Ok(())
    }

    async fn film_menu(&self, cx: &mut AsyncApp) -> Check {
        self.update(cx, |_, _, cx| cx.set_global(Places::default()))?;
        self.still(cx).await?;
        let (x, y, _) = self.place("document-menu", cx)?;
        self.update(cx, |_, window, cx| {
            window.dispatch_event(moved(at(x, y), false), cx);
            window.dispatch_event(press(at(x, y)), cx);
            window.dispatch_event(release(at(x, y)), cx);
        })?;
        self.moves("cover-menu", 12, cx).await?;
        ensure(
            self.is_open("document-menu", cx)?,
            "the document menu did not open",
        )?;
        self.key("escape", cx).await?;
        self.rest(cx).await?;
        ensure(
            !self.is_open("document-menu", cx)?,
            "the document menu stayed",
        )
    }

    pub(super) async fn cover_motion(&self, cx: &mut AsyncApp) -> Check {
        self.ask_letter(LetterAct::New, cx).await?;
        let id = self.letter_now(cx)?.id;
        self.settled(cx).await?;
        self.rest(cx).await?;
        self.goes(LetterAct::Resume, cx)?;
        self.moves("cover-resume", 14, cx).await?;
        self.goes(LetterAct::Show(id.clone()), cx)?;
        self.moves("cover-letter", 14, cx).await?;
        // A turn in the middle ends at the letter too.
        self.goes(LetterAct::Resume, cx)?;
        self.film("cover-turn", 3, cx).await?;
        self.goes(LetterAct::Show(id.clone()), cx)?;
        self.rest(cx).await?;
        ensure(self.letter_now(cx)?.id == id, "the turn lost the letter")?;
        self.ask_letter(LetterAct::New, cx).await?;
        self.settled(cx).await?;
        self.rest(cx).await?;
        self.goes(LetterAct::Show(id.clone()), cx)?;
        self.moves("cover-other", 14, cx).await?;
        self.film_hints(cx).await?;
        self.film_menu(cx).await?;
        self.act(cx, |editor, window, cx| editor.show_days(true, window, cx))?;
        self.moves("cover-days", 12, cx).await?;
        self.act(cx, |editor, window, cx| editor.show_days(false, window, cx))?;
        self.moves("cover-days-out", 10, cx).await?;
        self.act(cx, |editor, _, cx| editor.show_tab(Tab::Document, cx))?;
        self.rest(cx).await?;
        self.act(cx, |editor, _, cx| editor.choose_download(2, cx))?;
        self.moves("cover-both", 12, cx).await?;
        self.act(cx, |editor, window, cx| editor.download_letter(window, cx))?;
        self.moves("cover-ask", 12, cx).await?;
        self.press(0, cx).await?;
        ensure(!self.asks(cx)?, "the question stayed")
    }
}
