//! The name of a tab, edited where it stands: the letters and the tab keep
//! their place, and the keys, the mouse, and a lost focus do what they do on
//! the web.

use gpui::{EntityInputHandler as _, MouseButton, Pixels};

use super::speed::at;
use super::*;
use crate::editor::OpenTab;
use crate::theme::Choice;

const LONG: &str = "Lead engineer for the whole of the platform and more";
/// The icon, and the gaps at its sides.
const TEXT_AT: f32 = 36.0;
const WIDEST: f32 = 224.0;

/// The left edge and the width of a tab.
type Box = (f32, f32);

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.51
}

impl Smoke {
    pub(super) fn tab_box(&self, index: usize, cx: &mut AsyncApp) -> Check<Box> {
        let editor = self.editor(cx)?;
        let found = self.update(cx, |_, _, cx| {
            editor.read(cx).tabs.scroll.bounds_for_item(index + 1)
        })?;
        let found = found.ok_or("the strip has no such tab")?;
        Ok((found.left().into(), found.size.width.into()))
    }

    pub(super) fn open_tabs(&self, cx: &mut AsyncApp) -> Check<Vec<OpenTab>> {
        let editor = self.editor(cx)?;
        self.update(cx, |_, _, cx| editor.read(cx).tabs.open.clone())
    }

    /// The text of the field, what is selected in it, and the place of its caret.
    fn name_state(
        &self,
        cx: &mut AsyncApp,
    ) -> Check<Option<(String, std::ops::Range<usize>, Pixels)>> {
        let editor = self.editor(cx)?;
        self.update(cx, |_, _, cx| {
            let renaming = editor.read(cx).tabs.renaming.as_ref()?;
            let input = renaming.input.read(cx);
            Some((
                input.value().to_string(),
                input.selected_range(),
                input
                    .cursor_layout()
                    .map_or(gpui::px(-1.0), |(caret, _)| caret.left()),
            ))
        })
    }

    async fn rename_tab(&self, index: usize, cx: &mut AsyncApp) -> Check {
        let editor = self.editor(cx)?;
        self.update(cx, |_, window, cx| {
            editor.update(cx, |editor, cx| {
                let id = editor.tabs.open[index].id.clone();
                editor.start_rename(&id, window, cx);
            });
        })?;
        self.still(cx).await
    }

    async fn clicks(&self, x: f32, button: MouseButton, count: usize, cx: &mut AsyncApp) -> Check {
        for click_count in 1..=count {
            self.update(cx, |_, window, cx| {
                let position = at(x, 74.0);
                let modifiers = gpui::Modifiers::default();
                window.dispatch_event(
                    gpui::PlatformInput::MouseDown(gpui::MouseDownEvent {
                        button,
                        position,
                        modifiers,
                        click_count,
                        first_mouse: false,
                    }),
                    cx,
                );
                window.dispatch_event(
                    gpui::PlatformInput::MouseUp(gpui::MouseUpEvent {
                        button,
                        position,
                        modifiers,
                        click_count,
                    }),
                    cx,
                );
            })?;
            self.still(cx).await?;
        }
        Ok(())
    }

    fn title_is(&self, index: usize, title: &str, cx: &mut AsyncApp) -> Check {
        let now = self.open_tabs(cx)?[index].title.clone();
        ensure(now == title, &format!("the tab is {now:?}, not {title:?}"))
    }

    pub(super) async fn names(&self, cx: &mut AsyncApp) -> Check {
        self.open_sample(cx).await?;
        let ids = self.update(cx, |workspace, _, cx| {
            let resumes = workspace.read(cx).library.read(cx).resumes();
            resumes
                .iter()
                .map(|resume| resume.id.clone())
                .collect::<Vec<_>>()
        })?;
        for id in &ids {
            self.go_to(id, cx)?;
            self.still(cx).await?;
        }
        let last = self.open_tabs(cx)?.len() - 1;
        ensure(last >= 2, "the strip has fewer than three tabs")?;
        let id = self.open_tabs(cx)?[last].id.clone();
        self.go_to(&id, cx)?;
        self.still(cx).await?;
        for (choice, end) in [(Choice::Dark, "dark"), (Choice::Light, "light")] {
            self.update(cx, |workspace, window, cx| {
                workspace.update(cx, |workspace, cx| workspace.set_theme(choice, window, cx));
            })?;
            cx.background_executor().timer(ANIMATION).await;
            self.name_places(end, 0, cx).await?;
            self.name_places(end, last, cx).await?;
        }
        self.name_keys(last, cx).await?;
        self.name_mouse(last, cx).await
    }

