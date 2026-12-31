//! The language of the interface changes what the person reads, and never what
//! the résumé stores: the same edits in each language give the same document.

use lanjut_core::labels::{LANGUAGE_LEVELS, SKILL_LEVELS};
use lanjut_core::links::editable_links;
use lanjut_core::registry::SectionKind;
use lanjut_core::words::{LANGUAGES, set_language, word_in};
use serde_json::Value;

use super::*;
use crate::popup::Places;

const FORMS: [SectionKind; 8] = [
    SectionKind::Experience,
    SectionKind::Internship,
    SectionKind::Projects,
    SectionKind::Organizations,
    SectionKind::Education,
    SectionKind::Certifications,
    SectionKind::Skills,
    SectionKind::Languages,
];

/// The ids differ from one résumé to the next.
fn without_ids(value: Value) -> Value {
    match value {
        Value::Object(fields) => {
            let kept = fields.into_iter().filter(|(key, _)| key != "id");
            Value::Object(kept.map(|(key, value)| (key, without_ids(value))).collect())
        }
        Value::Array(items) => Value::Array(items.into_iter().map(without_ids).collect()),
        value => value,
    }
}

/// What the file holds, without the title and the language, which the web takes
/// from the interface too.
fn plain(resume: &Resume) -> Check<Value> {
    let mut value = without_ids(serde_json::to_value(resume).map_err(text)?);
    if let Some(fields) = value.as_object_mut() {
        for key in [
            "title",
            "language",
            "createdAt",
            "updatedAt",
            "revision",
            "profileId",
        ] {
            fields.remove(key);
        }
    }
    Ok(value)
}

impl Smoke {
    pub(super) async fn words(&self, cx: &mut AsyncApp) -> Check {
        self.update(cx, |_, _, cx| cx.set_global(Places::default()))?;
        self.switch(cx).await?;
        let file = self.folder.join("Imported.json");
        let json = Format::Json.bytes(&sample("en", "x")).map_err(text)?;
        std::fs::write(&file, json).map_err(text)?;
        let mut first: Option<Vec<Value>> = None;
        for id in LANGUAGES {
            set_language(id);
            let stored = self.same_edits(id, &file, cx).await;
            let stored = stored.map_err(|error| format!("{id}: {error}"))?;
            match &first {
                None => first = Some(stored),
                Some(first) => {
                    for (at, (first, stored)) in first.iter().zip(&stored).enumerate() {
                        ensure(
                            first == stored,
                            &format!("{id}: the edits stored another résumé ({at})"),
                        )?;
                    }
                }
            }
        }
        Ok(())
    }

