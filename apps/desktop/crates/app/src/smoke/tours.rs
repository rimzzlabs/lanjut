//! The guided tours: they start by themselves once, never while a person types,
//! and the page under them takes nothing.

pub mod foot;
pub mod looks;

use lanjut_core::registry::SectionKind;

use super::*;
use crate::editor::Tab;
use crate::field::Field;
use crate::library::LibraryEvent;
use crate::theme::Choice;
use crate::tours::Tours;
use crate::tours::place;
use crate::tours::steps::{Spot, Tour};
use crate::workspace::Page;

pub const PART: &str = "tours";

impl Smoke {
    fn tours<R>(
        &self,
        cx: &mut AsyncApp,
        act: impl FnOnce(&mut Workspace, &mut Window, &mut Context<Workspace>) -> R,
    ) -> Check<R> {
        self.update(cx, |workspace, window, cx| {
            workspace.update(cx, |workspace, cx| act(workspace, window, cx))
        })
    }

    fn tour_step(&self, cx: &mut AsyncApp) -> Check<Option<(Tour, usize)>> {
        self.tours(cx, |workspace, _, _| workspace.tours.shown())
    }

    /// Lets time pass as in a window that a person looks at.
    async fn pass(&self, tenths: usize, cx: &mut AsyncApp) -> Check {
        for _ in 0..tenths {
            cx.background_executor()
                .timer(Duration::from_millis(100))
                .await;
            self.update(cx, |_, window, cx| {
                window.refresh();
                window.draw(cx).clear(cx);
            })?;
        }
        Ok(())
    }

    async fn starts(&self, tour: Tour, cx: &mut AsyncApp) -> Check {
        for _ in 0..40 {
            if self.tour_step(cx)? == Some((tour, 0)) {
                return self.settled(cx).await;
            }
            self.pass(1, cx).await?;
        }
        Err(format!("the tour {} did not start", tour.id()))
    }

    async fn stays_away(&self, why: &str, cx: &mut AsyncApp) -> Check {
        self.pass(20, cx).await?;
        ensure(
            self.tour_step(cx)?.is_none(),
            &format!("a tour started, {why}"),
        )
    }

    /// Goes through a tour with Enter, and looks at each step.
    async fn walk(&self, tour: Tour, cx: &mut AsyncApp) -> Check {
        let steps = tour.steps();
        for (index, step) in steps.iter().enumerate() {
            ensure(
                self.tour_step(cx)? == Some((tour, index)),
                &format!("{}: no step {}", tour.id(), step.id),
            )?;
            self.draw(&format!("tour-{}-{}", tour.id(), step.id), cx)
                .await?;
            let (inside, there) = self.tours(cx, |workspace, window, cx| {
                let there = step.spot.is_none_or(|spot| place(spot, cx).is_some());
                (workspace.tours.focus.contains_focused(window, cx), there)
            })?;
            ensure(inside, &format!("{}: the card has no focus", step.id))?;
            ensure(there, &format!("{}: nothing to point at", step.id))?;
            if tour.is_of_editor() {
                let (tab, sheet) = self.act(cx, |editor, window, cx| {
                    (editor.tab, editor.shows_forms(window, cx))
                })?;
                ensure(
                    step.tab.is_none_or(|wanted| wanted == tab) && step.sheet == sheet,
                    &format!("{}: {tab:?}, a sheet {sheet}", step.id),
                )?;
            }
            // No key gets through to the page.
            for key in ["a", "ctrl-z", "delete", "tab", "shift-tab"] {
                self.key(key, cx).await?;
            }
            self.key("enter", cx).await?;
        }
        ensure(self.tour_step(cx)?.is_none(), "the tour does not end")
    }

    pub(super) async fn guided(&self, cx: &mut AsyncApp) -> Check {
        self.stays_away("in a window that nobody sees", cx).await?;
        self.tours(cx, |workspace, _, cx| {
            workspace.tours.unseen_window = true;
            cx.notify();
        })?;
        self.library_tour(cx).await?;
        self.editor_tour(cx).await?;
        self.editor_films(cx).await?;
        self.narrow_tour(cx).await?;
        self.template_tour(cx).await?;
        self.tour_foot(cx).await?;
        let seen = self.tours(cx, |workspace, _, cx| {
            let stored = Tours::new(&workspace.store.settings(), cx);
            [
                Tour::Library,
                Tour::Template,
                Tour::Editor,
                Tour::EditorSheet,
            ]
            .map(|tour| stored.has_seen(tour))
        })?;
        ensure(seen == [true; 4], "the next start shows a tour again")?;
        let stored = self.tours(cx, |workspace, _, _| workspace.store.settings())?;
        ensure(
            stored["seenTours"].to_string().contains("elsewhere"),
            "a tour that another window showed is forgotten",
        )
    }

