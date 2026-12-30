//! Typing and pasting in a long text, names and keys of the tabs, and the
//! import of a file and of pasted text.

use lanjut_core::model::empty_rich;
use lanjut_core::registry::SectionKind;
use lanjut_core::rich_edit::RichText;
use lanjut_core::yaml::to_yaml;

use super::*;
use crate::editor::{Input, SaveState};
use crate::rich::RichField;

impl Smoke {
    pub(super) async fn writing(&self, cx: &mut AsyncApp) -> Check {
        self.rename_open(cx).await?;
        self.tab_keys(cx).await?;
        self.long_text(cx).await?;
        self.phone(cx).await?;
        self.imports(cx).await?;
        self.restart(cx).await?;
        self.odd_words(cx).await
    }

    /// A new window on the same folder has the same tabs.
    async fn restart(&self, cx: &mut AsyncApp) -> Check {
        self.update(cx, |workspace, window, cx| {
            let tabs = workspace.read(cx).tabs.clone();
            let store = Store::open(&self.folder).map_err(text)?;
            let again = cx.new(|cx| Workspace::new(store, window, cx));
            let same = tabs.len() > 1 && again.read(cx).tabs == tabs;
            // The new one took the question before a close.
            ensure(same, "the tabs did not come back after a restart")
        })?
    }

    /// Line breaks and odd signs in every field of a file.
    async fn odd_words(&self, cx: &mut AsyncApp) -> Check {
        fn spoil(value: &mut serde_json::Value) {
            match value {
                serde_json::Value::String(words) if words.contains(' ') => {
                    *words = "a\nb\r\n\u{0}\u{2028}é\t👩‍💻\u{301}".into();
                }
                serde_json::Value::Array(items) => items.iter_mut().for_each(spoil),
                serde_json::Value::Object(fields) => fields.values_mut().for_each(spoil),
                _ => {}
            }
        }
        let mut stored = serde_json::to_value(sample("en", "Odd")).map_err(text)?;
        spoil(&mut stored["sections"]);
        for key in ["title", "firstName", "jobTitle", "city", "email", "phone"] {
            let place = if key == "title" {
                &mut stored
            } else {
                &mut stored["header"]
            };
            place[key] = "a\nb \u{0}é".into();
        }
        let resume = lanjut_core::store::parse_resume(&stored.to_string())
            .map_err(|_| "the odd résumé cannot be read")?;
        self.update(cx, |workspace, window, cx| {
            let library = workspace.read(cx).library.clone();
            library.update(cx, |library, cx| library.create(&resume, window, cx));
        })?;
        let editor = self.editor(cx)?;
        self.show_personal(&editor, "odd-personal", cx).await?;
        self.sections(cx).await?;
        self.exports(cx)?;
        self.update(cx, |workspace, window, cx| {
            workspace.update(cx, |workspace, cx| workspace.close(window, cx));
        })?;
        self.draw("odd-library", cx).await
    }

    /// The tab shows the check for 2 seconds after a rename, and then rests.
    async fn rename_open(&self, cx: &mut AsyncApp) -> Check {
        let editor = self.editor(cx)?;
        let id = self.open_id(cx)?;
        self.update(cx, |workspace, window, cx| {
            workspace.update(cx, |workspace, cx| {
                workspace.rename(&id, "Named again", window, cx);
            });
        })?;
        let state = |cx: &mut AsyncApp| {
            self.update(cx, |_, _, cx| match editor.read(cx).state {
                SaveState::Rest => "rest",
                SaveState::Landed => "check",
                SaveState::Waiting => "spinner",
                SaveState::Failed(_) => "failed",
            })
        };
        let wait = |ms| cx.background_executor().timer(Duration::from_millis(ms));
        let (first, second) = (wait(1500), wait(2400));
        first.await;
        ensure(
            state(cx)? == "check",
            "the tab shows no check after a rename",
        )?;
        second.await;
        ensure(state(cx)? == "rest", "the tab does not rest after a rename")
    }

    fn renames(&self, cx: &mut AsyncApp) -> Check<bool> {
        let editor = self.editor(cx)?;
        self.update(cx, |_, _, cx| editor.read(cx).tabs.renaming.is_some())
    }

    async fn write(&self, words: &str, cx: &mut AsyncApp) -> Check {
        for letter in words.chars() {
            let stroke = Keystroke {
                key: letter.to_lowercase().to_string(),
                key_char: Some(letter.to_string()),
                ..Keystroke::default()
            };
            self.update(cx, |_, window, cx| window.dispatch_keystroke(stroke, cx))?;
        }
        self.still(cx).await
    }