    /// Nothing moves when the field opens and closes, and the tab grows with
    /// the letters.
    async fn name_places(&self, end: &str, index: usize, cx: &mut AsyncApp) -> Check {
        let title = self.open_tabs(cx)?[index].title.clone();
        let rest = self.tab_box(index, cx)?;
        self.draw(&format!("name-rest-{index}-{end}"), cx).await?;
        self.rename_tab(index, cx).await?;
        self.picture(&format!("name-open-{index}-{end}"), cx)?;
        let open = self.tab_box(index, cx)?;
        ensure(
            open == rest,
            &format!("the tab moved from {rest:?} to {open:?}"),
        )?;
        let (text, selected, caret) = self.name_state(cx)?.ok_or("no field opened")?;
        ensure(
            text == title && selected == (0..title.len()),
            "the name is not selected as a whole",
        )?;
        ensure(
            (f32::from(caret) - rest.0 - TEXT_AT).abs() < 0.51 + self.snap(cx)?,
            &format!(
                "the first letter is at {caret:?}, and the tab at {}",
                rest.0
            ),
        )?;

        self.write("ab", cx).await?;
        let short = self.tab_box(index, cx)?;
        ensure(short == rest, "the tab got narrower than its old name")?;
        self.key("ctrl-a", cx).await?;
        // The letters come fast, with one frame after them.
        for letter in LONG.chars() {
            let stroke = Keystroke {
                key: letter.to_lowercase().to_string(),
                key_char: Some(letter.to_string()),
                ..Keystroke::default()
            };
            self.update(cx, |_, window, cx| window.dispatch_keystroke(stroke, cx))?;
        }
        self.update(cx, |_, window, cx| window.draw(cx).clear(cx))?;
        self.update(cx, |_, window, cx| window.draw(cx).clear(cx))?;
        let grown = self.tab_box(index, cx)?;
        ensure(
            near(grown.1, WIDEST),
            &format!("a long name made the tab {} wide", grown.1),
        )?;
        self.still(cx).await?;
        self.picture(&format!("name-long-{index}-{end}"), cx)?;
        self.key("escape", cx).await?;
        ensure(self.name_state(cx)?.is_none(), "Escape left the field open")?;
        self.title_is(index, &title, cx)?;
        let after = self.tab_box(index, cx)?;
        ensure(after == rest, "the tab did not come back to its place")
    }

