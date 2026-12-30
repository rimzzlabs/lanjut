//! The keyboard in the forms: the date menu, the rows that move, and what the
//! panel scrolls to.

use gpui::KeyDownEvent;
use lanjut_core::readiness::Target;
use lanjut_core::registry::SectionKind;
use lanjut_core::session::Session;

use super::*;
use crate::edit_lock::Hold;
use crate::editor::drag::SECTIONS;

fn press(key: &'static str) -> gpui::Result<KeyDownEvent> {
    Ok(KeyDownEvent {
        keystroke: Keystroke::parse(key)?,
        is_held: false,
        prefer_character_input: false,
    })
}

impl Smoke {
    pub(super) async fn forms(&self, cx: &mut AsyncApp) -> Check {
        self.open_sample(cx).await?;
        let editor = self.editor(cx)?;
        self.date_keys(&editor, cx).await?;
        self.grip_keys(&editor, cx).await?;
        self.check_target(&editor, cx).await
    }

    /// The ids of the entries, and the first date of the entry `id`.
    fn entries(
        &self,
        editor: &Entity<Editor>,
        kind: SectionKind,
        cx: &mut AsyncApp,
    ) -> Check<Vec<(String, String)>> {
        self.update(cx, |_, _, cx| {
            let section = editor.read(cx).resume().section_of(kind);
            section.map_or_else(Vec::new, |section| {
                let entries = section.entries.iter();
                let read = entries.map(|entry| {
                    let date = entry.fields.plain("endDate").to_owned();
                    (entry.id.clone(), date)
                });
                read.collect()
            })
        })
    }

    async fn date_keys(&self, editor: &Entity<Editor>, cx: &mut AsyncApp) -> Check {
        let kind = SectionKind::Experience;
        let section = self.update(cx, |_, _, cx| {
            let section = editor.read(cx).resume().section_of(kind);
            section.map(|section| section.id.clone())
        })?;
        let section = section.ok_or("the sample has no experience")?;
        let before = self.entries(editor, kind, cx)?;
        let last = before.last().ok_or("the sample has no job")?.0.clone();
        ensure(before.len() > 1, "the sample has one job only")?;
        self.with_editor(editor, "dates-open", cx, |editor, window, cx| {
            editor.show_part(Some(Part::Section(section.clone())), cx);
            editor.show_dates(Some((last.clone(), true)), &section, window, cx);
        })
        .await?;
        // Nothing chosen moves nothing and writes nothing, also when all have
        // the same dates.
        let was = self.update(cx, |_, _, cx| editor.read(cx).resume().clone())?;
        self.with_editor(editor, "dates-same", cx, |editor, window, cx| {
            editor.show_dates(None, &section, window, cx);
            editor.change(window, cx, |resume| {
                for (id, _) in &before {
                    lanjut_core::edit::set_plain(resume, (&section, id), "startDate", "");
                    lanjut_core::edit::set_plain(resume, (&section, id), "endDate", "Jan 2021");
                }
            });
            editor.show_dates(Some((last.clone(), true)), &section, window, cx);
        })
        .await?;
        let same = self.update(cx, |_, _, cx| editor.read(cx).resume().clone())?;
        self.key("down", cx).await?;
        self.key("escape", cx).await?;
        self.update(cx, |_, window, cx| {
            editor.update(cx, |editor, cx| {
                let kept = *editor.resume() == same;
                editor.undo(window, cx);
                let back = editor.resume().sections == was.sections;
                editor.show_dates(Some((last.clone(), true)), &section, window, cx);
                ensure(kept, "a date menu closed with no choice and moved an entry")?;
                ensure(back, "a date menu closed with no choice made an undo step")
            })
        })??;
        self.still(cx).await?;
        // The last month, then the newest year after it.
        for key in ["home", "up", "home"] {
            self.key(key, cx).await?;
        }
        for _ in 0..11 {
            self.key("down", cx).await?;
        }
        self.key("enter", cx).await?;
        self.key("down", cx).await?;
        self.key("enter", cx).await?;
        self.draw("dates-keys", cx).await?;
        let shown = self.update(cx, |_, _, cx| editor.read(cx).shown_dates())?;
        let shown = shown.ok_or("Enter closed the date menu")?;
        let ids: Vec<_> = before.iter().map(|(id, _)| id.clone()).collect();
        ensure(shown == ids, "an entry moved while its date menu was open")?;
        self.key("escape", cx).await?;
        self.draw("dates-moved", cx).await?;
        let after = self.entries(editor, kind, cx)?;
        let (_, date) = after
            .iter()
            .find(|(id, _)| *id == last)
            .ok_or("the entry is gone")?;
        ensure(
            date.starts_with("Dec 20"),
            "the arrows and Enter did not pick a month and a year",
        )?;
        ensure(
            self.update(cx, |_, _, cx| editor.read(cx).shown_dates().is_none())?,
            "Escape did not close the date menu",
        )?;
        let at = after.iter().position(|(id, _)| *id == last);
        ensure(
            at.is_some_and(|at| at + 1 < after.len()),
            "the entry did not go to its place by date",
        )
    }