    async fn tab_keys(&self, cx: &mut AsyncApp) -> Check {
        let editor = self.editor(cx)?;
        let id = self.open_id(cx)?;
        self.update(cx, |_, window, cx| {
            editor.update(cx, |editor, cx| editor.start_rename(&id, window, cx));
        })?;
        self.still(cx).await?;
        self.write("ab", cx).await?;
        self.key("enter", cx).await?;
        ensure(self.renames(cx)?, "a name of 2 letters closed the field")?;
        self.write("c", cx).await?;
        self.draw("tab-rename", cx).await?;
        self.key("enter", cx).await?;
        let title = self.on_disk(&id)?.map(|resume| resume.title);
        ensure(
            !self.renames(cx)? && title.as_deref() == Some("abc"),
            "the new name of the tab was not saved",
        )?;
        self.update(cx, |_, window, cx| window.clear_notifications(cx))?;
        self.tab_moves(&id, cx).await?;
        self.list_keys(cx).await
    }

    /// Alt+Shift with an arrow moves the tab that has the focus, and F2 names it.
    async fn tab_moves(&self, id: &str, cx: &mut AsyncApp) -> Check {
        let editor = self.editor(cx)?;
        let place = |cx: &mut AsyncApp| {
            self.update(cx, |_, _, cx| {
                let tabs = &editor.read(cx).tabs.open;
                tabs.iter().position(|tab| tab.id == id)
            })
        };
        let at = place(cx)?.ok_or("the open résumé has no tab")?;
        ensure(at > 0, "the tab has no room to move")?;
        // From the field of the name, Shift+Tab goes back to the tab itself.
        self.update(cx, |_, window, cx| {
            editor.update(cx, |editor, cx| editor.start_rename(id, window, cx));
        })?;
        self.still(cx).await?;
        self.key("shift-tab", cx).await?;
        // A hidden window is never active, so the field does not end itself.
        self.update(cx, |_, _, cx| editor.update(cx, Editor::end_rename))?;
        self.still(cx).await?;
        self.key("alt-shift-left", cx).await?;
        ensure(
            place(cx)? == Some(at - 1),
            "Alt+Shift+Left did not move the tab",
        )?;
        self.key("alt-shift-right", cx).await?;
        ensure(
            place(cx)? == Some(at),
            "Alt+Shift+Right did not move the tab",
        )?;
        self.key("f2", cx).await?;
        ensure(self.renames(cx)?, "F2 did not open the name")?;
        self.key("escape", cx).await?;
        ensure(!self.renames(cx)?, "Escape did not close the name")
    }

    /// Enter in the search of the "+" opens the first match.
    async fn list_keys(&self, cx: &mut AsyncApp) -> Check {
        let was = self.open_id(cx)?;
        let editor = self.editor(cx)?;
        self.update(cx, |workspace, window, cx| {
            workspace.update(cx, |workspace, cx| {
                for number in 0..8 {
                    let mut resume = sample("en", &format!("Listed {number}"));
                    resume.profile_id = editor.read(cx).resume().profile_id.clone();
                    workspace.store.save_resume(&resume, None).ok();
                }
                workspace.follow_disk(window, cx);
                workspace.open(&was, window, cx);
            });
        })?;
        self.still(cx).await?;
        self.update(cx, |_, window, cx| {
            editor.update(cx, |editor, cx| editor.show_list(true, window, cx));
        })?;
        self.still(cx).await?;
        self.write("listed 5", cx).await?;
        self.draw("tab-list-search", cx).await?;
        self.key("enter", cx).await?;
        let title = self.update(cx, |_, _, cx| editor.read(cx).resume().title.clone())?;
        ensure(title == "Listed 5", "Enter did not open the first match")?;
        self.update(cx, |workspace, window, cx| {
            workspace.update(cx, |workspace, cx| workspace.open(&was, window, cx));
        })?;
        self.still(cx).await
    }

    async fn summary_field(&self, cx: &mut AsyncApp) -> Check<Entity<RichField>> {
        let editor = self.editor(cx)?;
        self.update(cx, |_, window, cx| {
            editor.update(cx, |editor, cx| {
                let summary = editor.resume().section_of(SectionKind::Summary)?;
                let (section, entry) = (summary.id.clone(), summary.entries.first()?.id.clone());
                editor.change(window, cx, |resume| {
                    let place = (section.as_str(), entry.as_str());
                    lanjut_core::edit::set_rich(resume, place, "body", empty_rich());
                });
                editor.show_tab(Tab::Content, cx);
                editor.part = Some(Part::Section(section));
                Some(())
            })
        })?
        .ok_or("there is no summary")?;
        self.still(cx).await?;
        self.update(cx, |_, window, cx| {
            let field = editor.read(cx).inputs.values().find_map(|(input, _)| {
                if let Input::Rich(field) = input {
                    return Some(field.clone());
                }
                None
            })?;
            field.focus_handle(cx).focus(window, cx);
            Some(field)
        })?
        .ok_or_else(|| "the summary has no field".into())
    }

