//! Pictures of the line under the code in each language: the code alone, a
//! split, and a split with its edge at the left end, with a text that is right
//! and with one that has an error. `tongue-line-1280x800` names the window.

use lanjut_core::code_edit::CodeFormat;
use lanjut_core::words::{LANGUAGES, set_language};

use super::super::*;
use crate::editor::code::View;

pub const PICTURES: &str = "tongue-line-";

impl Smoke {
    pub(in crate::smoke) async fn line_looks(&self, part: &str, cx: &mut AsyncApp) -> Check {
        let size = part.trim_start_matches(PICTURES);
        let (width, height) = size.split_once('x').ok_or("no size")?;
        let (width, height) = (width.parse().map_err(text)?, height.parse().map_err(text)?);
        self.open_sample(cx).await?;
        self.resize_both(width, height, cx).await?;
        self.go(cx, |workspace, window, cx| {
            workspace.set_developer_mode(true, window, cx);
        })?;
        self.act(cx, |editor, window, cx| editor.show_code(window, cx))?;
        self.show_format(CodeFormat::Json, cx).await?;
        for state in ["right", "wrong"] {
            if state == "wrong" {
                self.break_code(cx).await?;
            }
            for (view, name) in [(View::Code, "alone"), (View::Split, "split")] {
                self.act(cx, |editor, window, cx| {
                    editor.set_code_view(view, window, cx);
                })?;
                self.rest(cx).await?;
                self.lines(&format!("{name}-{state}-{size}"), cx).await?;
            }
            self.act(cx, |editor, window, cx| editor.focus_code(window, cx))?;
            self.key("escape", cx).await?;
            // The edge comes right after the code.
            for _ in 0..2 {
                self.key("tab", cx).await?;
                self.key("home", cx).await?;
            }
            self.rest(cx).await?;
            self.lines(&format!("least-{state}-{size}"), cx).await?;
        }
        Ok(())
    }

    async fn lines(&self, name: &str, cx: &mut AsyncApp) -> Check {
        for language in LANGUAGES {
            set_language(language);
            self.still(cx).await?;
            self.draw(&format!("line-{language}-{name}"), cx).await?;
        }
        set_language(LANGUAGES[0]);
        self.still(cx).await
    }
}
