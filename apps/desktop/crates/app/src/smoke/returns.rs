//! The keyboard after a dialog or a sheet closes: it is on the button that
//! opened it, as on the web. So Enter opens the same one again.

use lanjut_core::backup::Profile;
use lanjut_core::model::now_iso;

use super::*;
use crate::bar::Buttons;
use crate::editor::Tab;
use crate::profiles::Mode;

/// Row of the menu of a résumé: Rename, Duplicate, Download, Delete.
const ROWS: [(&str, usize); 3] = [("rename", 0), ("download", 2), ("delete", 3)];

/// What is wrong, so that one run names every button that loses the focus.
#[derive(Default)]
struct Faults(Vec<String>);

impl Faults {
    fn add(&mut self, found: Check<Option<String>>) {
        if let Some(fault) = found.unwrap_or_else(Some) {
            println!("FAULT {fault}");
            self.0.push(fault);
        }
    }
}

impl Smoke {
    async fn button_place(&self, id: &str, cx: &mut AsyncApp) -> Check<(f32, f32)> {
        for _ in 0..30 {
            self.update(cx, |_, window, cx| {
                cx.set_global(Buttons::default());
                window.refresh();
            })?;
            self.settled(cx).await?;
            let (found, size) = self.update(cx, |_, window, cx| {
                let found = cx.global::<Buttons>().0.get(id).copied();
                (found, window.viewport_size())
            })?;
            let Some(found) = found else {
                self.draw("returns-none", cx).await?;
                let all = self.update(cx, |_, _, cx| {
                    let all = &cx.global::<Buttons>().0;
                    all.keys().cloned().collect::<Vec<_>>().join(" ")
                })?;
                return Err(format!("there is no button {id}, only {all}"));
            };
            let middle = found.center();
            if middle.y < size.height - px(30.0) {
                return Ok((middle.x.into(), super::speed::down(middle)));
            }
            // The button is further down in its panel.
            let position = gpui::point(middle.x, size.height / 2.0);
            self.update(cx, |_, window, cx| {
                let wheel = gpui::ScrollEvent {
                    position,
                    delta: gpui::ScrollDelta::Pixels(gpui::point(px(0.0), px(-120.0))),
                    ..Default::default()
                };
                window.dispatch_event(gpui::PlatformInput::Scroll(wheel), cx);
            })?;
        }
        Err(format!("the button {id} does not come into view"))
    }

    pub(super) async fn click_button(&self, id: &str, cx: &mut AsyncApp) -> Check {
        let (x, y) = self.button_place(id, cx).await?;
        self.click(x, y, cx).await?;
        self.over_rests(cx).await
    }

    async fn over_rests(&self, cx: &mut AsyncApp) -> Check {
        cx.background_executor().timer(ANIMATION).await;
        self.settled(cx).await
    }

    /// Which of a dialog, a sheet, the feedback, and the forms are open.
    fn open_now(&self, cx: &mut AsyncApp) -> Check<[bool; 4]> {
        self.update(cx, |workspace, window, cx| {
            let asks = window.has_active_dialog(cx);
            let workspace = workspace.read(cx);
            let forms = workspace.editor.as_ref().is_some_and(|editor| {
                let forms = editor.read(cx).forms_focus();
                forms.contains_focused(window, cx)
            });
            [
                asks,
                workspace.sheet.is_some(),
                workspace.feedback_sheet.open,
                forms,
            ]
        })
    }

