//! Pictures of a pasted résumé with its colors and of a phone number with its
//! spaces. `tongue-typed-de-900x600-dark` names the language, the window, and
//! the theme as `tongue-de-900x600-dark` does.

use lanjut_core::interchange::to_json;
use lanjut_core::words::LANGUAGES;
use lanjut_core::yaml::to_yaml;

use super::super::*;
use crate::theme::Choice;

pub const PICTURES: &str = "tongue-typed-";

impl Smoke {
    pub(in crate::smoke) async fn typed_looks(&self, part: &str, cx: &mut AsyncApp) -> Check {
        let part = part.trim_start_matches(PICTURES);
        let (part, end) = part
            .strip_suffix("-dark")
            .map_or((part, ""), |part| (part, "-dark"));
        let (language, size) = part.split_once('-').unwrap_or((part, ""));
        let known = LANGUAGES.into_iter().find(|id| *id == language);
        let language = known.ok_or("no such language")?;
        self.open_sample(cx).await?;
        self.update(cx, |workspace, window, cx| {
            workspace.update(cx, |workspace, cx| {
                workspace.pick_language(language, window, cx);
                if !end.is_empty() {
                    workspace.set_theme(Choice::Dark, window, cx);
                }
            });
        })?;
        if let Some((width, height)) = size.split_once('x') {
            let (width, height) = (width.parse().map_err(text)?, height.parse().map_err(text)?);
            self.resize_both(width, height, cx).await?;
            self.act(cx, |editor, _, cx| editor.open_forms(true, cx))?;
        }
        let name = |screen: &str| format!("t-{part}-{screen}{end}");
        let editor = self.editor(cx)?;
        self.show_personal(&editor, &name("personal-typed"), cx)
            .await?;
        self.update(cx, |_, window, cx| {
            let field = Field::Header("phone");
            let input = editor.update(cx, |editor, cx| editor.line(field, "", window, cx));
            input.update(cx, |input, cx| {
                input.replace_all("", window, cx);
                input.focus(window, cx);
            });
        })?;
        self.write("+6281234567890", cx).await?;
        // The row under it stands at the lower edge.
        self.act(cx, |editor, _, cx| {
            let next = editor.resume().sections.first().map(|it| it.id.clone());
            editor.scroll_to(&next.unwrap_or_default(), false, cx);
        })?;
        self.settled(cx).await?;
        self.draw(&name("phone"), cx).await?;

        let resume = sample("en", "Sample en");
        let input = self.update(cx, |_, window, cx| {
            editor.update(cx, |editor, cx| editor.ask_paste(window, cx))
        })?;
        for (screen, words) in [
            ("paste-yaml", to_yaml(&resume)),
            ("paste-json", to_json(&resume)),
            (
                "paste-error",
                "{\n  \"schemaVersion\": 28,\n  \"title\": ".into(),
            ),
        ] {
            self.update(cx, |_, window, cx| {
                input.update(cx, |input, cx| input.replace_all(words, window, cx));
            })?;
            self.settled(cx).await?;
            self.draw(&name(screen), cx).await?;
        }
        Ok(())
    }
}