    async fn name_keys(&self, last: usize, cx: &mut AsyncApp) -> Check {
        let title = self.open_tabs(cx)?[last].title.clone();
        let shown = self.open_id(cx)?;

        // Escape gave the focus back to the tab, so F2 works there.
        self.key("f2", cx).await?;
        ensure(self.name_state(cx)?.is_some(), "F2 did not open the name")?;
        self.write("ab", cx).await?;
        self.key("enter", cx).await?;
        self.picture("name-bad", cx)?;
        ensure(
            self.name_state(cx)?.is_some_and(|(text, ..)| text == "ab"),
            "a name of 2 letters closed the field",
        )?;
        let editor = self.editor(cx)?;
        let refused = |cx: &mut AsyncApp| {
            self.update(cx, |_, _, cx| {
                let renaming = editor.read(cx).tabs.renaming.as_ref();
                renaming.is_some_and(|renaming| renaming.is_refused(cx))
            })
        };
        ensure(refused(cx)?, "the line does not mark the bad name")?;
        self.write("c", cx).await?;
        ensure(!refused(cx)?, "the line still marks a name that changed")?;
        self.key("backspace", cx).await?;
        // The field loses the focus: the old name comes back.
        self.name_blurs(cx).await?;
        ensure(
            self.name_state(cx)?.is_none(),
            "a lost focus left the field open",
        )?;
        self.title_is(last, &title, cx)?;

        // An empty name is no name.
        self.rename_tab(last, cx).await?;
        self.key("backspace", cx).await?;
        self.key("enter", cx).await?;
        ensure(
            self.name_state(cx)?.is_none(),
            "an empty name left the field open",
        )?;
        self.title_is(last, &title, cx)?;

        // An input method: the Enter that ends a word does not save.
        self.rename_tab(last, cx).await?;
        self.compose_name("工程", cx)?;
        self.key("enter", cx).await?;
        ensure(
            self.name_state(cx)?.is_some(),
            "the Enter of a word saved the name",
        )?;
        self.key("escape", cx).await?;

        // Enter saves the name of a tab that is not open, and does not open it.
        let other = self.open_tabs(cx)?[0].clone();
        ensure(other.id != shown, "the first tab is the open one")?;
        self.rename_tab(0, cx).await?;
        self.write("Mine", cx).await?;
        self.key("enter", cx).await?;
        self.title_is(0, "Mine", cx)?;
        ensure(self.open_id(cx)? == shown, "Enter opened the résumé")?;
        self.key("f2", cx).await?;
        ensure(
            self.name_state(cx)?.is_some(),
            "Enter did not go back to the tab",
        )?;
        // What a lost focus saves.
        self.write("Yours", cx).await?;
        self.name_blurs(cx).await?;
        self.title_is(0, "Yours", cx)?;
        self.update(cx, |_, window, cx| crate::toast::check::clear(window, cx))
    }

    /// A hidden window is never active, so its fields say no goodbye.
    async fn name_blurs(&self, cx: &mut AsyncApp) -> Check {
        let editor = self.editor(cx)?;
        self.update(cx, |_, window, cx| {
            editor.update(cx, |editor, cx| editor.finish_rename(false, window, cx));
        })?;
        self.still(cx).await
    }

    fn compose_name(&self, word: &str, cx: &mut AsyncApp) -> Check {
        let editor = self.editor(cx)?;
        self.update(cx, |_, window, cx| {
            let input = editor.read(cx).tabs.renaming.as_ref();
            let input = input.map(|renaming| renaming.input.clone());
            if let Some(input) = input {
                input.update(cx, |input, cx| {
                    input.replace_and_mark_text_in_range(None, word, None, window, cx);
                });
            }
        })
    }

    /// The mouse on the tab during the edit, and two clicks on another tab.
    async fn name_mouse(&self, last: usize, cx: &mut AsyncApp) -> Check {
        let shown = self.open_id(cx)?;
        let tabs = self.open_tabs(cx)?.len();
        self.rename_tab(last, cx).await?;
        let (left, width) = self.tab_box(last, cx)?;
        let close = left + width - 18.0;
        self.clicks(close, MouseButton::Left, 1, cx).await?;
        self.clicks(close, MouseButton::Middle, 1, cx).await?;
        self.clicks(close, MouseButton::Right, 1, cx).await?;
        self.picture("name-mouse", cx)?;
        ensure(
            self.open_tabs(cx)?.len() == tabs && self.name_state(cx)?.is_some(),
            "the mouse closed the tab or its field",
        )?;
        self.key("escape", cx).await?;

        let (left, _) = self.tab_box(0, cx)?;
        let first = self.open_tabs(cx)?[0].id.clone();
        self.clicks(left + 50.0, MouseButton::Left, 2, cx).await?;
        ensure(
            self.open_id(cx)? == first && self.name_state(cx)?.is_some(),
            "two clicks did not open the tab and its name",
        )?;
        self.key("escape", cx).await?;

        // Unsaved work that cannot be saved stops the move, and no name opens.
        self.go_to(&shown, cx)?;
        self.still(cx).await?;
        self.write_name("Held", cx).await?;
        let held = self.hold(&shown)?;
        self.clicks(left + 50.0, MouseButton::Left, 2, cx).await?;
        ensure(
            self.asks(cx)? && self.open_id(cx)? == shown && self.name_state(cx)?.is_none(),
            "a stopped move opened a name",
        )?;
        drop(held);
        self.press(0, cx).await
    }
}
