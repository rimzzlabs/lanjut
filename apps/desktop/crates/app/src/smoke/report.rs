//! The feedback form over the page: a sheet, or a drawer in a narrow window.
//! The page below stays as it is, and nothing here sends a report.

use lanjut_core::feedback::{Area, Detail, Field, Kind};

use super::*;
use crate::editor::Tab;
use crate::editor::letter::LetterAct;
use crate::feedback::Step;
use crate::workspace::Page;

/// What must not change below the form.
#[derive(Debug, PartialEq)]
struct Below {
    page: Page,
    tab: Tab,
    scroll: gpui::Point<gpui::Pixels>,
    resume: lanjut_core::model::Resume,
    steps: bool,
}

impl Smoke {
    fn below(&self, cx: &mut AsyncApp) -> Check<Below> {
        let editor = self.editor(cx)?;
        self.update(cx, |workspace, _, cx| {
            let editor = editor.read(cx);
            Below {
                page: workspace.read(cx).page,
                tab: editor.tab,
                scroll: editor.preview().read(cx).scroll().offset(),
                resume: editor.resume().clone(),
                steps: editor.session.can_undo(),
            }
        })
    }

    fn reports(&self, cx: &mut AsyncApp) -> Check<bool> {
        self.update(cx, |workspace, _, cx| {
            workspace.read(cx).feedback_sheet.open
        })
    }

    /// The area that the form starts with, and one of its facts.
    fn context(&self, detail: Detail, cx: &mut AsyncApp) -> Check<(Area, Option<String>)> {
        self.update(cx, |workspace, _, cx| {
            let view = workspace.read(cx).feedback.as_ref()?.read(cx);
            let rows = view.details().rows();
            let row = rows.into_iter().find(|(name, _)| *name == detail);
            Some((view.form.area, row.map(|(_, value)| value.to_string())))
        })?
        .ok_or_else(|| "no form is open".into())
    }

    fn title(&self, cx: &mut AsyncApp) -> Check<(Step, String)> {
        self.update(cx, |workspace, _, cx| {
            let view = workspace.read(cx).feedback.as_ref()?.read(cx);
            Some((view.step, view.form.text(Field::Title).to_owned()))
        })?
        .ok_or_else(|| "no form is open".into())
    }

    fn open_report(&self, cx: &mut AsyncApp) -> Check {
        self.update(cx, |workspace, window, cx| {
            workspace.update(cx, |workspace, cx| workspace.show_feedback(window, cx));
        })
    }

    pub(super) async fn report_sheet(&self, cx: &mut AsyncApp) -> Check {
        self.open_sample(cx).await?;
        self.act(cx, |editor, _, cx| {
            editor.session.edit(std::time::Instant::now(), |resume| {
                resume.header.fields.set_plain("jobTitle", "Not saved yet");
            });
            let scroll = editor.preview().read(cx).scroll().clone();
            scroll.set_offset(gpui::point(px(0.0), px(-120.0)));
        })?;
        self.still(cx).await?;
        let before = self.below(cx)?;
        ensure(before.scroll.y < px(0.0), "the page did not scroll")?;
        self.half_written(cx).await?;
        self.open_report(cx)?;
        self.settled(cx).await?;
        self.film_ways("report-sheet", cx).await?;
        self.key("escape", cx).await?;
        self.settled(cx).await?;
        self.ways_out(cx).await?;
        ensure(
            self.below(cx)? == before,
            "the résumé under the form is not as it was",
        )?;
        self.report_narrow(cx).await?;
        self.names_the_page(cx).await
    }

    /// The button opens an empty form each time, as on the web, and has the
    /// focus again after Escape.
    async fn half_written(&self, cx: &mut AsyncApp) -> Check {
        self.click(110.0, 312.0, cx).await?;
        ensure(self.reports(cx)?, "the button opened no form")?;
        self.draw_both("report-kind", cx).await?;
        for round in 0..2 {
            self.update(cx, |workspace, window, cx| {
                if let Some(view) = workspace.read(cx).feedback.clone() {
                    view.update(cx, |view, cx| {
                        view.go_on(window, cx);
                        view.go_on(window, cx);
                    });
                }
            })?;
            self.still(cx).await?;
            let (step, title) = self.title(cx)?;
            ensure(
                step == Step::Details && title.is_empty(),
                "the form did not open empty",
            )?;
            for letter in ["h", "a", "l", "f"] {
                self.key(letter, cx).await?;
            }
            ensure(self.title(cx)?.1 == "half", "the title took no keys")?;
            if round == 0 {
                self.draw_both("report-details", cx).await?;
            }
            self.key("escape", cx).await?;
            ensure(!self.reports(cx)?, "Escape did not close the form")?;
            self.settled(cx).await?;
            let gone = self.update(cx, |workspace, _, cx| workspace.read(cx).feedback.is_none())?;
            ensure(gone, "a closed form is still there")?;
            // The button has the focus, so Enter opens it again.
            self.key("enter", cx).await?;
            ensure(self.reports(cx)?, "the focus did not go back to the button")?;
        }
        self.key("escape", cx).await
    }

