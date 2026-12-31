//! What the window shows below the widths where the web app changes its layout:
//! the forms in a sheet, a template in a drawer, and a create sheet with a
//! carousel.

use lanjut_core::page_text::{Address, read_line};
use lanjut_core::presets::Field as Work;
use lanjut_core::presets::of_field;
use lanjut_core::readiness::Target;
use lanjut_core::templates::Template;
use lanjut_core::words::{LANGUAGES, set_language};

use super::speed::{at, moved, press, release};
use super::window::{size_hidden, window_number};
use super::*;
use crate::create::{CreateSheet, Start};
use crate::field::Field;
use crate::profiles::Mode;
use crate::titlebar::STRIP;
use crate::tours::{place, steps::Spot};

pub const PARTS: [&str; 1] = ["narrow"];

/// Between the narrowest window (900) and `lg` (1024).
const NARROW: i32 = 1000;

impl Smoke {
    pub(super) async fn narrow(&self, cx: &mut AsyncApp) -> Check {
        self.edit_beside_the_bar(cx).await?;
        self.resize(NARROW, cx).await?;
        self.narrow_forms(cx).await?;
        self.narrow_focus(cx).await?;
        self.narrow_templates(cx).await?;
        self.narrow_create(cx).await?;
        self.narrow_people(cx).await
    }

    /// In the smallest window the Edit button and the floating bar do not touch,
    /// and the bar keeps its place in the middle of the page.
    async fn edit_beside_the_bar(&self, cx: &mut AsyncApp) -> Check {
        self.resize_both(916, 608, cx).await?;
        for language in LANGUAGES {
            set_language(language);
            self.draw(&format!("narrow-edit-{language}"), cx).await?;
            let spots = [Spot::Preview, Spot::Readiness, Spot::Edit];
            let places = self.update(cx, |_, _, cx| spots.map(|spot| place(spot, cx)))?;
            let [Some(page), Some(bar), Some(edit)] = places else {
                return Err(format!("{language}: the bar or the button is missing"));
            };
            let gap = f32::from(edit.left() - bar.right());
            let off = f32::from(bar.center().x - page.center().x);
            println!("{language}: the Edit button is {gap:.0} px from the bar");
            ensure(gap >= 8.0, &format!("{language}: only {gap} px of room"))?;
            ensure(
                off.abs() <= 1.0,
                &format!("{language}: the bar is off by {off}"),
            )?;
        }
        set_language(LANGUAGES[0]);
        Ok(())
    }

    pub(super) async fn resize(&self, width: i32, cx: &mut AsyncApp) -> Check {
        self.resize_both(width, HEIGHT, cx).await
    }

    pub(super) async fn resize_both(&self, width: i32, height: i32, cx: &mut AsyncApp) -> Check {
        let number = self.update(cx, |_, window, _| window_number(window))??;
        size_hidden(number, width, height)?;
        cx.background_executor()
            .timer(Duration::from_millis(100))
            .await;
        self.settled(cx).await
    }

    fn work<R>(
        &self,
        cx: &mut AsyncApp,
        act: impl FnOnce(&mut Workspace, &mut Window, &mut gpui::Context<Workspace>) -> R,
    ) -> Check<R> {
        self.update(cx, |workspace, window, cx| {
            workspace.update(cx, |workspace, cx| act(workspace, window, cx))
        })
    }

    fn forms_show(&self, cx: &mut AsyncApp) -> Check<bool> {
        self.act(cx, |editor, window, cx| editor.shows_forms(window, cx))
    }