    /// Opens it with a click, closes it in each way, and opens it again with
    /// Enter. Gives what is wrong.
    async fn comes_back(
        &self,
        id: &str,
        ends: &[&str],
        cx: &mut AsyncApp,
    ) -> Check<Option<String>> {
        let before = self.open_now(cx)?;
        for end in ends {
            if before == [false; 4] {
                self.start_in_sidebar(cx).await?;
            }
            self.click_button(id, cx).await?;
            let opened = self.open_now(cx)?;
            if opened == before {
                self.draw(&format!("returns-{id}-none"), cx).await?;
                return Ok(Some(format!("{id} opened nothing")));
            }
            if *end == "escape" {
                self.key("escape", cx).await?;
            } else {
                self.click_button(end, cx).await?;
            }
            self.over_rests(cx).await?;
            if self.open_now(cx)? != before {
                return Ok(Some(format!("{end} did not close what {id} opened")));
            }
            self.key("enter", cx).await?;
            self.over_rests(cx).await?;
            let opens = self.open_now(cx)? == opened;
            self.draw(&format!("returns-{id}"), cx).await?;
            self.key("escape", cx).await?;
            self.over_rests(cx).await?;
            if !opens {
                return Ok(Some(format!("after {end} the focus is not on {id}")));
            }
        }
        Ok(None)
    }

    /// The focus starts on a button of the sidebar, where the fault left it. That
    /// one opens a menu, which is none of what the test looks for.
    pub(super) async fn start_in_sidebar(&self, cx: &mut AsyncApp) -> Check {
        self.go(cx, |workspace, window, cx| {
            workspace.settings_focus.focus(window, cx);
        })?;
        self.settled(cx).await
    }

    pub(super) async fn returns(&self, cx: &mut AsyncApp) -> Check {
        let mut wrong = Faults::default();
        wrong.add(self.comes_back("new", &["escape", "back"], cx).await);
        wrong.add(self.rows_come_back(cx).await);

        self.go(cx, |workspace, window, cx| {
            workspace.show_tracker(window, cx)
        })?;
        wrong.add(self.comes_back("new-application", &["escape"], cx).await);

        self.open_sample(cx).await?;
        self.settled(cx).await?;
        wrong.add(
            self.comes_back("add-section", &["escape", "cancel"], cx)
                .await,
        );
        wrong.add(self.new_tab_comes_back(cx).await);
        self.act(cx, |editor, _, cx| editor.show_tab(Tab::Document, cx))?;
        wrong.add(
            self.comes_back("paste", &["escape", "close-dialog"], cx)
                .await,
        );
        wrong.add(self.undo_after(cx).await);
        wrong.add(self.comes_back("report-import", &["escape"], cx).await);

        self.resize_both(1200, HEIGHT, cx).await?;
        wrong.add(self.comes_back("edit-forms", &["escape"], cx).await);
        self.resize_both(WIDTH, HEIGHT, cx).await?;

        wrong.add(self.profile_comes_back(cx).await);
        wrong.add(self.card_goes(cx).await);
        let count = wrong.0.len();
        ensure(count == 0, &format!("{count} faults"))
    }

    /// A dialog that a row of a menu opens gives the focus to the button of the
    /// menu, and Enter opens the menu again.
    async fn rows_come_back(&self, cx: &mut AsyncApp) -> Check<Option<String>> {
        let id = self.update(cx, |workspace, _, cx| {
            let workspace = workspace.read(cx);
            workspace.library.read(cx).resumes()[0].id.clone()
        })?;
        let button = format!("more-{id}");
        self.click_button(&button, cx).await?;
        self.key("escape", cx).await?;
        self.over_rests(cx).await?;
        let own = self.focused(cx)?;
        for (name, down) in ROWS {
            self.start_in_sidebar(cx).await?;
            self.click_button(&button, cx).await?;
            for _ in 0..=down {
                self.key("down", cx).await?;
            }
            self.key("enter", cx).await?;
            self.over_rests(cx).await?;
            if !self.asks(cx)? {
                return Ok(Some(format!("the row {name} opened nothing")));
            }
            self.key("escape", cx).await?;
            self.over_rests(cx).await?;
            if own.is_none() || self.focused(cx)? != own {
                return Ok(Some(format!("after {name} the focus is not on the menu")));
            }
        }
        Ok(None)
    }

