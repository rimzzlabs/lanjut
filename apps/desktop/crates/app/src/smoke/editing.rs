//! The part of the smoke test that uses the editor.

use super::*;

impl Smoke {
    pub(super) async fn editing(&self, cx: &mut AsyncApp) -> Check {
        let store = Store::open(&self.folder).map_err(text)?;
        let library = store.load().map_err(text)?;
        let resume = library
            .resumes
            .iter()
            .find(|resume| resume.language == "en")
            .ok_or("the sample is not on disk")?;
        let id = resume.id.clone();
        self.update(cx, |workspace, window, cx| {
            workspace.update(cx, |workspace, cx| workspace.open(&id, window, cx));
        })?;
        self.update(cx, |_, window, cx| crate::toast::check::clear(window, cx))?;
        self.draw("editor", cx).await?;
        let editor = self.editor(cx)?;
        self.show_personal(&editor, "form-personal", cx).await?;
        let started = Instant::now();
        self.type_text(&editor, "Smoke", cx)?;
        println!("one edit took {:?}", started.elapsed());
        self.draw("editor-edited", cx).await?;
        // The autosave writes after a pause.
        cx.background_executor()
            .timer(Duration::from_millis(1200))
            .await;
        let stored = store
            .read_resume(&id)
            .map_err(text)?
            .and_then(Result::ok)
            .ok_or("the résumé is gone")?;
        ensure(
            stored.header.fields.plain("firstName") == "Smoke",
            "the edit was not saved",
        )?;
        // Ctrl+Z in a text field stays in that field, also at its first step.
        let input = self
            .first_name(&editor, cx)?
            .ok_or("the form has no first name")?;
        self.update(cx, |_, window, cx| {
            input.update(cx, |input, cx| input.focus(window, cx));
        })?;
        self.draw("editor-focused", cx).await?;
        self.key("x", cx).await?;
        let value =
            |cx: &mut AsyncApp| self.update(cx, |_, _, cx| input.read(cx).value().to_string());
        ensure(value(cx)? != "Smoke", "a key did not reach the field")?;
        self.key("ctrl-z", cx).await?;
        ensure(value(cx)? == "Smoke", "Ctrl+Z did not undo in the field")?;
        for _ in 0..3 {
            self.key("ctrl-z", cx).await?;
        }
        let steps = self.update(cx, |_, _, cx| editor.read(cx).session.can_redo())?;
        ensure(!steps, "Ctrl+Z in a field reached the résumé")?;
        // Without a field, it goes through the steps of the résumé.
        self.update(cx, |_, window, cx| {
            editor.focus_handle(cx).focus(window, cx);
        })?;
        self.key("ctrl-z", cx).await?;
        let undone = self.update(cx, |_, _, cx| editor.read(cx).session.can_redo())?;
        ensure(undone, "Ctrl+Z did not undo in the résumé")
    }

    pub(super) async fn show_personal(
        &self,
        editor: &Entity<Editor>,
        name: &str,
        cx: &mut AsyncApp,
    ) -> Check {
        self.update(cx, |_, _, cx| {
            editor.update(cx, |editor, cx| {
                editor.show_tab(Tab::Content, cx);
                editor.show_part(Some(Part::Personal), cx);
            });
        })?;
        self.draw(name, cx).await
    }

    pub(super) async fn dark(&self, cx: &mut AsyncApp) -> Check {
        let editor = self.editor(cx)?;
        self.draw("dark-editor", cx).await?;
        self.show_personal(&editor, "dark-personal", cx).await?;
        for (tab, name) in [
            (Tab::Layout, "dark-layout"),
            (Tab::Styling, "dark-styling"),
            (Tab::Document, "dark-document"),
        ] {
            self.with_editor(&editor, name, cx, |editor, _, cx| editor.show_tab(tab, cx))
                .await?;
        }
        Ok(())
    }

    pub(super) fn first_name(
        &self,
        editor: &Entity<Editor>,
        cx: &mut AsyncApp,
    ) -> Check<Option<Entity<InputState>>> {
        self.update(cx, |_, _, cx| {
            match editor.read(cx).inputs.get(&Field::Header("firstName")) {
                Some((Input::Line(state), _)) => Some(state.clone()),
                _ => None,
            }
        })
    }

    /// Types into the first name as a keyboard does, and not through the model.
    pub(super) fn type_text(
        &self,
        editor: &Entity<Editor>,
        value: &str,
        cx: &mut AsyncApp,
    ) -> Check {
        let field = Field::Header("firstName");
        let state = self
            .first_name(editor, cx)?
            .ok_or("the form has no first name")?;
        self.update(cx, |_, window, cx| {
            state.update(cx, |state, cx| {
                state.replace_all(value.to_string(), window, cx)
            });
        })?;
        let reached = self.update(cx, |_, _, cx| {
            field.read(editor.read(cx).resume()).as_deref() == Some(value)
        })?;
        ensure(reached, "typing did not reach the résumé")
    }

