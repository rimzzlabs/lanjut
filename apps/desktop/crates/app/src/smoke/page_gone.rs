//! Texts that leave the page, and lists that close with no choice. Nothing
//! after that may reach another text of the résumé.

use lanjut_core::edit;
use lanjut_core::model::Entry;
use lanjut_core::page_text::{Address, write_line};
use lanjut_core::registry::SectionKind;

use super::*;

/// Keys that open, write, or remove something where a text has the focus.
const KEYS: [&str; 6] = ["enter", "space", "backspace", "delete", "ctrl-k", "ctrl-a"];

impl Smoke {
    pub(super) async fn page_gone(&self, cx: &mut AsyncApp) -> Check {
        self.settled(cx).await?;
        self.page_emptied(cx).await?;
        self.page_skill_gone(cx).await?;
        self.page_equal_dates(cx).await?;
        self.page_kept_place(cx).await
    }

    /// No key changes the résumé or opens a text now. The first letter comes
    /// before the pages are drawn again.
    async fn nothing_takes(&self, what: &str, cx: &mut AsyncApp) -> Check {
        let before = self.now(cx)?;
        self.type_fast("ab", cx)?;
        self.settled(cx).await?;
        self.type_fast("c", cx)?;
        for key in KEYS {
            self.key(key, cx).await?;
            ensure(
                self.field(cx)?.is_none()
                    && !self.act(cx, |editor, _, _| editor.has_open_value())?,
                &format!("{key} opened another text after {what} left the page"),
            )?;
        }
        self.type_fast("d", cx)?;
        self.settled(cx).await?;
        ensure(
            self.now(cx)? == before,
            &format!("a letter went into another text after {what} left the page"),
        )
    }

    async fn page_emptied(&self, cx: &mut AsyncApp) -> Check {
        let mut all = vec![Address::Header("phone"), Address::Header("email")];
        for (kind, key) in [
            (SectionKind::Experience, "company"),
            (SectionKind::Experience, "location"),
            (SectionKind::Experience, "companyContext"),
            (SectionKind::Education, "institution"),
        ] {
            all.push(self.entry(kind, key, cx)?);
        }
        for address in all {
            let before = self.now(cx)?;
            self.show_on_page(&address, cx).await?;
            if matches!(address, Address::Header(_)) {
                self.open_page_value(&address, cx).await?;
            } else {
                self.click_text(&address, 0, cx).await?;
            }
            self.key("ctrl-a", cx).await?;
            self.key("backspace", cx).await?;
            ensure(
                self.line_value(&address, cx)?.is_empty(),
                &format!("{address:?} did not empty"),
            )?;
            self.key_now("escape", cx)?;
            self.nothing_takes(&format!("{address:?}"), cx).await?;
            // An arrow finds the way back, and then a letter counts again.
            self.key("down", cx).await?;
            self.key("ctrl-z", cx).await?;
            self.settled(cx).await?;
            ensure(
                self.now(cx)?.header == before.header && self.now(cx)?.sections == before.sections,
                &format!("one undo did not bring {address:?} back"),
            )?;
        }
        Ok(())
    }

    /// A skill that an undo or the side panel removes.
    async fn page_skill_gone(&self, cx: &mut AsyncApp) -> Check {
        for by_undo in [true, false] {
            let skill = self.act(cx, |editor, window, cx| {
                let mut skill = None;
                editor.change(window, cx, |resume| {
                    let skills = resume
                        .sections
                        .iter()
                        .find(|section| section.kind() == Some(SectionKind::Skills));
                    let Some(section) = skills.map(|section| section.id.clone()) else {
                        return;
                    };
                    let Some(entry) = edit::add_entry(resume, &section) else {
                        return;
                    };
                    let address = Address::Entry {
                        section: section.clone(),
                        entry: entry.clone(),
                        key: "name",
                    };
                    write_line(resume, &address, "Juggling");
                    skill = Some((section, entry, address));
                });
                skill
            })?;
            let (section, entry, address) = skill.ok_or("no skill was added")?;
            self.settled(cx).await?;
            self.show_on_page(&address, cx).await?;
            self.click_text(&address, 0, cx).await?;
            self.key("escape", cx).await?;
            if by_undo {
                self.key_now("ctrl-z", cx)?;
            } else {
                self.act(cx, |editor, window, cx| {
                    editor.change(window, cx, |resume| {
                        edit::remove_entry(resume, &section, &entry);
                    });
                })?;
            }
            ensure(
                lanjut_core::page_text::read_line(&self.now(cx)?, &address).is_none(),
                "the skill did not go",
            )?;
            self.nothing_takes("a skill", cx).await?;
        }
        Ok(())
    }