    /// The list of the tabs closes before the sheet opens. The focus goes back
    /// to the button of the list.
    async fn new_tab_comes_back(&self, cx: &mut AsyncApp) -> Check<Option<String>> {
        // With a tab for each résumé there is no list, and the button opens the
        // sheet itself.
        let wrong = self.comes_back("add-tab", &["escape", "back"], cx).await?;
        if wrong.is_some() {
            return Ok(wrong);
        }
        self.go(cx, |workspace, window, cx| {
            let open = workspace
                .editor
                .as_ref()
                .map(|open| open.read(cx).resume().id.clone());
            let all = workspace.library.read(cx).resumes().to_vec();
            let other = all.iter().find(|resume| Some(&resume.id) != open.as_ref());
            if let Some(other) = other {
                workspace.close_tab(&other.id, window, cx);
            }
        })?;
        self.settled(cx).await?;
        self.click_button("add-tab", cx).await?;
        self.key("escape", cx).await?;
        self.over_rests(cx).await?;
        let own = self.focused(cx)?;
        self.start_in_sidebar(cx).await?;
        self.click_button("add-tab", cx).await?;
        self.click_button("new-resume", cx).await?;
        if !self.open_now(cx)?[1] {
            return Ok(Some("the list of the tabs opened no sheet".into()));
        }
        self.key("escape", cx).await?;
        self.over_rests(cx).await?;
        let back = own.is_some() && self.focused(cx)? == own;
        Ok((!back).then(|| "after the sheet the focus is not on add-tab".into()))
    }

    /// Ctrl+Z still goes to the editor after a dialog that a button opened.
    async fn undo_after(&self, cx: &mut AsyncApp) -> Check<Option<String>> {
        let before = self.now(cx)?;
        self.act(cx, |editor, window, cx| {
            editor.change(window, cx, |resume| {
                resume.header.fields.set_plain("firstName", "Undone");
            });
        })?;
        self.start_in_sidebar(cx).await?;
        self.click_button("paste", cx).await?;
        self.key("escape", cx).await?;
        self.over_rests(cx).await?;
        self.key("ctrl-z", cx).await?;
        self.settled(cx).await?;
        let same = self.now(cx)?.header == before.header;
        Ok((!same).then(|| "Ctrl+Z does nothing after a dialog".into()))
    }

    /// The question over the sheet of a profile goes back into the sheet.
    async fn profile_comes_back(&self, cx: &mut AsyncApp) -> Check<Option<String>> {
        self.go(cx, |workspace, window, cx| {
            let mut other = Profile::new("Grace");
            other.header.fields.set_plain("firstName", "Grace");
            other.updated_at = now_iso();
            workspace.library.update(cx, |library, cx| {
                library.add_profile(&other, window, cx);
            });
            workspace.show_profile(Mode::Active, window, cx);
            // The note about the new profile lies over the button.
            crate::toast::check::clear(window, cx);
        })?;
        self.over_rests(cx).await?;
        let wrong = self
            .comes_back("delete-profile", &["escape", "cancel"], cx)
            .await?;
        self.key("escape", cx).await?;
        self.over_rests(cx).await?;
        Ok(wrong)
    }

    /// The card whose menu asked is gone. Tab still goes to something.
    async fn card_goes(&self, cx: &mut AsyncApp) -> Check<Option<String>> {
        // The first row of the sidebar.
        self.click(110.0, 116.0, cx).await?;
        self.settled(cx).await?;
        let id = self.update(cx, |workspace, _, cx| {
            let workspace = workspace.read(cx);
            workspace.library.read(cx).resumes()[0].id.clone()
        })?;
        self.click_button(&format!("more-{id}"), cx).await?;
        self.key("up", cx).await?;
        self.key("enter", cx).await?;
        self.over_rests(cx).await?;
        self.click_button("delete", cx).await?;
        self.over_rests(cx).await?;
        self.over_rests(cx).await?;
        self.key("tab", cx).await?;
        let rests = self.update(cx, |_, window, cx| {
            window
                .focused(cx)
                .is_some_and(|focus| focus.is_rendered(window))
        })?;
        self.draw("returns-gone", cx).await?;
        Ok((!rests).then(|| "Tab does nothing after the card is gone".into()))
    }
}