    /// Opens every section, every tab, and every list of the editor once.
    pub(super) async fn sections(&self, cx: &mut AsyncApp) -> Check {
        let editor = self.editor(cx)?;
        let sections = self.update(cx, |_, _, cx| editor.read(cx).resume().sections.clone())?;
        for section in &sections {
            let part = Part::Section(section.id.clone());
            self.update(cx, |_, _, cx| {
                editor.update(cx, |editor, cx| editor.show_part(Some(part), cx));
            })?;
            self.draw_both(&format!("form-{}", section.type_id), cx)
                .await?;
        }
        let dated = sections
            .iter()
            .find(|section| section.type_id == "experience");
        let dated = dated.ok_or("the sample has no experience")?;
        let entry = dated.entries.first().ok_or("the sample has no job")?;
        self.with_editor(&editor, "menu-dates", cx, |editor, window, cx| {
            editor.show_part(Some(Part::Section(dated.id.clone())), cx);
            editor.show_dates(Some((entry.id.clone(), false)), &dated.id, window, cx);
        })
        .await?;
        self.with_editor(&editor, "tab-layout", cx, |editor, window, cx| {
            editor.show_dates(None, &dated.id, window, cx);
            editor.show_tab(Tab::Layout, cx);
        })
        .await?;
        self.with_editor(&editor, "tab-styling", cx, |editor, _, cx| {
            editor.show_tab(Tab::Styling, cx);
        })
        .await?;
        self.with_editor(&editor, "tab-styling-end", cx, |editor, _, cx| {
            editor.scroll_panel_to_end(cx);
        })
        .await?;
        self.with_editor(&editor, "tab-document", cx, |editor, _, cx| {
            editor.show_tab(Tab::Document, cx);
        })
        .await?;
        self.with_editor(&editor, "readiness", cx, |editor, _, cx| {
            editor.show_tab(Tab::Content, cx);
            editor.show_part(None, cx);
            editor.show_readiness(true, cx);
        })
        .await?;
        self.with_editor(&editor, "tabs-closed", cx, |editor, _, cx| {
            editor.show_readiness(false, cx);
            let other = editor
                .tabs
                .open
                .iter()
                .find(|tab| tab.id != editor.resume().id);
            if let Some(id) = other.map(|tab| tab.id.clone()) {
                cx.emit(EditorEvent::Close(id));
            }
        })
        .await?;
        self.with_editor(&editor, "tabs-list", cx, |editor, window, cx| {
            editor.show_list(true, window, cx);
        })
        .await?;
        self.with_editor(&editor, "dialog-section", cx, |editor, window, cx| {
            editor.show_list(false, window, cx);
            editor.ask_section_name(None, window, cx);
        })
        .await?;
        self.draw_both("dialog-section", cx).await?;
        self.update(cx, |_, window, cx| window.close_all_dialogs(cx))?;
        self.update(cx, |_, window, cx| {
            editor.update(cx, |editor, cx| {
                editor.name_section(None, "Talks", window, cx);
            });
        })?;
        self.draw_both("form-custom", cx).await?;
        self.with_editor(&editor, "form-custom-list", cx, |editor, window, cx| {
            editor.change(window, cx, |resume| {
                if let Some(id) = resume.sections.last().map(|section| section.id.clone()) {
                    lanjut_core::sections::set_variant(resume, &id, true);
                }
            });
            editor.scroll_panel_to_end(cx);
        })
        .await?;
        self.draw_both("form-custom-list", cx).await?;
        self.update(cx, |_, window, cx| {
            editor.update(cx, |editor, cx| {
                editor.undo(window, cx);
                editor.undo(window, cx);
            });
        })?;
        let pages = self.update(cx, |_, _, cx| {
            editor.read(cx).preview().read(cx).page_count()
        })?;
        ensure(pages > 0, "the preview has no page")
    }

    pub(super) async fn with_editor(
        &self,
        editor: &Entity<Editor>,
        name: &str,
        cx: &mut AsyncApp,
        act: impl FnOnce(&mut Editor, &mut Window, &mut Context<Editor>),
    ) -> Check {
        self.overlay(name, cx, |_, window, cx| {
            editor.update(cx, |editor, cx| act(editor, window, cx));
        })
        .await
    }

    /// Two open résumés keep their own undo steps, and a closed tab goes.
    pub(super) async fn tabs(&self, cx: &mut AsyncApp) -> Check {
        let editor = self.editor(cx)?;
        let ids = self.update(cx, |workspace, _, cx| {
            let first = editor.read(cx).resume().id.clone();
            let all = workspace.read(cx).library.read(cx).resumes();
            let other = all.into_iter().find(|resume| resume.id != first);
            other.map(|other| (first, other.id.clone()))
        })?;
        let (first, second) = ids.ok_or("there is no second résumé")?;
        let show = |id: String| {
            move |workspace: &Entity<Workspace>, window: &mut Window, cx: &mut App| {
                workspace.update(cx, |workspace, cx| workspace.open(&id, window, cx));
                let workspace = workspace.read(cx);
                let editor = workspace.editor.as_ref().map(|editor| editor.read(cx));
                let shows = editor.is_some_and(|editor| editor.resume().id == id);
                let undo = editor.is_some_and(|editor| editor.session.can_undo());
                (shows, undo, workspace.tabs.len())
            }
        };
        let before = self.update(cx, |_, _, cx| editor.read(cx).session.can_redo())?;
        ensure(before, "the first tab has no step to redo")?;
        let (shows, undo, count) = self.update(cx, show(second.clone()))?;
        ensure(shows && !undo && count >= 2, "the second tab did not open")?;
        self.draw("tabs-two", cx).await?;
        let (shows, ..) = self.update(cx, show(first.clone()))?;
        let redo = self.update(cx, |_, _, cx| editor.read(cx).session.can_redo())?;
        ensure(shows && redo, "the first tab lost its undo steps")
    }
}