    async fn library_tour(&self, cx: &mut AsyncApp) -> Check {
        self.starts(Tour::Library, cx).await?;
        self.key("right", cx).await?;
        self.draw("tour-create", cx).await?;
        // A click on what the step points at does nothing.
        let button = self.update(cx, |_, _, cx| place(Spot::Create, cx))?;
        let button = button.ok_or("the button has no place")?.center();
        self.click(button.x.into(), super::speed::down(button), cx)
            .await?;
        self.settled(cx).await?;
        ensure(
            self.tours(cx, |workspace, _, _| workspace.sheet.is_none())?
                && self.tour_step(cx)? == Some((Tour::Library, 1)),
            "a click went through the tour",
        )?;
        self.key("left", cx).await?;
        self.walk(Tour::Library, cx).await?;
        self.stays_away("although the person has seen it", cx)
            .await?;
        // The button of the sidebar starts it again, and Escape skips it.
        self.tours(cx, |workspace, window, cx| {
            workspace.replay_tour(window, cx)
        })?;
        ensure(
            self.tour_step(cx)? == Some((Tour::Library, 0)),
            "the tour does not start again",
        )?;
        self.key("escape", cx).await?;
        ensure(self.tour_step(cx)?.is_none(), "Escape does not skip a tour")?;
        self.tours(cx, |workspace, window, cx| {
            workspace.show_tracker(window, cx);
            workspace.replay_tour(window, cx);
        })?;
        let page = self.tours(cx, |workspace, _, _| workspace.page)?;
        ensure(
            page == Page::Library && self.tour_step(cx)? == Some((Tour::Library, 0)),
            "the tracker does not lead to the tour of the library",
        )?;
        self.rest(cx).await?;
        self.key("escape", cx).await?;
        ensure(self.tour_step(cx)?.is_none(), "Escape does not skip a tour")
    }

    async fn editor_tour(&self, cx: &mut AsyncApp) -> Check {
        self.tours(cx, |workspace, window, cx| {
            let resume = sample("en", "With a tour");
            workspace.library.clone().update(cx, |library, cx| {
                library.create(&resume, &[], window, cx);
            });
        })?;
        // The person types at once, for longer than the pause of the tour.
        let editor = self.editor(cx)?;
        self.show_personal(&editor, "tour-typing", cx).await?;
        self.act(cx, |editor, window, cx| {
            if let Some((Input::Line(state), _)) = editor.inputs.get(&Field::Header("jobTitle")) {
                state.read(cx).focus_handle(cx).focus(window, cx);
            }
        })?;
        self.key("ctrl-a", cx).await?;
        for letter in ["B", "a", "k", "e", "r"] {
            self.type_fast(letter, cx)?;
            self.pass(5, cx).await?;
            ensure(self.tour_step(cx)?.is_none(), "a tour covers a text in use")?;
        }
        let before = self.now(cx)?;
        ensure(
            before.header.fields.plain("jobTitle") == "Baker",
            "a tour took a letter",
        )?;
        // Away from the text, but with a row that the keyboard holds.
        let skills = before.section_of(SectionKind::Skills);
        let skills = skills.ok_or("the sample has no skills")?;
        let row = (skills.id.as_str(), skills.entries[0].id.as_str());
        self.act(cx, |editor, window, cx| {
            editor.focus_handle(cx).focus(window, cx)
        })?;
        self.grip(&editor, row, "space", cx)?;
        self.stays_away("while the keyboard holds a row", cx)
            .await?;
        self.grip(&editor, row, "escape", cx)?;
        self.starts(Tour::Editor, cx).await?;
        self.walk(Tour::Editor, cx).await?;
        let tab = self.act(cx, |editor, _, _| editor.tab)?;
        ensure(
            self.now(cx)? == before && tab == Tab::Document,
            "a tour changed the résumé",
        )
    }