    async fn narrow_forms(&self, cx: &mut AsyncApp) -> Check {
        self.draw("narrow-editor", cx).await?;
        ensure(!self.forms_show(cx)?, "the forms show before anyone asks")?;
        self.act(cx, |editor, _, cx| editor.open_forms(true, cx))?;
        self.still(cx).await?;
        self.draw("narrow-forms", cx).await?;
        ensure(
            self.forms_show(cx)?,
            "the Edit button does not show the forms",
        )?;
        // Its x does not stand under the x of the window.
        let under = STRIP + 28.0;
        let edge = self.update(cx, |_, window, _| f32::from(window.viewport_size().width))?;
        self.click_at(edge - 22.0, under, cx)?;
        self.still(cx).await?;
        ensure(
            self.forms_show(cx)?,
            "a click under the x of the window closes the forms",
        )?;
        self.click_at(edge - 64.0, under, cx)?;
        self.still(cx).await?;
        ensure(!self.forms_show(cx)?, "the x does not close the forms")?;
        self.act(cx, |editor, _, cx| editor.open_forms(true, cx))?;
        self.still(cx).await?;
        // Tab stays in the sheet, and Enter opens another tab of it.
        for _ in 0..40 {
            self.key("tab", cx).await?;
            let inside = self.act(cx, |editor, window, cx| {
                editor.forms_focus().contains_focused(window, cx)
            })?;
            ensure(inside, "Tab left the sheet with the forms")?;
        }
        // The first check opens its form in the sheet, and the field writes.
        self.act(cx, |editor, _, cx| editor.open_forms(false, cx))?;
        self.still(cx).await?;
        self.act(cx, |editor, window, cx| {
            editor.jump_to_form(Target::Personal, window, cx);
        })?;
        self.still(cx).await?;
        ensure(self.forms_show(cx)?, "a check does not open the forms")?;
        let before = self.now(cx)?;
        self.act(cx, |editor, window, cx| {
            if let Some((Input::Line(state), _)) = editor.inputs.get(&Field::Header("jobTitle")) {
                state.read(cx).focus_handle(cx).focus(window, cx);
            }
        })?;
        self.key("ctrl-a", cx).await?;
        self.type_fast("Baker", cx)?;
        self.still(cx).await?;
        ensure(
            read_line(&self.now(cx)?, &Address::Header("jobTitle")).as_deref() == Some("Baker"),
            "a field of the sheet does not write",
        )?;
        // The new text over the old one, and the letters after it.
        self.key("ctrl-z", cx).await?;
        self.key("ctrl-z", cx).await?;
        let undone = read_line(&self.now(cx)?, &Address::Header("jobTitle"));
        ensure(
            self.now(cx)?.header == before.header && self.forms_show(cx)?,
            &format!("Ctrl+Z in the sheet gave {undone:?}"),
        )?;
        self.key("escape", cx).await?;
        ensure(!self.forms_show(cx)?, "Escape does not close the forms")?;
        // A wide window has the panel again.
        self.act(cx, |editor, _, cx| editor.open_forms(true, cx))?;
        self.resize(WIDTH, cx).await?;
        ensure(!self.forms_show(cx)?, "a wide window shows the sheet too")?;
        self.act(cx, |editor, _, cx| editor.open_forms(false, cx))?;
        self.resize(NARROW, cx).await
    }

    fn template_open(&self, cx: &mut AsyncApp) -> Check<bool> {
        self.work(cx, |workspace, _, cx| {
            let view = workspace.templates.as_ref();
            view.is_some_and(|view| view.read(cx).open.is_some())
        })
    }

    async fn narrow_templates(&self, cx: &mut AsyncApp) -> Check {
        self.work(cx, |workspace, window, cx| {
            workspace.show_templates(window, cx);
        })?;
        self.settled(cx).await?;
        let preset = of_field(Work::ALL[0]).nth(1).ok_or("no preset")?;
        self.work(cx, |workspace, _, cx| {
            if let Some(view) = &workspace.templates {
                view.update(cx, |view, cx| view.pick(Some(preset), cx));
            }
        })?;
        self.settled(cx).await?;
        self.draw("narrow-template", cx).await?;
        // "Use" starts a résumé over the drawer. Escape closes one at a time.
        self.work(cx, |workspace, window, cx| {
            workspace.create(Start::Sample, None, Some(preset), window, cx);
        })?;
        self.settled(cx).await?;
        self.draw("narrow-create-content", cx).await?;
        self.key("escape", cx).await?;
        ensure(
            self.work(cx, |workspace, _, _| workspace.sheet.is_none())?
                && self.template_open(cx)?,
            "Escape did not close the create sheet alone",
        )?;
        self.key("escape", cx).await?;
        ensure(!self.template_open(cx)?, "Escape did not close the drawer")?;
        // The same preset stays open when the window grows.
        self.work(cx, |workspace, _, cx| {
            if let Some(view) = &workspace.templates {
                view.update(cx, |view, cx| view.pick(Some(preset), cx));
            }
        })?;
        self.resize(WIDTH, cx).await?;
        ensure(
            self.template_open(cx)?,
            "the template closed as the window grew",
        )?;
        self.draw("narrow-template-wide", cx).await?;
        self.resize(NARROW, cx).await?;
        self.key("escape", cx).await?;
        ensure(!self.template_open(cx)?, "the drawer did not come back")
    }