    async fn long_text(&self, cx: &mut AsyncApp) -> Check {
        let field = self.summary_field(cx).await?;
        let printed = |cx: &mut AsyncApp| {
            self.update(cx, |_, _, cx| {
                lanjut_core::markdown::to_markdown(Some(&field.read(cx).doc(None)))
            })
        };
        self.write("- one", cx).await?;
        ensure(printed(cx)? == "- one", "\"- \" did not start a list")?;
        self.key("enter", cx).await?;
        self.write("**two** on lanjut.org now", cx).await?;
        self.draw("editor-typed", cx).await?;
        let typed = printed(cx)?;
        ensure(
            typed == "- one\n- **two** on [lanjut.org](http://lanjut.org) now",
            &format!("the typing rules gave {typed:?}"),
        )?;

        // Backspace brings back what a rule took.
        let field = self.summary_field(cx).await?;
        self.write("1. ", cx).await?;
        self.key("backspace", cx).await?;
        let words = self.update(cx, |_, _, cx| field.read(cx).text.text().to_owned())?;
        ensure(
            words == "1. ",
            "Backspace did not bring the typed signs back",
        )?;

        let field = self.summary_field(cx).await?;
        let html = "<p>Led <b>four</b></p><ul><li>One<ul><li>Two</li></ul></li></ul>";
        self.update(cx, |_, window, cx| {
            field.update(cx, |field, cx| {
                field.paste_text(RichText::from_html(html), "", window, cx);
            });
        })?;
        self.draw("editor-pasted", cx).await?;
        let editor = self.editor(cx)?;
        let kept = self.update(cx, |_, _, cx| {
            let summary = editor.read(cx).resume().section_of(SectionKind::Summary);
            let doc = summary.and_then(|section| section.entries.first()?.fields.rich("body"));
            doc.is_some_and(|doc| {
                doc.pointer("/content/0/content/1/marks/0/type") == Some(&"bold".into())
                    && doc.pointer("/content/1/content/0/content/1/type")
                        == Some(&"bulletList".into())
            })
        })?;
        ensure(kept, "a paste lost its bold or its lists")
    }

    async fn phone(&self, cx: &mut AsyncApp) -> Check {
        let editor = self.editor(cx)?;
        self.show_personal(&editor, "editor-phone", cx).await?;
        let shown = self.update(cx, |_, window, cx| {
            let field = Field::Header("phone");
            let input = editor.update(cx, |editor, cx| editor.line(field, "", window, cx));
            input.update(cx, |input, cx| {
                input.set_value("", window, cx);
                input.focus(window, cx);
            });
            input
        })?;
        self.write("62 812-ab", cx).await?;
        let (shown, stored) = self.update(cx, |_, _, cx| {
            let stored = editor.read(cx).resume().header.fields.plain("phone");
            (shown.read(cx).value().to_string(), stored.to_owned())
        })?;
        ensure(
            shown == "+62812" && stored == "+62812",
            &format!("the phone field shows {shown:?} and holds {stored:?}"),
        )
    }

    async fn imports(&self, cx: &mut AsyncApp) -> Check {
        let editor = self.editor(cx)?;
        let mut other = sample("en", "In the file");
        other.header.fields.set_plain("firstName", "Imported");
        let path = self.folder.join("Ada 2026.yaml");
        std::fs::write(&path, to_yaml(&other)).map_err(text)?;
        let wrong = self.folder.join("notes.txt");
        std::fs::write(&wrong, "words").map_err(text)?;
        self.update(cx, |_, window, cx| {
            editor.update(cx, |editor, cx| {
                editor.show_tab(Tab::Document, cx);
                editor.import_path(&wrong, window, cx);
            });
        })?;
        self.draw("editor-import-wrong", cx).await?;
        self.update(cx, |_, window, cx| {
            editor.update(cx, |editor, cx| editor.import_path(&path, window, cx));
        })?;
        self.draw("editor-import-read", cx).await?;

        let title = self.update(cx, |_, _, cx| editor.read(cx).resume().title.clone())?;
        let input = self.update(cx, |_, window, cx| {
            editor.update(cx, |editor, cx| editor.ask_paste(window, cx))
        })?;
        for (name, words) in [
            ("paste-syntax", "{ \"a\": "),
            ("paste-schema", "a: 1\n"),
            ("paste-ready", &to_yaml(&other)),
        ] {
            self.update(cx, |_, window, cx| {
                input.update(cx, |input, cx| {
                    input.replace_all(words.to_string(), window, cx);
                });
            })?;
            self.draw(name, cx).await?;
        }
        ensure(self.asks(cx)?, "the paste dialog closed")?;
        // The first button after the text: replace.
        self.update(cx, |_, window, cx| {
            input.focus_handle(cx).focus(window, cx);
            window.focus_next(cx);
        })?;
        self.key("enter", cx).await?;
        self.still(cx).await?;
        let (name, after) = self.update(cx, |_, _, cx| {
            let resume = editor.read(cx).resume();
            let name = resume.header.fields.plain("firstName").to_owned();
            (name, resume.title.clone())
        })?;
        ensure(
            !self.asks(cx)? && name == "Imported" && after == title,
            "the pasted résumé did not replace the words only",
        )
    }
}