    /// A date list that closes with no choice changes nothing, also not the
    /// order of entries with equal dates.
    async fn page_equal_dates(&self, cx: &mut AsyncApp) -> Check {
        self.act(cx, |editor, window, cx| {
            editor.change(window, cx, |resume| {
                let section = resume
                    .sections
                    .iter_mut()
                    .find(|section| section.kind() == Some(SectionKind::Experience));
                let Some(section) = section else {
                    return;
                };
                let Some(first) = section.entries.first().cloned() else {
                    return;
                };
                let twin = |start: &str, end: &str| {
                    let mut entry = first.clone();
                    entry.id = Entry::empty(section.entry_fields()).id;
                    entry.fields.set_plain("startDate", start);
                    entry.fields.set_plain("endDate", end);
                    entry
                };
                section.entries = vec![
                    twin("Jan 2020", "Feb 2021"),
                    twin("Jan 2020", "Feb 2021"),
                    twin("", ""),
                    twin("", ""),
                ];
            });
        })?;
        self.settled(cx).await?;
        let before = self.now(cx)?;
        let experience = before
            .sections
            .iter()
            .find(|section| section.kind() == Some(SectionKind::Experience))
            .ok_or("no experience")?;
        for entry in &experience.entries {
            // One control adds the first date of an entry that has none.
            let has_dates = !entry.fields.plain("startDate").is_empty();
            let keys: &[&'static str] = if has_dates {
                &["startDate", "endDate"]
            } else {
                &["startDate"]
            };
            for key in keys.iter().copied() {
                let date = Address::Entry {
                    section: experience.id.clone(),
                    entry: entry.id.clone(),
                    key,
                };
                self.show_on_page(&date, cx).await?;
                let opened = self.act(cx, |editor, window, cx| {
                    let texts = editor.preview().read(cx).drawn().texts.clone();
                    let text = texts.iter().find(|text| text.address == date);
                    let text = text.filter(|text| editor.is_offered(text));
                    let steps = editor.undo_steps();
                    if let Some(text) = text {
                        editor.open_value(text, true, window, cx);
                    }
                    let opened = editor.shows_value(&date);
                    editor.close_value(window, cx);
                    (opened, steps == editor.undo_steps())
                })?;
                ensure(
                    opened == (true, true) && self.now(cx)? == before,
                    &format!("a date that closed with no choice changed the résumé: {opened:?}"),
                )?;
            }
        }
        Ok(())
    }

    /// The place of an emptied entry goes once the entry has a text again.
    async fn page_kept_place(&self, cx: &mut AsyncApp) -> Check {
        // The page first follows the focus of the date that closed last.
        self.settled(cx).await?;
        let name = self.entry(SectionKind::Languages, "name", cx)?;
        self.show_on_page(&name, cx).await?;
        self.click_text(&name, 0, cx).await?;
        self.key("ctrl-a", cx).await?;
        self.key("backspace", cx).await?;
        self.key("escape", cx).await?;
        self.settled(cx).await?;
        ensure(
            self.act(cx, |editor, _, _| editor.kept_places())? == 1,
            "an emptied language has no place",
        )?;
        self.key("ctrl-z", cx).await?;
        self.settled(cx).await?;
        ensure(
            self.act(cx, |editor, _, _| editor.kept_places())? == 0,
            "a language with a name still has the place of an empty one",
        )
    }
}