    async fn narrow_create(&self, cx: &mut AsyncApp) -> Check {
        self.work(cx, |workspace, window, cx| {
            workspace.create(Start::Sample, None, None, window, cx);
        })?;
        self.settled(cx).await?;
        let sheet = self.work(cx, |workspace, _, _| match &workspace.sheet {
            Some(Sheet::Create(sheet)) => Some(sheet.clone()),
            _ => None,
        })?;
        let sheet = sheet.ok_or("no create sheet")?;
        self.draw("narrow-create", cx).await?;
        let template = |cx: &mut AsyncApp| {
            let sheet = sheet.clone();
            self.update(cx, |_, _, cx| sheet.read(cx).shown())
        };
        let first = template(cx)?;
        self.update(cx, |_, window, cx| {
            sheet.update(cx, |sheet, cx| sheet.focus_carousel(window, cx));
        })?;
        self.key("right", cx).await?;
        self.settled(cx).await?;
        let (next, zoomed) = template(cx)?;
        let after = Template::ALL.iter().position(|one| *one == first.0);
        let after = after.and_then(|at| Template::ALL.get(at + 1));
        ensure(
            after == Some(&next) && !zoomed,
            "the right arrow did not go to the next template",
        )?;
        self.draw("narrow-create-next", cx).await?;
        self.drag_carousel(&sheet, cx).await?;
        self.update(cx, |_, _, cx| {
            sheet.update(cx, |sheet, cx| sheet.zoom(true, cx));
        })?;
        self.still(cx).await?;
        self.draw("narrow-create-zoom", cx).await?;
        self.key("escape", cx).await?;
        ensure(
            !template(cx)?.1 && self.work(cx, |workspace, _, _| workspace.sheet.is_some())?,
            "Escape did not close the large pages alone",
        )?;
        self.key("escape", cx).await?;
        ensure(
            self.work(cx, |workspace, _, _| workspace.sheet.is_none())?,
            "Escape did not close the create sheet",
        )
    }

    /// The pages of the carousel follow the pointer, also past their end, and
    /// one of them lands in the middle. The release is no click on a page.
    async fn drag_carousel(&self, sheet: &Entity<CreateSheet>, cx: &mut AsyncApp) -> Check {
        let give = |event, cx: &mut AsyncApp| {
            self.update(cx, |_, window, cx| {
                window.dispatch_event(event, cx);
                window.draw(cx).clear(cx);
            })
        };
        let state = |cx: &mut AsyncApp| {
            self.update(cx, |_, _, cx| {
                let sheet = sheet.read(cx);
                (sheet.shown(), sheet.slid())
            })
        };
        let index = |template| Template::ALL.iter().position(|one| *one == template);
        let ((first, _), start) = state(cx)?;
        // More than half a page to the left, and back with Escape.
        for ends in [false, true] {
            give(moved(at(500.0, 400.0), false), cx)?;
            give(press(at(500.0, 400.0)), cx)?;
            for step in 1_u8..=6 {
                give(moved(at(500.0 - 70.0 * f32::from(step), 700.0), true), cx)?;
            }
            let (_, now) = state(cx)?;
            ensure(
                (now - start - 420.0).abs() < 1.0,
                &format!("the pages went {} with the pointer", now - start),
            )?;
            if ends {
                give(release(at(80.0, 700.0)), cx)?;
                self.film("carousel", 14, cx).await?;
            } else {
                self.key("escape", cx).await?;
                give(release(at(80.0, 400.0)), cx)?;
            }
            self.still(cx).await?;
            let ((template, zoomed), now) = state(cx)?;
            ensure(!zoomed, "a drag of the carousel opened a page")?;
            let by = index(template).unwrap_or(0) - index(first).unwrap_or(0);
            ensure(
                by == usize::from(ends) && (ends || (now - start).abs() < 0.5),
                &format!("the carousel is {by} pages on"),
            )?;
        }
        Ok(())
    }

    async fn narrow_people(&self, cx: &mut AsyncApp) -> Check {
        for name in ["narrow-profile", "narrow-preferences"] {
            self.work(cx, |workspace, window, cx| {
                if name == "narrow-profile" {
                    workspace.show_profile(Mode::Active, window, cx);
                } else {
                    workspace.show_sheet(Sheet::Preferences, window, cx);
                }
            })?;
            self.settled(cx).await?;
            self.draw(name, cx).await?;
            self.key("escape", cx).await?;
            ensure(
                self.work(cx, |workspace, _, _| workspace.sheet.is_none())?,
                "Escape did not close a drawer",
            )?;
        }
        Ok(())
    }
}
