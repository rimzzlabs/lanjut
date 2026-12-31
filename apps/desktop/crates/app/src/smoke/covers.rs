//! The cover letters of a résumé in the editor: the document menu, a save, the
//! questions before work goes away, and the undo of a delete.

use std::os::windows::fs::OpenOptionsExt as _;

use lanjut_core::letter::Letter;
use lanjut_core::letter_words::LetterField;

use super::*;
use crate::editor::letter::LetterAct;
use crate::leave::Leaving;
use crate::popup::Places;

impl Smoke {
    pub(super) fn letters_now(&self) -> Check<Vec<Letter>> {
        let store = Store::open(&self.folder).map_err(text)?;
        Ok(store.load().map_err(text)?.letters)
    }

    pub(super) fn letter_now(&self, cx: &mut AsyncApp) -> Check<Letter> {
        self.act(cx, |editor, _, _| editor.letter().cloned())?
            .ok_or_else(|| "no letter shows".into())
    }

    pub(super) async fn ask_letter(&self, act: LetterAct, cx: &mut AsyncApp) -> Check {
        self.act(cx, |_, _, cx| cx.emit(EditorEvent::Letter(act)))?;
        self.still(cx).await
    }

    pub(super) fn set_company(&self, name: &str, cx: &mut AsyncApp) -> Check {
        self.act(cx, |editor, _, cx| {
            editor.edit_letter(cx, |letter| letter.set_line(LetterField::Company, name))
        })?;
        Ok(())
    }

    pub(super) fn stored_company(&self, id: &str) -> Check<String> {
        let letters = self.letters_now()?;
        let letter = letters.into_iter().find(|letter| letter.id == id);
        Ok(letter.ok_or("the letter is not on disk")?.recipient.company)
    }

    /// Another program holds the letter, so that no save can land.
    fn hold_letter(&self, id: &str) -> Check<std::fs::File> {
        const SHARE_READ: u32 = 1;
        let files = std::fs::read_dir(self.folder.join("letters")).map_err(text)?;
        let mut paths = files.flatten().map(|file| file.path());
        let holds = |path: &PathBuf| {
            let written = std::fs::read_to_string(path);
            written.is_ok_and(|written| written.contains(id))
        };
        let path = paths.find(holds).ok_or("the letter has no file")?;
        let mut open = std::fs::OpenOptions::new();
        let open = open.read(true).share_mode(SHARE_READ);
        open.open(path).map_err(text)
    }

    /// Another window writes the letter.
    fn letter_elsewhere(&self, id: &str, company: &str) -> Check {
        let store = Store::open(&self.folder).map_err(text)?;
        let letter = store.read_letter(id).map_err(text)?;
        let mut letter = letter.and_then(Result::ok).ok_or("no letter to change")?;
        letter.recipient.company = company.into();
        let revision = letter.revision;
        store
            .save_letter(&letter, revision)
            .map_err(|_| "no save")?;
        Ok(())
    }

    pub(super) async fn covers(&self, cx: &mut AsyncApp) -> Check {
        self.update(cx, |_, _, cx| cx.set_global(Places::default()))?;
        let resume = self.open_id(cx)?;
        self.draw("cover-none", cx).await?;
        self.ask_letter(LetterAct::New, cx).await?;
        self.draw("cover-new", cx).await?;
        let first = self.letter_now(cx)?;
        ensure(
            first.resume_id == resume && self.letters_now()?.len() == 1,
            "a new letter did not open and land",
        )?;
        self.cover_steps(&first.id, cx).await?;
        self.cover_leaves(&first.id, cx).await?;
        self.cover_conflicts(&first.id, cx).await?;
        self.cover_menu(cx).await?;
        self.cover_widths(cx).await?;
        self.cover_deletes(cx).await?;
        self.set_dark(cx)?;
        self.draw("cover-dark", cx).await
    }

