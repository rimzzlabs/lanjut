//! The import of a file and of pasted text: what the busy state shows, where
//! the text goes, and what found no place.

use gpui_component::{ActiveTheme as _, input::TextareaState};
use lanjut_core::feedback::{Area, Kind};
use lanjut_core::yaml::to_yaml;

use super::*;
use crate::create::CreateEvent;
use crate::editor::EditorEvent;

const LINKS: [&str; 7] = [
    "https://one.example/a",
    "https://two.example/b",
    "https://three.example/c",
    "https://four.example/d",
    "https://five.example/e",
    "https://six.example/f",
    "https://seven.example/g",
];

/// A PDF with one line of text for each line.
fn pdf_of(lines: &[&str]) -> Vec<u8> {
    let shown: String = lines
        .iter()
        .map(|line| format!("({line}) Tj 0 -16 Td\n"))
        .collect();
    let stream = format!("BT /F1 11 Tf 72 740 Td\n{shown}ET");
    let objects = [
        "<< /Type /Catalog /Pages 2 0 R >>".to_owned(),
        "<< /Type /Pages /Count 1 /Kids [3 0 R] >>".to_owned(),
        "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Contents 4 0 R \
         /Resources << /Font << /F1 5 0 R >> >> >>"
            .to_owned(),
        format!(
            "<< /Length {} >>\nstream\n{stream}\nendstream",
            stream.len()
        ),
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>".to_owned(),
    ];
    let (mut file, mut places) = ("%PDF-1.4\n".to_owned(), String::new());
    for (index, object) in objects.iter().enumerate() {
        places.push_str(&format!("{:010} 00000 n \n", file.len()));
        file.push_str(&format!("{} 0 obj\n{object}\nendobj\n", index + 1));
    }
    let start = file.len();
    let count = objects.len() + 1;
    file.push_str(&format!(
        "xref\n0 {count}\n0000000000 65535 f \n{places}trailer\n<< /Size {count} /Root 1 0 R >>\nstartxref\n{start}\n%%EOF"
    ));
    file.into_bytes()
}

impl Smoke {
    /// The smallest window: the body of a dialog scrolls, and its title and
    /// its buttons stay.
    async fn short_window(&self, name: &str, cx: &mut AsyncApp) -> Check {
        self.resize_both(900, 600, cx).await?;
        self.draw(name, cx).await?;
        self.resize(WIDTH, cx).await
    }

    pub(super) async fn imports(&self, cx: &mut AsyncApp) -> Check {
        self.text_files(cx).await?;
        let mut lines = vec!["Ada Lovelace", "Engineer", "ada@example.org"];
        lines.extend(LINKS);
        lines.extend(["Summary", "I write programs for engines."]);
        let path = self.folder.join("Ada King.pdf");
        std::fs::write(&path, pdf_of(&lines)).map_err(text)?;
        self.pdf_in_editor(&path, cx).await?;
        self.pdf_in_sheet(&path, cx).await
    }

    /// Waits until the Document tab has read its file.
    pub(super) async fn read_in_editor(&self, editor: &Entity<Editor>, cx: &mut AsyncApp) -> Check {
        for _ in 0..400 {
            if !self.update(cx, |_, _, cx| editor.read(cx).is_reading())? {
                return Ok(());
            }
            cx.background_executor()
                .timer(Duration::from_millis(20))
                .await;
        }
        Err("a file was never read".into())
    }

    fn left(&self, cx: &mut AsyncApp) -> Check<Vec<String>> {
        let editor = self.editor(cx)?;
        self.update(cx, |_, _, cx| {
            editor.update(cx, |editor, _| editor.leftovers().to_vec())
        })
    }

