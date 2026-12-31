//! The label of the document language in each language: none of its words
//! breaks, and the codes beside it stay inside the panel.

use lanjut_core::words::{LANGUAGES, set_language};

use super::super::*;
use crate::bar::widest_word;
use crate::copy::editor::styling as text;
use crate::editor::Tab;
use crate::mark::Drawn;
use crate::ui::SEGMENT;

/// The narrowest panel, the one of a window of 1400, and a wide one.
const PANELS: [f32; 3] = [352.0, 406.0, 480.0];
/// Around the codes, and the pill inside.
const EDGE: f32 = 3.0;
/// Between the label and the codes, as on the web.
const GAP: f32 = 8.0;

impl Smoke {
    pub(super) async fn language_codes(&self, cx: &mut AsyncApp) -> Check {
        // The pill then stands at the last code.
        self.act(cx, |editor, window, cx| {
            editor.change(window, cx, |resume| resume.language = "zh".into());
            editor.show_tab(Tab::Styling, cx);
        })?;
        self.update(cx, |_, _, cx| cx.set_global(Drawn::default()))?;
        for panel in PANELS {
            self.act(cx, |editor, _, cx| editor.set_panel_width(panel, cx))?;
            for language in LANGUAGES {
                set_language(language);
                self.still(cx).await?;
                let (word, pill, window) = self.update(cx, |_, window, cx| {
                    let marks = &cx.global::<Drawn>().0;
                    let pill = marks.iter().find(|(name, _)| name.contains("language"));
                    let width = f32::from(window.viewport_size().width);
                    let word = widest_word(text::LANGUAGE.text(), 14.0, window);
                    (word, pill.map(|(_, place)| *place), width)
                })?;
                let pill = pill.ok_or("the codes have no pill")?;
                let (right, code) = (f32::from(pill.right()) + EDGE, f32::from(pill.size.width));
                let left = right - 7.0 * code - 2.0 * EDGE;
                let from = window - panel + 17.0;
                println!(
                    "{language} {panel}: word {word}, room {}, code {code}",
                    left - from
                );
                ensure(
                    right <= window - 15.0 && code <= SEGMENT + 0.5,
                    &format!("{language} {panel}: the codes end at {right} of {window}"),
                )?;
                ensure(
                    left - from >= word + GAP - 1.0,
                    &format!("{language} {panel}: a word breaks beside the codes"),
                )?;
                self.draw(&format!("codes-{language}-{panel}"), cx).await?;
            }
        }
        set_language(LANGUAGES[0]);
        self.act(cx, |editor, _, cx| editor.show_tab(Tab::Content, cx))
    }
}