    /// Picks a language in the settings with the résumé open: the words change,
    /// and the résumé and its undo steps stay.
    async fn switch(&self, cx: &mut AsyncApp) -> Check {
        self.open_sample(cx).await?;
        let editor = self.editor(cx)?;
        let before = self.update(cx, |workspace, window, cx| {
            editor.update(cx, |editor, cx| {
                editor.change(window, cx, |resume| {
                    resume.header.fields.set_plain("firstName", "Ada");
                });
            });
            workspace.update(cx, |workspace, cx| {
                workspace.show_settings(true, window, cx);
            });
            editor.read(cx).resume().clone()
        })?;
        self.still(cx).await?;
        let (x, y, _) = self.place("languages-settings-language", cx)?;
        self.click(x, y, cx).await?;
        self.picture("menu-languages", cx)?;
        self.key("escape", cx).await?;
        self.still(cx).await?;
        ensure(
            !self.is_open("languages-settings-language", cx)?,
            "Escape did not close the list of the languages",
        )?;
        let settings = self.update(cx, |this, _, cx| this.read(cx).settings_open)?;
        ensure(settings, "Escape in the list closed the settings too")?;
        self.key("enter", cx).await?;
        self.press_all(&["home", "down", "down", "down", "down", "enter"], cx)
            .await?;
        self.still(cx).await?;
        self.draw("settings-de", cx).await?;
        let chosen = lanjut_core::words::language();
        ensure(chosen == "de", &format!("the menu picked {chosen}"))?;
        let store = Store::open(&self.folder).map_err(text)?;
        let saved = store.settings().get("language").cloned();
        ensure(saved == Some("de".into()), "the language was not saved")?;
        let (after, open) = self.update(cx, |workspace, window, cx| {
            let open = workspace.read(cx).settings_open;
            workspace.update(cx, |workspace, cx| {
                workspace.show_settings(false, window, cx);
            });
            let after = editor.read(cx).resume().clone();
            editor.update(cx, |editor, cx| editor.undo(window, cx));
            (after, open)
        })?;
        ensure(open, "the choice closed the settings")?;
        ensure(after == before, "another language changed the résumé")?;
        let name = self.update(cx, |_, _, cx| {
            let header = &editor.read(cx).resume().header;
            header.fields.plain("firstName").to_owned()
        })?;
        ensure(name != "Ada", "another language dropped the undo steps")?;
        self.update(cx, |workspace, window, cx| {
            workspace.update(cx, |workspace, cx| {
                workspace.show_sheet(Sheet::Preferences, window, cx);
            });
        })?;
        self.still(cx).await?;
        self.draw("sheet-preferences-de", cx).await?;
        self.update(cx, |workspace, window, cx| {
            workspace.update(cx, |workspace, cx| {
                workspace.close_sheet(window, cx);
                workspace.close(window, cx);
            });
        })?;
        for (name, show) in [
            (
                "library",
                Workspace::close as fn(&mut Workspace, &mut Window, &mut Context<Workspace>),
            ),
            ("templates", Workspace::show_templates),
            ("tracker", Workspace::show_tracker),
            ("feedback", Workspace::show_feedback),
        ] {
            for id in ["de", "zh"] {
                self.update(cx, |workspace, window, cx| {
                    workspace.update(cx, |workspace, cx| {
                        workspace.pick_language(id, window, cx);
                        show(workspace, window, cx);
                    });
                })?;
                self.draw(&format!("page-{name}-{id}"), cx).await?;
            }
        }
        self.update(cx, |workspace, window, cx| {
            workspace.update(cx, |workspace, cx| {
                workspace.close_feedback(window, cx);
                workspace.close(window, cx);
            });
        })
    }

    async fn new_resume(&self, start: Start, cx: &mut AsyncApp) -> Check<Entity<Editor>> {
        self.update(cx, |workspace, window, cx| {
            workspace.update(cx, |workspace, cx| {
                workspace.create(start, None, None, window, cx);
            });
        })?;
        self.draw("words-sheet", cx).await?;
        self.update(cx, |workspace, _, cx| {
            if let Some(Sheet::Create(sheet)) = workspace.read(cx).sheet.clone() {
                sheet.update(cx, |sheet, cx| sheet.submit(cx));
            }
        })?;
        self.still(cx).await?;
        self.editor(cx)
    }

    async fn same_edits(
        &self,
        language: &str,
        file: &Path,
        cx: &mut AsyncApp,
    ) -> Check<Vec<Value>> {
        let shown = |editor: &Entity<Editor>, cx: &mut AsyncApp| {
            self.update(cx, |_, _, cx| editor.read(cx).resume().clone())
        };
        let started = self.new_resume(Start::Sample, cx).await?;
        let example = shown(&started, cx)?;
        ensure(
            example.header == sample(language, "").header,
            "the sample is not the one of the language",
        )?;

        let editor = self.new_resume(Start::Blank, cx).await?;
        let blank = shown(&editor, cx)?;
        let untitled = word_in(language, "forms.create.untitled");
        ensure(
            blank.title == untitled && blank.language == language,
            "a new résumé does not take the title and the language",
        )?;
        self.fill_forms(&editor, cx).await?;
        self.draw(&format!("words-{language}"), cx).await?;
        let edited = shown(&editor, cx)?;

        self.update(cx, |_, window, cx| {
            editor.update(cx, |editor, cx| {
                editor.show_tab(Tab::Document, cx);
                editor.import_path(file, window, cx);
            });
        })?;
        self.read_in_editor(&editor, cx).await?;
        self.draw(&format!("words-document-{language}"), cx).await?;
        self.update(cx, |_, window, cx| {
            editor.update(cx, |editor, cx| editor.create_pending(window, cx));
        })?;
        self.still(cx).await?;
        let imported = shown(&self.editor(cx)?, cx)?;
        ensure(
            imported.id != edited.id && imported.language == language,
            "an import does not take the language",
        )?;
        Ok(vec![plain(&edited)?, plain(&imported)?])
    }

