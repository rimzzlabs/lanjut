//! Pictures of each step of the tours. `tongue-tour-de` is the wide window,
//! `tongue-tour-de-900x600` one of that size, and `-dark` at the end takes the
//! dark theme.

use lanjut_core::words::LANGUAGES;

use super::*;
use crate::theme::Choice;
use crate::tours::steps::Tour;

pub const PICTURES: &str = "tongue-tour-";

impl Smoke {
    pub(in crate::smoke) async fn tour_looks(&self, part: &str, cx: &mut AsyncApp) -> Check {
        let part = part.trim_start_matches(PICTURES);
        let (plain, is_dark) = part
            .strip_suffix("-dark")
            .map_or((part, false), |part| (part, true));
        let (language, size) = plain.split_once('-').unwrap_or((plain, ""));
        let known = LANGUAGES.into_iter().find(|id| *id == language);
        let language = known.ok_or("no such language")?;
        self.open_sample(cx).await?;
        self.update(cx, |workspace, window, cx| {
            workspace.update(cx, |workspace, cx| {
                workspace.pick_language(language, window, cx);
                if is_dark {
                    workspace.set_theme(Choice::Dark, window, cx);
                }
            });
        })?;
        if let Some((width, height)) = size.split_once('x') {
            let (width, height) = (width.parse().map_err(text)?, height.parse().map_err(text)?);
            self.resize_both(width, height, cx).await?;
        }
        let of_editor = if size.is_empty() {
            Tour::Editor
        } else {
            Tour::EditorSheet
        };
        for tour in [of_editor, Tour::Library, Tour::Template] {
            self.update(cx, |workspace, window, cx| {
                workspace.update(cx, |workspace, cx| {
                    match tour {
                        Tour::Library => workspace.close(window, cx),
                        Tour::Template => workspace.show_templates(window, cx),
                        Tour::Editor | Tour::EditorSheet => {}
                    }
                    workspace.start_tour(tour, window, cx);
                });
            })?;
            for step in tour.steps() {
                let name = format!("tour-{part}-{}-{}", tour.id(), step.id);
                self.draw(&name, cx).await?;
                self.key("enter", cx).await?;
            }
        }
        Ok(())
    }
}