    /// An edit saves by itself, and its undo steps outlive a look at the
    /// résumé.
    async fn cover_steps(&self, id: &str, cx: &mut AsyncApp) -> Check {
        self.set_company("Acme", cx)?;
        cx.background_executor()
            .timer(Duration::from_millis(900))
            .await;
        self.still(cx).await?;
        ensure(
            self.stored_company(id)? == "Acme",
            "the letter did not save by itself",
        )?;
        let title = self.act(cx, |editor, _, _| editor.letter_name())?;
        ensure(title == "Acme", "the menu does not follow the company")?;
        self.ask_letter(LetterAct::Resume, cx).await?;
        ensure(
            self.act(cx, |editor, _, _| !editor.shows_letter())?,
            "the résumé did not come back",
        )?;
        self.ask_letter(LetterAct::Show(id.into()), cx).await?;
        self.act(cx, |editor, window, cx| editor.undo(window, cx))?;
        let undone = self.letter_now(cx)?.recipient.company;
        self.act(cx, |editor, window, cx| editor.redo(window, cx))?;
        let redone = self.letter_now(cx)?.recipient.company;
        ensure(
            undone.is_empty() && redone == "Acme",
            "the undo steps of the letter went away",
        )?;
        self.act(cx, |editor, _, cx| editor.save(cx))?;
        Ok(())
    }

    /// Unsaved work asks before the résumé takes its place.
    async fn cover_leaves(&self, id: &str, cx: &mut AsyncApp) -> Check {
        let held = self.hold_letter(id)?;
        self.set_company("Held", cx)?;
        self.ask_letter(LetterAct::Resume, cx).await?;
        self.draw("cover-leave", cx).await?;
        self.press(0, cx).await?;
        ensure(
            self.letter_now(cx)?.recipient.company == "Held",
            "Keep editing let the letter go",
        )?;
        // The end of the window takes both documents, so it asks as well.
        self.update(cx, |workspace, window, cx| {
            workspace.update(cx, |workspace, cx| {
                workspace.leave_editor(Leaving::Window, window, cx, |_, window, _| {
                    window.remove_window();
                });
            });
        })?;
        self.still(cx).await?;
        ensure(self.asks(cx)?, "the window did not ask about the letter")?;
        self.press(0, cx).await?;
        self.ask_letter(LetterAct::Resume, cx).await?;
        drop(held);
        self.press(2, cx).await?;
        ensure(
            self.act(cx, |editor, _, _| !editor.shows_letter())?
                && self.stored_company(id)? == "Held",
            "Save and continue did not save the letter and go on",
        )?;
        self.ask_letter(LetterAct::Show(id.into()), cx).await
    }

    /// Another window wrote or deleted the letter first.
    async fn cover_conflicts(&self, id: &str, cx: &mut AsyncApp) -> Check {
        self.set_company("Mine", cx)?;
        self.letter_elsewhere(id, "Theirs")?;
        self.act(cx, |editor, _, cx| editor.save(cx))?;
        self.draw("cover-conflict", cx).await?;
        ensure(self.asks(cx)?, "a refused save did not ask")?;
        self.press(0, cx).await?;
        let copy = self.letter_now(cx)?;
        ensure(
            copy.id != id
                && copy.recipient.company == "Mine"
                && self.stored_company(id)? == "Theirs"
                && self.stored_company(&copy.id)? == "Mine",
            "the copy did not keep both versions",
        )?;
        let store = Store::open(&self.folder).map_err(text)?;
        let gone = store.delete_letter(&copy.id);
        ensure(gone.is_ok(), "the letter did not go")?;
        self.act(cx, |editor, _, cx| editor.follow_letter(cx))?;
        self.still(cx).await?;
        self.draw("cover-deleted", cx).await?;
        self.press(1, cx).await?;
        ensure(
            self.stored_company(&copy.id)? == "Mine" && self.letter_now(cx)?.id == copy.id,
            "Restore did not write the letter back",
        )
    }

