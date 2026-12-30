//! The language of the interface: the choice in Settings, what the first start
//! takes, and what a change does to the pages that are open.

use std::cell::Cell;
use std::rc::Rc;

use gpui::{App, Context, IntoElement, Styled as _, Window, px};
use lanjut_core::words::{self, LANGUAGES};
use serde_json::{Map, Value};

use crate::copy::language as text;
use crate::guide::GuideView;
use crate::menu::{self, Menu};
use crate::templates::TemplatesView;
use crate::ui;
use crate::workspace::Workspace;

const SETTING: &str = "language";

/// Takes the language that the person chose, or the first one of Windows that
/// Lanjut has.
pub fn load(settings: &Map<String, Value>, of_windows: impl FnOnce() -> Vec<String>) {
    show(first(settings, of_windows));
}

fn first(settings: &Map<String, Value>, of_windows: impl FnOnce() -> Vec<String>) -> &'static str {
    let saved = settings.get(SETTING).and_then(Value::as_str);
    let saved = LANGUAGES.into_iter().find(|id| Some(*id) == saved);
    saved.unwrap_or_else(|| words::first_known(&of_windows()))
}

fn show(id: &str) {
    words::set_language(id);
    // The parts of the window that the UI kit writes itself.
    gpui_component::set_locale(match id {
        "zh" => "zh-CN",
        _ => id,
    });
}

impl Workspace {
    /// The list of the languages. `inner` says whether it is open, for the
    /// popover that it is in.
    pub fn language_select(
        &self,
        place: &'static str,
        inner: Option<Rc<Cell<bool>>>,
        height: f32,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let view = cx.entity();
        let button = ui::select(place, text::LABEL, text::name(words::language()), cx)
            .h(px(height))
            .text_size(px(12.0));
        Menu::new(format!("languages-{place}"), button, move |_: &App| {
            let rows = LANGUAGES.iter().map(|id| {
                let view = view.clone();
                menu::item(text::name(id), move |window, cx| {
                    view.update(cx, |this, cx| this.pick_language(id, window, cx));
                })
                .checked(*id == words::language())
                .into()
            });
            rows.collect()
        })
        .anchor(gpui::Anchor::TopRight, 4.0)
        .tells(inner)
    }

    /// Shows the app in another language. The web loads the page again, so what
    /// waits is saved first. Here the résumé stays open with its undo steps.
    pub fn pick_language(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        if id == words::language() {
            return;
        }
        self.settle(cx);
        show(id);
        self.remember(SETTING, id.into(), window, cx);
        self.library
            .update(cx, |library, cx| library.read_words_again(window, cx));
        if let Some(editor) = &self.editor {
            editor.update(cx, |editor, cx| editor.read_words_again(cx));
        }
        if let Some(templates) = &self.templates {
            templates.update(cx, TemplatesView::read_words_again);
        }
        if let Some(guide) = &self.guide {
            guide.update(cx, GuideView::read_words_again);
        }
        if let Some(feedback) = &self.feedback {
            feedback.update(cx, |feedback, cx| feedback.read_words_again(window, cx));
        }
        if let Some(tracker) = &self.tracker {
            tracker.update(cx, |tracker, cx| tracker.read_words_again(window, cx));
        }
        window.refresh();
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn the_chosen_language_wins_over_the_ones_of_windows() {
        let of_windows = || vec!["sv-SE".to_owned(), "de-AT".to_owned(), "fr-FR".to_owned()];
        let start = |settings: Value| {
            let settings = settings.as_object().cloned().unwrap_or_default();
            first(&settings, of_windows)
        };
        assert_eq!(start(json!({ "language": "zh" })), "zh");
        assert_eq!(start(json!({})), "de");
        assert_eq!(start(json!({ "language": "xx" })), "de");
        assert_eq!(first(&Map::new(), Vec::new), "en");
    }
}