    pub(super) fn grip(
        &self,
        editor: &Entity<Editor>,
        row: (&str, &str),
        key: &'static str,
        cx: &mut AsyncApp,
    ) -> Check {
        let event = press(key).map_err(text)?;
        self.update(cx, |_, window, cx| {
            editor.update(cx, |editor, cx| {
                editor.on_grip_key(row.0, row.1, &event, window, cx);
            });
        })
    }

    async fn grip_keys(&self, editor: &Entity<Editor>, cx: &mut AsyncApp) -> Check {
        let skills = self.update(cx, |_, _, cx| {
            let section = editor.read(cx).resume().section_of(SectionKind::Skills);
            section.map(|section| section.id.clone())
        })?;
        let skills = skills.ok_or("the sample has no skills")?;
        self.with_editor(editor, "grips", cx, |editor, _, cx| {
            editor.show_part(Some(Part::Section(skills.clone())), cx);
        })
        .await?;
        let order = |cx: &mut AsyncApp| -> Check<Vec<String>> {
            let entries = self.entries(editor, SectionKind::Skills, cx)?;
            Ok(entries.into_iter().map(|(id, _)| id).collect())
        };
        let before = order(cx)?;
        let row = (skills.as_str(), before[0].as_str());
        for key in ["space", "down", "down"] {
            self.grip(editor, row, key, cx)?;
        }
        self.draw("grips-carried", cx).await?;
        ensure(order(cx)? == before, "a row that is held moved already")?;
        self.grip(editor, row, "escape", cx)?;
        self.grip(editor, row, "down", cx)?;
        ensure(order(cx)? == before, "Escape did not bring the row back")?;
        for key in ["space", "down", "down", "up", "space"] {
            self.grip(editor, row, key, cx)?;
        }
        let after = order(cx)?;
        ensure(
            after[1] == before[0] && after[0] == before[1],
            "the arrows did not move a row by one place",
        )?;
        // A held row does not stay held in a frozen editor or another résumé.
        self.grip(editor, row, "space", cx)?;
        self.update(cx, |_, window, cx| {
            editor.update(cx, |editor, cx| {
                let held = editor.holds_a_row();
                editor.set_hold(Hold::Frozen, window, cx);
                let frozen = editor.holds_a_row();
                editor.set_hold(Hold::None, window, cx);
                editor.on_grip_key(row.0, row.1, &press("space").map_err(text)?, window, cx);
                let again = editor.holds_a_row();
                let other = sample("fr", "Other");
                let before = editor.open(Session::stored(other), cx);
                let opened = editor.holds_a_row();
                editor.open(before, cx);
                ensure(held && again, "the space bar did not pick a row up")?;
                ensure(!frozen, "a row stayed held in a frozen editor")?;
                ensure(!opened, "a row stayed held in another résumé")
            })
        })??;
        ensure(order(cx)? == after, "a row that was let go moved")?;
        let titles = |cx: &mut AsyncApp| {
            self.update(cx, |_, _, cx| {
                let sections = editor.read(cx).resume().sections.iter();
                sections
                    .map(|section| section.id.clone())
                    .collect::<Vec<_>>()
            })
        };
        let before = titles(cx)?;
        for key in ["space", "up", "up", "up", "up", "up", "up", "up", "space"] {
            self.grip(editor, (SECTIONS, &skills), key, cx)?;
        }
        let after = titles(cx)?;
        ensure(
            after[0] == before[0] && after[1] == skills,
            "a section went over the summary, or did not move",
        )
    }

    /// "Show your full addresses" goes to the labels, and not only to the tab.
    async fn check_target(&self, editor: &Entity<Editor>, cx: &mut AsyncApp) -> Check {
        self.with_editor(editor, "check-labels", cx, |editor, _, cx| {
            editor.jump(Target::Styling, cx);
        })
        .await?;
        self.still(cx).await?;
        self.draw("check-labels-there", cx).await?;
        let (tab, offset) = self.update(cx, |_, _, cx| {
            let editor = editor.read(cx);
            (editor.tab, editor.scrolled())
        })?;
        ensure(tab == Tab::Styling, "the check did not open its tab")?;
        ensure(
            offset > px(200.0),
            "the check did not scroll to the contact labels",
        )
    }
}