    /// The way out and the way in again, frame by frame.
    async fn film_ways(&self, name: &str, cx: &mut AsyncApp) -> Check {
        self.update(cx, |workspace, window, cx| {
            workspace.update(cx, |workspace, cx| workspace.close_feedback(window, cx));
        })?;
        self.film(&format!("{name}-out"), 16, cx).await?;
        self.settled(cx).await?;
        self.open_report(cx)?;
        self.film(&format!("{name}-in"), 16, cx).await?;
        self.settled(cx).await
    }

    /// The x, Cancel, and a click beside the sheet.
    async fn ways_out(&self, cx: &mut AsyncApp) -> Check {
        for (way, x, y) in [
            ("The x", 1408.0, 60.0),
            ("Cancel", 858.0, 886.0),
            ("A click beside it", 500.0, 400.0),
        ] {
            self.open_report(cx)?;
            self.settled(cx).await?;
            self.click_at(x, y, cx)?;
            self.still(cx).await?;
            ensure(!self.reports(cx)?, &format!("{way} did not close the form"))?;
            self.settled(cx).await?;
        }
        Ok(())
    }

    async fn report_narrow(&self, cx: &mut AsyncApp) -> Check {
        self.resize(900, cx).await?;
        self.open_report(cx)?;
        self.settled(cx).await?;
        self.draw_both("report-narrow", cx).await?;
        self.film_ways("report-drawer", cx).await?;
        // The same form goes over from a drawer to a sheet and back.
        let form = self.update(cx, |workspace, _, cx| workspace.read(cx).feedback.clone())?;
        self.resize(1440, cx).await?;
        ensure(self.reports(cx)?, "a wide window closed the form")?;
        self.resize(900, cx).await?;
        let still = self.update(cx, |workspace, _, cx| workspace.read(cx).feedback.clone())?;
        ensure(still == form, "a new width made a new form")?;
        self.key("escape", cx).await?;
        ensure(!self.reports(cx)?, "Escape did not close the drawer")?;
        self.resize(1440, cx).await
    }

    /// A report is about the page under the form.
    async fn names_the_page(&self, cx: &mut AsyncApp) -> Check {
        let mut seen = Vec::new();
        for page in ["Editor", "CoverLetter", "Templates", "Tracker", "Library"] {
            if page == "CoverLetter" {
                self.ask_letter(LetterAct::New, cx).await?;
            }
            self.update(cx, |workspace, window, cx| {
                workspace.update(cx, |workspace, cx| match page {
                    "Templates" => workspace.show_templates(window, cx),
                    "Tracker" => workspace.show_tracker(window, cx),
                    "Library" => workspace.close(window, cx),
                    _ => {}
                });
            })?;
            self.open_report(cx)?;
            self.still(cx).await?;
            let (area, named) = self.context(Detail::Page, cx)?;
            let look = self.context(Detail::Template, cx)?.1.is_some();
            seen.push((named.unwrap_or_default(), area, look));
            self.key("escape", cx).await?;
            self.settled(cx).await?;
        }
        let expected = [
            ("Editor", Area::Editor, true),
            ("Cover letter", Area::Library, true),
            ("Templates", Area::Templates, false),
            ("Tracker", Area::Library, false),
            ("Library", Area::Library, false),
        ];
        let right = seen
            .iter()
            .zip(expected)
            .all(|(seen, right)| (seen.0.as_str(), seen.1, seen.2) == right);
        ensure(
            right,
            &format!("a report names another page than the one below: {seen:?}"),
        )?;
        // The note after an import knows what the report is about.
        self.update(cx, |workspace, window, cx| {
            workspace.update(cx, |workspace, cx| {
                workspace.show_feedback_about(Some((Kind::Bug, Area::Import)), window, cx);
            });
        })?;
        self.still(cx).await?;
        ensure(
            self.context(Detail::Page, cx)?.0 == Area::Import && self.title(cx)?.0 == Step::Details,
            "a report about an import does not start there",
        )?;
        self.key("escape", cx).await
    }
}
