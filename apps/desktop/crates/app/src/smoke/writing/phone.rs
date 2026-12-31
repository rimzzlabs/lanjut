//! The spaces of a phone number come while a person types it, and the caret,
//! the undo steps, and the stored number stay right.

use super::*;

impl Smoke {
    fn phone_shows(
        &self,
        input: &Entity<InputState>,
        (shown, caret): (&str, usize),
        doing: &str,
        cx: &mut AsyncApp,
    ) -> Check {
        let editor = self.editor(cx)?;
        let (now, at, stored) = self.update(cx, |_, _, cx| {
            let stored = editor.read(cx).resume().header.fields.plain("phone");
            let state = input.read(cx);
            (state.value().to_string(), state.cursor(), stored.to_owned())
        })?;
        ensure(
            now == shown && at == caret && stored == shown.replace(' ', ""),
            &format!(
                "{doing} the phone field shows {now:?} with the caret at {at} and holds \
                 {stored:?}, not {shown:?} at {caret}"
            ),
        )
    }

    pub(super) async fn phone(&self, cx: &mut AsyncApp) -> Check {
        let editor = self.editor(cx)?;
        self.show_personal(&editor, "editor-phone", cx).await?;
        let input = self.update(cx, |_, window, cx| {
            let field = Field::Header("phone");
            let input = editor.update(cx, |editor, cx| editor.line(field, "", window, cx));
            input.update(cx, |input, cx| {
                input.replace_all("", window, cx);
                input.focus(window, cx);
            });
            input
        })?;
        let caret = |at: usize, cx: &mut AsyncApp| {
            self.update(cx, |_, _, cx| {
                input.update(cx, |input, cx| input.set_selected_range(at..at, cx));
            })
        };
        self.write("62 812-ab", cx).await?;
        self.phone_shows(&input, ("+62 812", 7), "after letters", cx)?;
        self.write("34567890", cx).await?;
        self.phone_shows(&input, ("+62 812 3456 7890", 17), "whole,", cx)?;

        // A space gives way to the digit behind it.
        caret(8, cx)?;
        self.key("backspace", cx).await?;
        self.phone_shows(
            &input,
            ("+62 813 4567 890", 6),
            "after Backspace at a space,",
            cx,
        )?;
        self.write("2", cx).await?;
        self.phone_shows(
            &input,
            ("+62 812 3456 7890", 8),
            "after the digit again,",
            cx,
        )?;
        caret(12, cx)?;
        self.key("delete", cx).await?;
        self.phone_shows(
            &input,
            ("+62 812 3456 890", 13),
            "after Delete at a space,",
            cx,
        )?;

        // Each step goes back with its spaces.
        self.key("ctrl-z", cx).await?;
        self.phone_shows(&input, ("+62 812 3456 7890", 12), "after one undo,", cx)?;
        self.key("ctrl-z", cx).await?;
        self.phone_shows(&input, ("+62 813 4567 890", 6), "after two undos,", cx)?;
        self.key("ctrl-z", cx).await?;
        self.phone_shows(&input, ("+62 812 3456 7890", 8), "after three undos,", cx)?;
        self.key("ctrl-y", cx).await?;
        self.phone_shows(&input, ("+62 813 4567 890", 6), "after a redo,", cx)?;
        self.key("ctrl-z", cx).await?;

        // A paste from a menu is one step. No key says where it starts, so the
        // caret goes back to the end of the step before.
        self.update(cx, |_, window, cx| {
            input.update(cx, |input, cx| {
                input.set_selected_range(4..17, cx);
                input.replace("(21) 555-01.23", window, cx);
            });
        })?;
        self.still(cx).await?;
        self.phone_shows(&input, ("+62 21 5550123", 14), "after a paste,", cx)?;
        self.key("ctrl-z", cx).await?;
        self.phone_shows(
            &input,
            ("+62 812 3456 7890", 8),
            "after the undo of it,",
            cx,
        )?;

        // A number from outside starts new steps, and a paste is one there too.
        self.update(cx, |_, window, cx| {
            editor.update(cx, |editor, cx| editor.undo(window, cx));
            input.update(cx, |input, cx| input.replace_all("+62812", window, cx));
        })?;
        self.still(cx).await?;
        self.phone_shows(&input, ("+62 812", 7), "after another text,", cx)
    }
}
