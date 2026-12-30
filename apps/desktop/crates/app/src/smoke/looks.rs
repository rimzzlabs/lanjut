//! The parts that all screens share, in both themes, for a picture beside the
//! same part of the web app.

use gpui_component::input::AnyInputState;

use super::*;
use crate::theme::Choice;

impl Smoke {
    pub(super) async fn looks(&self, cx: &mut AsyncApp) -> Check {
        for (choice, end) in [(Choice::Light, "light"), (Choice::Dark, "dark")] {
            self.update(cx, |workspace, window, cx| {
                workspace.update(cx, |workspace, cx| workspace.set_theme(choice, window, cx));
            })?;
            cx.background_executor().timer(ANIMATION).await;
            self.draw(&format!("look-library-{end}"), cx).await?;
            self.nothing_found(end, cx).await?;
            self.asks_over_library(end, cx).await?;
            self.beside_asks(cx).await?;
            self.tip_and_toast(end, cx).await?;
            self.overlay(
                &format!("look-create-{end}"),
                cx,
                |workspace, window, cx| {
                    workspace.create(Start::Sample, None, None, window, cx);
                },
            )
            .await?;
            self.update(cx, |workspace, window, cx| {
                workspace.update(cx, |workspace, cx| workspace.close_sheet(window, cx));
            })?;
            cx.background_executor().timer(ANIMATION).await;
        }
        Ok(())
    }

    /// A search with no match shows what was searched, and offers to make it.
    async fn nothing_found(&self, end: &str, cx: &mut AsyncApp) -> Check {
        let look_for = |words: &'static str, cx: &mut AsyncApp| {
            self.update(cx, |workspace, window, cx| {
                let search = workspace.read(cx).library.read(cx).search.clone();
                search.update(cx, |search, cx| search.set_value(words, window, cx));
            })
        };
        look_for("zebra", cx)?;
        cx.background_executor().timer(ANIMATION).await;
        self.draw(&format!("look-search-{end}"), cx).await?;
        // The place of the web: `click` adds the strip of the window.
        self.click(833.0, 342.0, cx).await?;
        cx.background_executor().timer(ANIMATION).await;
        let opens = self.update(cx, |workspace, _, cx| {
            matches!(workspace.read(cx).sheet, Some(Sheet::Create(_)))
        })?;
        ensure(opens, "the search with no match makes no résumé")?;
        self.update(cx, |workspace, window, cx| {
            workspace.update(cx, |workspace, cx| workspace.close_sheet(window, cx));
        })?;
        look_for("", cx)?;
        cx.background_executor().timer(ANIMATION).await;
        Ok(())
    }

    async fn asks_over_library(&self, end: &str, cx: &mut AsyncApp) -> Check {
        type Ask = fn(&mut LibraryView, &Resume, &mut Window, &mut Context<LibraryView>);
        let asks: [(&str, Ask); 3] = [
            ("rename", LibraryView::ask_rename),
            ("download", LibraryView::download),
            ("delete", LibraryView::ask_delete),
        ];
        for (name, ask) in asks {
            self.overlay(
                &format!("look-{name}-{end}"),
                cx,
                |workspace, window, cx| {
                    workspace.library.update(cx, |library, cx| {
                        let resume = library.resumes()[2].clone();
                        ask(library, &resume, window, cx);
                    });
                },
            )
            .await?;
            if name == "download" {
                let selected = self.update(cx, |_, window, cx| match window.focused_input(cx) {
                    Some(AnyInputState::Input(input)) => {
                        let input = input.read(cx);
                        input.selected_range() == (0..input.value().len())
                    }
                    _ => false,
                })?;
                ensure(selected, "the name of the file is not selected")?;
            }
            if name == "delete" {
                // The first button has the focus. After a key it shows it.
                self.key("tab", cx).await?;
                self.key("shift-tab", cx).await?;
                self.picture(&format!("look-delete-key-{end}"), cx)?;
            }
            self.update(cx, |_, window, cx| window.close_all_dialogs(cx))?;
            cx.background_executor().timer(ANIMATION).await;
        }
        Ok(())
    }

    /// A press beside a form closes it, and the card itself does not. A
    /// question waits for its buttons.
    async fn beside_asks(&self, cx: &mut AsyncApp) -> Check {
        type Ask = fn(&mut LibraryView, &Resume, &mut Window, &mut Context<LibraryView>);
        let (form, question): (Ask, Ask) = (LibraryView::ask_rename, LibraryView::ask_delete);
        for (ask, x, y, stays) in [
            (form, 720.0, 180.0, true),
            (form, 485.0, 300.0, false),
            (form, 720.0, 700.0, false),
            (form, 300.0, 700.0, false),
            (question, 720.0, 700.0, true),
            (question, 300.0, 700.0, true),
        ] {
            self.update(cx, |workspace, window, cx| {
                let library = workspace.read(cx).library.clone();
                library.update(cx, |library, cx| {
                    let resume = library.resumes()[2].clone();
                    ask(library, &resume, window, cx);
                });
            })?;
            cx.background_executor().timer(ANIMATION).await;
            self.click(x, y, cx).await?;
            cx.background_executor().timer(ANIMATION).await;
            ensure(
                self.asks(cx)? == stays,
                &format!("a press at {x}, {y} is wrong for a dialog"),
            )?;
            self.update(cx, |_, window, cx| window.close_all_dialogs(cx))?;
            cx.background_executor().timer(ANIMATION).await;
        }
        Ok(())
    }

    async fn tip_and_toast(&self, end: &str, cx: &mut AsyncApp) -> Check {
        self.point(260.0, 26.0, cx).await?;
        cx.background_executor()
            .timer(Duration::from_millis(900))
            .await;
        self.still(cx).await?;
        self.picture(&format!("look-tip-{end}"), cx)?;
        self.point(700.0, 700.0, cx).await?;
        self.update(cx, |workspace, window, cx| {
            let library = workspace.read(cx).library.clone();
            library.update(cx, |library, cx| {
                let resume = library.resumes()[2].clone();
                library.delete(&resume, window, cx);
            });
        })?;
        cx.background_executor().timer(ANIMATION).await;
        self.still(cx).await?;
        self.picture(&format!("look-toast-{end}"), cx)?;
        // Undo brings it back for the next pictures.
        self.click(1376.0, 847.0, cx).await?;
        let count = self.update(cx, |workspace, _, cx| {
            workspace.read(cx).library.read(cx).library().resumes.len()
        })?;
        ensure(count == 3, "the undo of the toast did nothing")
    }
}