    async fn pdf_in_editor(&self, path: &Path, cx: &mut AsyncApp) -> Check {
        let editor = self.editor(cx)?;
        self.act(cx, |editor, _, cx| editor.show_tab(Tab::Document, cx))?;
        self.resize_both(WIDTH, 1300, cx).await?;
        self.still(cx).await?;
        let before = self.update(cx, |_, window, cx| {
            editor.update(cx, |editor, cx| {
                editor.import_path(path, window, cx);
            });
            editor.read(cx).resume().clone()
        })?;
        ensure(
            self.update(cx, |_, _, cx| editor.read(cx).is_reading())?,
            "a PDF is read on the window's thread",
        )?;
        self.film("import-reads", 10, cx).await?;
        self.draw("editor-import-busy", cx).await?;
        self.read_in_editor(&editor, cx).await?;
        self.film("import-ready", 22, cx).await?;
        self.draw("editor-import-pdf", cx).await?;
        self.resize_both(WIDTH, HEIGHT, cx).await?;
        ensure(
            self.update(cx, |_, _, cx| *editor.read(cx).resume() == before)?,
            "a PDF changed the résumé before the person chose",
        )?;
        self.update(cx, |_, window, cx| {
            editor.update(cx, |editor, cx| editor.replace_pending(window, cx));
        })?;
        let (name, title) = self.update(cx, |_, _, cx| {
            let resume = editor.read(cx).resume();
            let name = resume.header.fields.plain("firstName").to_owned();
            (name, resume.title.clone())
        })?;
        ensure(
            name == "Ada" && title == before.title,
            "a PDF did not replace the words only",
        )?;
        let left = self.left(cx)?;
        ensure(
            left == LINKS[5..],
            &format!("the links with no place are {left:?}"),
        )?;
        self.draw("editor-leftovers", cx).await?;
        self.update(cx, |_, window, cx| {
            editor.update(cx, |editor, cx| editor.undo(window, cx));
        })?;
        ensure(
            self.update(cx, |_, _, cx| {
                editor.read(cx).resume().header == before.header
            })?,
            "Undo did not bring the words back",
        )?;
        self.update(cx, |_, window, cx| {
            editor.update(cx, |editor, cx| editor.show_leftovers(window, cx));
        })?;
        self.still(cx).await?;
        self.draw("dialog-leftovers", cx).await?;
        self.short_window("dialog-leftovers-short", cx).await?;
        self.update(cx, |_, window, cx| window.close_dialog(cx))?;
        self.still(cx).await?;

        // They wait on the disk, for this résumé only.
        let id = self.open_id(cx)?;
        let store = Store::open(&self.folder).map_err(text)?;
        ensure(store.leftovers(&id) == left, "the leftovers were not kept")?;
        self.update(cx, |_, window, cx| {
            editor.update(cx, |editor, cx| editor.dismiss_leftovers(window, cx));
        })?;
        ensure(
            self.left(cx)?.is_empty() && store.leftovers(&id).is_empty(),
            "the leftovers did not go",
        )?;

        // Another résumé that opens meanwhile does not get the file.
        self.update(cx, |_, window, cx| {
            editor.update(cx, |editor, cx| editor.import_path(path, window, cx));
        })?;
        let other = self.other_tab(&id, cx)?;
        self.go_to(&other, cx)?;
        let stored = self.on_disk(&other)?.ok_or("the résumé is not on disk")?;
        cx.background_executor().timer(Duration::from_secs(2)).await;
        ensure(
            self.update(cx, |_, _, cx| {
                let editor = editor.read(cx);
                !editor.is_reading() && editor.resume().header == stored.header
            })? && self.on_disk(&other)?.as_ref() == Some(&stored),
            "a file went to the résumé that opened while it was read",
        )
    }

    pub(super) fn create_sheet(
        &self,
        cx: &mut AsyncApp,
    ) -> Check<Entity<crate::create::CreateSheet>> {
        self.update(cx, |workspace, _, cx| match &workspace.read(cx).sheet {
            Some(Sheet::Create(sheet)) => Some(sheet.clone()),
            _ => None,
        })?
        .ok_or_else(|| "the create sheet did not open".into())
    }

    /// The second step of the create sheet before a file is there.
    async fn content_steps(&self, cx: &mut AsyncApp) -> Check {
        for (start, name) in [
            (Start::Sample, "sheet-content"),
            (Start::Import, "sheet-content-import"),
        ] {
            self.overlay(name, cx, |workspace, window, cx| {
                workspace.create(start, None, None, window, cx);
            })
            .await?;
            let sheet = self.create_sheet(cx)?;
            self.update(cx, |_, window, cx| {
                crate::toast::check::clear(window, cx);
                sheet.update(cx, |sheet, cx| sheet.go(true, cx));
            })?;
            self.draw_both(name, cx).await?;
            self.shut(cx)?;
        }
        Ok(())
    }