    /// Fills one entry of each kind, by the code that the controls run.
    async fn fill_forms(&self, editor: &Entity<Editor>, cx: &mut AsyncApp) -> Check {
        for kind in FORMS {
            let ids = self.with_section(editor, kind, cx).await?;
            let (section, entry) = ids.ok_or("a section has no new entry")?;
            let levels: &[&str] = match kind {
                SectionKind::Skills => &SKILL_LEVELS,
                SectionKind::Languages => &LANGUAGE_LEVELS,
                SectionKind::Certifications => continue,
                _ => {
                    self.update(cx, |_, window, cx| {
                        editor.update(cx, |editor, cx| {
                            editor.set_present(&section, &entry, true, window, cx);
                        });
                    })?;
                    let end = self.stored(editor, &section, &entry, "endDate", cx)?;
                    ensure(end == "Present", &format!("the end date is {end}"))?;
                    continue;
                }
            };
            let menu = format!("levels-{entry}");
            for (at, level) in levels.iter().enumerate() {
                let (x, y, _) = self.place(&menu, cx)?;
                self.click(x, y, cx).await?;
                let (now_x, now_y, open) = self.place(&menu, cx)?;
                if !open {
                    self.picture("words-no-menu", cx)?;
                    return Err(format!(
                        "a click at {x}, {y} did not open the levels, which are at {now_x}, {now_y}"
                    ));
                }
                self.key("home", cx).await?;
                self.press_all(&vec!["down"; at], cx).await?;
                self.key("enter", cx).await?;
                let chosen = self.stored(editor, &section, &entry, "level", cx)?;
                ensure(
                    chosen == *level,
                    &format!("the level is {chosen}, not {level}"),
                )?;
            }
        }
        self.update(cx, |_, window, cx| {
            editor.update(cx, |editor, cx| {
                // Without a word of the person an import would fill this one.
                editor.change(window, cx, |resume| {
                    resume.header.fields.set_plain("firstName", "Ada");
                });
                editor.change(window, cx, lanjut_core::edit::add_next_link);
                let links = editable_links(&editor.resume().header);
                if let Some(link) = links.first() {
                    editor.pick_platform(&link.id, "other", window, cx);
                    editor.pick_platform(&link.id, "website", window, cx);
                }
                editor.name_section(None, "Talks", window, cx);
            });
        })
    }

    async fn with_section(
        &self,
        editor: &Entity<Editor>,
        kind: SectionKind,
        cx: &mut AsyncApp,
    ) -> Check<Option<(String, String)>> {
        let found = self.update(cx, |_, window, cx| {
            editor.update(cx, |editor, cx| {
                let section = editor.resume().section_of(kind)?.id.clone();
                editor.show_tab(Tab::Content, cx);
                editor.show_part(Some(Part::Section(section.clone())), cx);
                editor.add_entry(&section, window, cx);
                editor.change(window, cx, |resume| {
                    if let Some(section) = resume.section_mut(&section)
                        && matches!(kind, SectionKind::Skills | SectionKind::Languages)
                    {
                        section.show_proficiency = Some(true);
                    }
                });
                let entry = editor.resume().section_of(kind)?.entries.first()?;
                Some((section, entry.id.clone()))
            })
        })?;
        self.draw("words-form", cx).await?;
        Ok(found)
    }

    fn stored(
        &self,
        editor: &Entity<Editor>,
        section: &str,
        entry: &str,
        key: &str,
        cx: &mut AsyncApp,
    ) -> Check<String> {
        self.update(cx, |_, _, cx| {
            let sections = editor.read(cx).resume().sections.iter();
            let mut sections = sections.filter(|other| other.id == section);
            let entries = sections.next().map(|section| &section.entries);
            let entry = entries.and_then(|entries| entries.iter().find(|other| other.id == entry));
            entry.map_or_else(String::new, |entry| entry.fields.plain(key).to_owned())
        })
    }
}
