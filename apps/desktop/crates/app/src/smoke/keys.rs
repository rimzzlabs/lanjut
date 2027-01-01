//! Every kind of menu with the keyboard alone. The keys are events of this
//! window, and go to what has the focus, as those of a person do.

use lanjut_core::application::Stage;
use lanjut_core::fonts::CATALOG;
use lanjut_core::labels::SKILL_LEVELS;
use lanjut_core::model::Resume;
use lanjut_core::presets::{Field, of_field};
use lanjut_core::registry::SectionKind;
use lanjut_core::sections::Order;

use super::speed::{at, moved};
use super::*;
use crate::popup::Places;

impl Smoke {
    pub(super) async fn keys(&self, cx: &mut AsyncApp) -> Check {
        self.update(cx, |_, _, cx| cx.set_global(Places::default()))?;
        self.library_keys(cx).await?;
        self.shell_keys(cx).await?;
        self.field_keys(cx).await?;
        self.open_sample(cx).await?;
        self.bar_keys(cx).await?;
        self.select_keys(cx).await?;
        self.tab_menu_keys(cx).await
    }

    pub(super) fn place(&self, id: &str, cx: &mut AsyncApp) -> Check<(f32, f32, bool)> {
        let found = self.update(cx, |_, _, cx| {
            let places = &cx.global::<Places>().0;
            let found = places.iter().find(|(key, _)| key.starts_with(id));
            found.map(|(_, (bounds, open))| {
                let middle = bounds.center();
                (middle.x.into(), super::speed::down(middle), *open)
            })
        })?;
        found.ok_or_else(|| format!("{id} is not in the window"))
    }

    pub(super) fn is_open(&self, id: &str, cx: &mut AsyncApp) -> Check<bool> {
        Ok(self.place(id, cx)?.2)
    }

    /// Opens a menu with Enter on its button. The button has the focus because
    /// the menu gave it back.
    pub(super) async fn open_by_key(&self, id: &str, cx: &mut AsyncApp) -> Check {
        self.still(cx).await?;
        let (x, y, _) = self.place(id, cx)?;
        self.click(x, y, cx).await?;
        self.picture("menu-by-key", cx)?;
        if !self.is_open(id, cx)? {
            return Err(format!("a click at {x}, {y} did not open {id}"));
        }
        self.key("escape", cx).await?;
        ensure(!self.is_open(id, cx)?, "Escape did not close").map_err(|e| e + " " + id)?;
        self.key("enter", cx).await?;
        ensure(
            self.is_open(id, cx)?,
            "the focus did not go back, so Enter did not open",
        )
        .map_err(|e| e + " " + id)
    }