    async fn pdf_in_sheet(&self, path: &Path, cx: &mut AsyncApp) -> Check {
        let count = |cx: &mut AsyncApp| {
            self.update(cx, |workspace, _, cx| {
                workspace.read(cx).library.read(cx).resumes().len()
            })
        };
        self.content_steps(cx).await?;
        let before = count(cx)?;
        let wrong = self.folder.join("broken.pdf");
        std::fs::write(&wrong, "no pdf").map_err(text)?;
        // A sheet that closes while it reads makes nothing.
        for closes in [true, false] {
            self.overlay("sheet-import", cx, |workspace, window, cx| {
                workspace.create(Start::Import, None, None, window, cx);
            })
            .await?;
            let sheet = self.create_sheet(cx)?;
            self.update(cx, |_, _, cx| {
                sheet.update(cx, |sheet, cx| {
                    sheet.go(true, cx);
                    sheet.read(if closes { path } else { &wrong }, cx);
                });
            })?;
            if closes {
                self.shut(cx)?;
                drop(sheet);
                self.still(cx).await?;
                ensure(count(cx)? == before, "a closed sheet made a résumé")?;
                continue;
            }
            self.draw_both("sheet-import-wrong", cx).await?;
            let made = self.update(cx, |_, _, cx| sheet.read(cx).resume().is_some())?;
            ensure(!made, "a broken PDF gave a résumé")?;
            self.update(cx, |_, _, cx| {
                sheet.update(cx, |sheet, cx| sheet.read(path, cx));
            })?;
            self.draw_both("sheet-import-read", cx).await?;
            self.update(cx, |_, _, cx| {
                sheet.update(cx, |sheet, cx| sheet.submit(cx));
            })?;
            self.still(cx).await?;
        }
        let editor = self.editor(cx)?;
        let (title, name) = self.update(cx, |_, _, cx| {
            let resume = editor.read(cx).resume();
            let name = resume.header.fields.plain("lastName").to_owned();
            (resume.title.clone(), name)
        })?;
        ensure(
            title == "Ada King" && name == "Lovelace" && self.left(cx)?.len() == 2,
            "a new résumé of a PDF misses its name or its leftovers",
        )?;

        // The note leads to a report about the import, from both places.
        self.update(cx, |_, _, cx| {
            editor.update(cx, |_, cx| cx.emit(EditorEvent::ReportImport));
        })?;
        self.draw("feedback-import", cx).await?;
        self.about_import(cx)?;
        self.key("escape", cx).await?;
        self.overlay("sheet-import", cx, |workspace, window, cx| {
            workspace.close(window, cx);
            workspace.create(Start::Import, None, None, window, cx);
        })
        .await?;
        let sheet = self.create_sheet(cx)?;
        self.update(cx, |_, _, cx| {
            sheet.update(cx, |_, cx| cx.emit(CreateEvent::ReportImport));
        })?;
        self.still(cx).await?;
        self.about_import(cx)?;
        self.draw_both("feedback-over", cx).await?;
        // Escape closes the report only, and the sheet under it stays.
        self.key("escape", cx).await?;
        self.settled(cx).await?;
        let open = self.update(cx, |workspace, _, cx| {
            workspace.read(cx).feedback_sheet.open
        })?;
        ensure(!open, "Escape did not close the report")?;
        ensure(
            self.create_sheet(cx)? == sheet,
            "the create sheet did not stay under the report",
        )?;
        self.key("escape", cx).await?;
        ensure(
            self.create_sheet(cx).is_err(),
            "the create sheet did not get the keyboard back",
        )
    }

    fn about_import(&self, cx: &mut AsyncApp) -> Check {
        self.update(cx, |workspace, _, cx| {
            let workspace = workspace.read(cx);
            let view = workspace.feedback.as_ref().map(|view| view.read(cx));
            let right = workspace.feedback_sheet.open
                && view.is_some_and(|view| {
                    view.form.kind == Kind::Bug
                        && view.form.area == Area::Import
                        && view.step == crate::feedback::Step::Details
                });
            ensure(right, "the note did not open a report about the import")
        })?
    }

    async fn text_files(&self, cx: &mut AsyncApp) -> Check {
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
        self.read_in_editor(&editor, cx).await?;
        self.draw("editor-import-wrong", cx).await?;
        self.update(cx, |_, window, cx| {
            editor.update(cx, |editor, cx| editor.import_path(&path, window, cx));
        })?;
        self.read_in_editor(&editor, cx).await?;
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
            self.draw_both(name, cx).await?;
            self.paste_colors(name, &input, cx)?;
            if name == "paste-schema" {
                self.short_window("paste-short", cx).await?;
            }
        }
        ensure(self.asks(cx)?, "the paste dialog closed")?;
        self.paste_fast(&input, &to_yaml(&other), cx).await?;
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

    /// The text has its syntax colors, in the theme that shows.
    fn paste_colors(&self, name: &str, input: &Entity<TextareaState>, cx: &mut AsyncApp) -> Check {
        self.update(cx, |_, _, cx| {
            let input = input.read(cx);
            let words = input.value();
            let first = input.decorations().first();
            let (range, color) = first
                .map(|first| (first.range.clone(), first.style.color))
                .ok_or(format!("{name}: no colors"))?;
            let quiet = Some(cx.theme().muted_foreground);
            // A brace opens JSON, and a key opens YAML.
            let fits = if words.starts_with('{') {
                range == (0..1) && color == quiet
            } else {
                words[range.end..].starts_with(':') && color != quiet
            };
            ensure(fits, &format!("{name}: the wrong color at {range:?}"))
        })?
    }

    /// Keys that come faster than the text is read: the last one counts, and
    /// the import takes what the field holds.
    async fn paste_fast(
        &self,
        input: &Entity<TextareaState>,
        words: &str,
        cx: &mut AsyncApp,
    ) -> Check {
        self.update(cx, |_, window, cx| {
            input.update(cx, |input, cx| {
                for part in ["{", "a: 1", words, &format!("{words}\nx: [")] {
                    input.replace_all(part.to_owned(), window, cx);
                }
                input.replace_all(words.to_owned(), window, cx);
            });
        })?;
        self.still(cx).await?;
        self.paste_colors("paste-fast", input, cx)
    }
}