    /// The menu by the keyboard: a row, its name, and its small buttons.
    async fn cover_menu(&self, cx: &mut AsyncApp) -> Check {
        let open = self.letter_now(cx)?.id;
        let (x, y, _) = self.place("document-menu", cx)?;
        self.click(x, y, cx).await?;
        self.still(cx).await?;
        ensure(
            self.is_open("document-menu", cx)?,
            "a click did not open the document menu",
        )?;
        self.key("home", cx).await?;
        self.key("down", cx).await?;
        self.key("down", cx).await?;
        self.draw("cover-menu", cx).await?;
        self.key("up", cx).await?;
        self.key("f2", cx).await?;
        self.still(cx).await?;
        self.draw("cover-rename", cx).await?;
        ensure(
            self.asks(cx)? && self.letter_now(cx)?.id == open,
            "F2 on a letter did not ask for its name",
        )?;
        self.type_fast(" Named", cx)?;
        self.key("enter", cx).await?;
        self.still(cx).await?;
        self.draw("cover-named", cx).await?;
        let named = self.letters_now()?;
        ensure(
            named.iter().any(|letter| letter.title.ends_with(" Named")),
            "the new letters did not go behind the name of the letter",
        )
    }

    /// The menu is as wide as its longest name needs, between two bounds.
    async fn cover_widths(&self, cx: &mut AsyncApp) -> Check {
        let before = self.act(cx, |editor, _, _| editor.letters.rows.clone())?;
        let long = "Gesellschaft für angewandte Forschung und Entwicklung";
        for (name, least, most) in [
            ("Acme", 256.0, 256.0),
            ("Institut für angewandte Kunst", 257.0, 319.0),
            (long, 320.0, 320.0),
        ] {
            self.act(cx, |editor, _, cx| {
                let id = editor.letter().map(|letter| letter.id.clone());
                let rows = editor.letters.rows.iter_mut();
                for row in rows.filter(|row| Some(&row.id) != id.as_ref()) {
                    row.name = name.into();
                }
                cx.notify();
            })?;
            self.still(cx).await?;
            let (x, y, _) = self.place("document-menu", cx)?;
            self.click(x, y, cx).await?;
            self.still(cx).await?;
            self.draw(&format!("cover-menu-{most}"), cx).await?;
            let width = self.update(cx, |_, _, cx| {
                let places = &cx.global::<Places>().0;
                places.get("surface-of-menu").map(|(at, _)| at.size.width)
            })?;
            let width = f32::from(width.ok_or("the menu has no place")?);
            ensure(
                (least - 0.5..=most + 0.5).contains(&width),
                &format!("the menu is {width} wide for {name:?}"),
            )?;
            self.key("escape", cx).await?;
            self.still(cx).await?;
        }
        self.act(cx, |editor, _, _| editor.letters.rows = before)
    }

    async fn cover_deletes(&self, cx: &mut AsyncApp) -> Check {
        let before = self.letters_now()?.len();
        self.ask_letter(LetterAct::Duplicate, cx).await?;
        self.draw("cover-copy", cx).await?;
        let copy = self.letter_now(cx)?;
        ensure(
            self.letters_now()?.len() == before + 1 && copy.recipient.company.is_empty(),
            "the copy for another company did not open",
        )?;
        self.ask_letter(LetterAct::Delete(copy.id.clone()), cx)
            .await?;
        self.draw("cover-delete", cx).await?;
        self.press(1, cx).await?;
        self.draw("cover-undo", cx).await?;
        ensure(
            self.letters_now()?.len() == before && self.letter_now(cx)?.id != copy.id,
            "the delete did not take the letter and show the next one",
        )?;
        // The button of the note at the top.
        self.click(1376.0, 847.0, cx).await?;
        self.draw("cover-back", cx).await?;
        ensure(
            self.letters_now()?
                .iter()
                .any(|letter| letter.id == copy.id),
            "the undo did not bring the letter back",
        )
    }
}