    /// Presses a key, and does not wait until all is at rest.
    fn press_now(&self, key: &'static str, cx: &mut AsyncApp) -> Check {
        let key = gpui::Keystroke::parse(key).map_err(text)?;
        self.update(cx, |_, window, cx| {
            window.dispatch_keystroke(key.clone(), cx);
            let up = gpui::KeyUpEvent { keystroke: key };
            window.dispatch_event(gpui::PlatformInput::KeyUp(up), cx);
        })
    }

    /// The light on its way to a panel, to another tab in it, and to a target
    /// that goes elsewhere because the window gets smaller.
    async fn editor_films(&self, cx: &mut AsyncApp) -> Check {
        for (choice, name) in [(Choice::Dark, "dark"), (Choice::Light, "light")] {
            self.tours(cx, |workspace, window, cx| {
                workspace.set_theme(choice, window, cx);
                workspace.replay_tour(window, cx);
            })?;
            self.film(&format!("tour-{name}-start"), 16, cx).await?;
            self.settled(cx).await?;
            for step in 1..5 {
                self.press_now("enter", cx)?;
                self.film(&format!("tour-{name}-{step}"), 12, cx).await?;
                self.settled(cx).await?;
            }
            // Back over two steps, with the window smaller on the way.
            self.press_now("left", cx)?;
            self.press_now("left", cx)?;
            self.film(&format!("tour-{name}-back"), 3, cx).await?;
            self.resize_both(WIDTH, 748, cx).await?;
            self.film(&format!("tour-{name}-small"), 12, cx).await?;
            self.settled(cx).await?;
            self.picture(&format!("tour-{name}-small-rest"), cx)?;
            ensure(
                self.tour_step(cx)? == Some((Tour::Editor, 2)),
                "the way back does not end at its step",
            )?;
            self.resize_both(WIDTH, HEIGHT, cx).await?;
            self.press_now("escape", cx)?;
            self.film(&format!("tour-{name}-end"), 12, cx).await?;
            self.settled(cx).await?;
            ensure(self.tour_step(cx)?.is_none(), "Escape does not end a tour")?;
        }
        Ok(())
    }

    async fn narrow_tour(&self, cx: &mut AsyncApp) -> Check {
        let before = self.now(cx)?;
        self.resize(1000, cx).await?;
        self.stays_away("because the window got narrow", cx).await?;
        // The person comes back to the window.
        for seen in [false, true] {
            self.tours(cx, |workspace, _, _| workspace.tours.unseen_window = seen)?;
            self.pass(1, cx).await?;
        }
        self.starts(Tour::EditorSheet, cx).await?;
        self.walk(Tour::EditorSheet, cx).await?;
        let open = self.act(cx, |editor, window, cx| editor.shows_forms(window, cx))?;
        ensure(
            !open && self.now(cx)? == before,
            "the tour left the sheet open or changed the résumé",
        )?;
        // Another width has another tour, so the running one ends.
        self.tours(cx, |workspace, window, cx| {
            workspace.replay_tour(window, cx)
        })?;
        self.resize(WIDTH, cx).await?;
        self.pass(3, cx).await?;
        ensure(self.tour_step(cx)?.is_none(), "a tour outlives its layout")
    }

    async fn template_tour(&self, cx: &mut AsyncApp) -> Check {
        self.tours(cx, |workspace, window, cx| {
            workspace.show_templates(window, cx);
            workspace.show_settings(true, window, cx);
            // A second window showed a tour after this one opened.
            let seen = ["library", "elsewhere"].map(String::from).to_vec();
            workspace.store.save_setting("seenTours", seen.into()).ok();
        })?;
        self.stays_away("over an open menu", cx).await?;
        self.tours(cx, |workspace, window, cx| {
            workspace.show_settings(false, window, cx);
        })?;
        self.starts(Tour::Template, cx).await?;
        self.walk(Tour::Template, cx).await?;
        // A sheet that opens ends the tour, and does not stand under it.
        self.tours(cx, |workspace, window, cx| {
            workspace.close(window, cx);
            workspace.replay_tour(window, cx);
        })?;
        ensure(self.tour_step(cx)?.is_some(), "the library has no tour")?;
        self.tours(cx, |workspace, _, cx| {
            workspace.library.update(cx, |_, cx| {
                cx.emit(LibraryEvent::Create(None));
            });
        })?;
        self.settled(cx).await?;
        ensure(
            self.tour_step(cx)?.is_none(),
            "a tour stands over the create sheet",
        )
    }
}