    pub(super) async fn press_all(&self, keys: &[&'static str], cx: &mut AsyncApp) -> Check {
        for key in keys {
            self.key(key, cx).await?;
        }
        Ok(())
    }

    async fn library_keys(&self, cx: &mut AsyncApp) -> Check {
        let view = |cx: &mut AsyncApp| {
            self.update(cx, |workspace, _, cx| {
                let library = workspace.read(cx).library.read(cx);
                (library.by_name, library.list)
            })
        };
        self.open_by_key("view-menu", cx).await?;
        self.press_all(&["right", "down", "enter"], cx).await?;
        ensure(view(cx)? == (true, false), "the keys did not sort by name")?;
        self.press_all(&["home", "enter"], cx).await?;
        ensure(view(cx)? == (false, false), "Home did not reach a row")?;
        self.press_all(&["left", "down", "right", "end", "enter"], cx)
            .await?;
        ensure(view(cx)? == (false, true), "the keys did not show the list")?;
        self.press_all(&["up", "enter"], cx).await?;
        ensure(
            view(cx)? == (false, false),
            "the keys did not show the grid",
        )?;
        ensure(
            self.is_open("view-menu", cx)?,
            "a choice closed the view menu",
        )?;
        self.key("escape", cx).await?;
        self.open_by_key("menu-", cx).await?;
        self.press_all(&["end", "home", "enter"], cx).await?;
        let asked = self.update(cx, |_, window, cx| {
            let asked = window.has_active_dialog(cx);
            window.close_all_dialogs(cx);
            asked
        })?;
        ensure(asked, "Enter on Rename did not ask for a name")
    }

    /// The popovers with buttons in them start at the first one.
    async fn shell_keys(&self, cx: &mut AsyncApp) -> Check {
        let settings =
            |cx: &mut AsyncApp| self.update(cx, |this, _, cx| this.read(cx).settings_open);
        self.click(100.0, 868.0, cx).await?;
        self.key("escape", cx).await?;
        ensure(!settings(cx)?, "Escape did not close the settings")?;
        self.key("enter", cx).await?;
        ensure(settings(cx)?, "the settings did not give the focus back")?;
        let dark = |cx: &mut AsyncApp| self.update(cx, |_, _, cx| crate::theme::extra(cx).dark);
        let before = dark(cx)?;
        self.press_all(&["space"], cx).await?;
        ensure(
            dark(cx)? != before,
            "the settings did not start at the theme",
        )?;
        ensure(settings(cx)?, "the theme closed the settings")?;
        self.press_all(&["space", "escape"], cx).await?;

        self.open_by_key("profile-menu", cx).await?;
        self.key("enter", cx).await?;
        self.still(cx).await?;
        let edits = self.update(cx, |workspace, window, cx| {
            workspace.update(cx, |workspace, cx| {
                let edits = matches!(workspace.sheet, Some(Sheet::Profile(_)));
                workspace.close_sheet(window, cx);
                edits
            })
        })?;
        ensure(edits, "Enter did not edit the profile")
    }

    /// The filter of the tracker, which is on the screen now.
    pub(super) async fn stage_keys(&self, cx: &mut AsyncApp) -> Check {
        self.update(cx, |_, _, cx| cx.set_global(Places::default()))?;
        self.open_by_key("stage-menu", cx).await?;
        self.press_all(&["home", "enter"], cx).await?;
        let stage = |cx: &mut AsyncApp| {
            self.update(cx, |workspace, _, cx| {
                let view = workspace.read(cx).tracker.as_ref();
                view.map(|view| view.read(cx).stage)
            })
        };
        ensure(stage(cx)? == Some(None), "Home did not show every stage")?;
        self.press_all(&["end", "enter"], cx).await?;
        let last = Stage::ALL.last().copied();
        ensure(stage(cx)? == Some(last), "End did not pick the last stage")?;
        self.key("escape", cx).await
    }

    async fn field_keys(&self, cx: &mut AsyncApp) -> Check {
        self.update(cx, |workspace, window, cx| {
            workspace.update(cx, |workspace, cx| workspace.show_templates(window, cx));
        })?;
        let view = self
            .update(cx, |workspace, _, cx| workspace.read(cx).templates.clone())?
            .ok_or("the template page did not open")?;
        let of = |field| of_field(field).next();
        let (first, last) = (Field::ALL[0], Field::ALL.last());
        self.update(cx, |_, _, cx| {
            view.update(cx, |view, cx| view.pick(of(first), cx));
        })?;
        self.open_by_key("fields", cx).await?;
        self.press_all(&["end", "enter"], cx).await?;
        let open = self.update(cx, |_, _, cx| view.read(cx).open)?;
        ensure(
            open.map(|preset| preset.field).as_ref() == last,
            "the keys did not pick a field of work",
        )?;
        ensure(!self.is_open("fields", cx)?, "a choice left the list open")
    }

    pub(super) fn open_resume<T>(
        &self,
        cx: &mut AsyncApp,
        read: impl FnOnce(&Resume) -> T,
    ) -> Check<T> {
        let editor = self.editor(cx)?;
        self.update(cx, |_, _, cx| read(editor.read(cx).resume()))
    }

    async fn bar_keys(&self, cx: &mut AsyncApp) -> Check {
        self.open_by_key("order-menu", cx).await?;
        self.press_all(&["end", "enter"], cx).await?;
        let order = self.open_resume(cx, Order::of)?;
        ensure(
            order == Some(Order::SkillsFirst),
            "the keys did not put the skills first",
        )?;
        self.press_all(&["up", "enter"], cx).await?;
        let order = self.open_resume(cx, Order::of)?;
        ensure(
            order == Some(Order::ExperienceFirst) && self.is_open("order-menu", cx)?,
            "the keys did not put the experience first",
        )?;
        self.key("escape", cx).await?;
        self.open_by_key("readiness", cx).await?;
        self.key("enter", cx).await?;
        ensure(
            !self.is_open("readiness", cx)?,
            "Enter did not go to a check",
        )
    }

    async fn select_keys(&self, cx: &mut AsyncApp) -> Check {
        let editor = self.editor(cx)?;
        self.update(cx, |_, _, cx| {
            editor.update(cx, |editor, cx| editor.show_tab(Tab::Styling, cx));
        })?;
        self.open_by_key("fonts", cx).await?;
        self.press_all(&["end", "enter"], cx).await?;
        let font = self.open_resume(cx, |resume| resume.font.clone())?;
        let known = CATALOG.iter().any(|known| Some(known.0) == font.as_deref());
        ensure(known, "End and Enter did not pick a font")?;
        self.open_by_key("fonts", cx).await?;
        // A pause between two letters starts a new word, also on a busy PC.
        let letters = [Keystroke::parse("l"), Keystroke::parse("o")];
        self.update(cx, |_, window, cx| {
            for letter in letters.into_iter().flatten() {
                window.dispatch_keystroke(letter, cx);
            }
        })?;
        self.press_all(&["enter"], cx).await?;
        let font = self.open_resume(cx, |resume| resume.font.clone())?;
        ensure(
            font.as_deref() == Some("lora"),
            "letters did not pick a font",
        )?;
        self.open_by_key("fonts", cx).await?;
        self.press_all(&["home", "enter"], cx).await?;
        let font = self.open_resume(cx, |resume| resume.font.clone())?;
        ensure(font.is_none(), "Home and Enter did not pick the default")?;

        let (skills, first) = self.open_resume(cx, |resume| {
            let skills = resume.section_of(SectionKind::Skills);
            let skills = skills.map(|section| (section.id.clone(), section.entries[0].id.clone()));
            skills.unwrap_or_default()
        })?;
        self.update(cx, |_, window, cx| {
            editor.update(cx, |editor, cx| {
                editor.change(window, cx, |resume| {
                    if let Some(section) = resume.section_mut(&skills) {
                        section.show_proficiency = Some(true);
                    }
                });
                editor.show_tab(Tab::Content, cx);
                editor.show_part(Some(Part::Section(skills.clone())), cx);
            });
        })?;
        let menu = format!("levels-{first}");
        for (key, level) in [("home", SKILL_LEVELS.first()), ("end", SKILL_LEVELS.last())] {
            self.open_by_key(&menu, cx).await?;
            self.press_all(&[key, "enter"], cx).await?;
            let chosen = self.open_resume(cx, |resume| {
                let skills = resume.section_of(SectionKind::Skills);
                skills.map(|section| section.entries[0].fields.plain("level").to_owned())
            })?;
            ensure(
                chosen.as_deref() == level.copied(),
                "the keys did not pick a level",
            )?;
        }

        self.update(cx, |_, _, cx| {
            editor.update(cx, |editor, cx| editor.show_part(Some(Part::Personal), cx));
        })?;
        let platform = |cx: &mut AsyncApp| {
            self.open_resume(cx, |resume| {
                lanjut_core::links::editable_links(&resume.header)[0].platform
            })
        };
        let link = self.open_resume(cx, |resume| {
            let links = lanjut_core::links::editable_links(&resume.header);
            format!("platforms-{}", links[0].id)
        })?;
        self.open_by_key(&link, cx).await?;
        self.press_all(&["home", "enter"], cx).await?;
        let first = platform(cx)?;
        self.open_by_key(&link, cx).await?;
        self.press_all(&["end", "enter"], cx).await?;
        ensure(platform(cx)? != first, "the keys did not pick a platform")
    }

    /// The list of the "+" needs a résumé without a tab.
    pub(super) fn close_other_tab(&self, cx: &mut AsyncApp) -> Check {
        let editor = self.editor(cx)?;
        self.update(cx, |_, _, cx| {
            editor.update(cx, |editor, cx| {
                let shown = editor.resume().id.clone();
                let other = editor.tabs.open.iter().find(|tab| tab.id != shown);
                if let Some(id) = other.map(|tab| tab.id.clone()) {
                    cx.emit(EditorEvent::Close(id));
                }
            });
        })
    }

    async fn tab_menu_keys(&self, cx: &mut AsyncApp) -> Check {
        let editor = self.editor(cx)?;
        self.close_other_tab(cx)?;
        self.open_by_key("open-list", cx).await?;
        // The first row makes a new résumé, and the second is a saved one.
        let tabs = |cx: &mut AsyncApp| self.update(cx, |_, _, cx| editor.read(cx).tabs.open.len());
        let before = tabs(cx)?;
        self.press_all(&["down", "enter"], cx).await?;
        ensure(
            !self.is_open("open-list", cx)? && tabs(cx)? == before + 1,
            "the keys did not open a résumé from the list",
        )?;
        self.still(cx).await?;
        let (x, y, _) = self.place("open-list", cx)?;
        let tab = at(x - 80.0, y);
        self.update(cx, |_, window, cx| {
            window.dispatch_event(moved(tab, false), cx);
            window.dispatch_event(
                gpui::PlatformInput::MouseDown(gpui::MouseDownEvent {
                    button: gpui::MouseButton::Right,
                    position: tab,
                    modifiers: gpui::Modifiers::default(),
                    click_count: 1,
                    first_mouse: false,
                }),
                cx,
            );
        })?;
        self.still(cx).await?;
        self.picture("menu-tab", cx)?;
        self.press_all(&["down", "enter"], cx).await?;
        let names = self.update(cx, |_, _, cx| editor.read(cx).tabs.renaming.is_some())?;
        ensure(names, "the keys did not pick a row of the menu of a tab")?;
        for key in ["menu", "shift-f10"] {
            self.key("escape", cx).await?;
            self.click(x - 80.0, y, cx).await?;
            self.press_all(&[key, "enter"], cx).await?;
            let names = self.update(cx, |_, _, cx| editor.read(cx).tabs.renaming.is_some())?;
            ensure(names, "a menu key did not open the menu of a tab")
                .map_err(|error| format!("{key}: {error}"))?;
        }
        Ok(())
    }
}
