//! Where the keyboard is while the window changes its width, and after what
//! had it left the screen.

use gpui::Focusable as _;
use lanjut_core::page_text::{Address, read_line};
use lanjut_core::presets::{Field as Work, of_field};

use super::*;
use crate::create::Start;
use crate::field::Field;

const NARROW: i32 = 1000;

impl Smoke {
    fn header(&self, key: &'static str, cx: &mut AsyncApp) -> Check<String> {
        let resume = self.now(cx)?;
        Ok(read_line(&resume, &Address::Header(key)).unwrap_or_default())
    }

    /// Puts the caret at the end of a field of the header.
    async fn go_into(&self, key: &'static str, cx: &mut AsyncApp) -> Check {
        let found = self.act(cx, |editor, window, cx| {
            let input = editor.inputs.get(&Field::Header(key));
            let Some((Input::Line(state), _)) = input else {
                return false;
            };
            state.read(cx).focus_handle(cx).focus(window, cx);
            true
        })?;
        ensure(found, &format!("no field {key}"))?;
        self.key("end", cx).await
    }

    async fn undo_works(&self, after: &str, cx: &mut AsyncApp) -> Check {
        let before = self.now(cx)?;
        self.key("ctrl-z", cx).await?;
        ensure(
            self.now(cx)? != before,
            &format!("Ctrl+Z does nothing after {after}"),
        )?;
        self.key("ctrl-y", cx).await?;
        ensure(
            self.now(cx)?.header == before.header,
            &format!("Ctrl+Y does nothing after {after}"),
        )
    }

    /// It starts and ends in a narrow window with the forms closed.
    pub(super) async fn narrow_focus(&self, cx: &mut AsyncApp) -> Check {
        self.resize(WIDTH, cx).await?;
        let editor = self.editor(cx)?;
        self.show_personal(&editor, "narrow-focus", cx).await?;
        let start = (self.header("jobTitle", cx)?, self.header("city", cx)?);
        self.go_into("jobTitle", cx).await?;
        self.type_fast("A", cx)?;
        self.resize(NARROW, cx).await?;
        self.undo_works("the panel went away", cx).await?;

        // Another field in the sheet, and on through both widths.
        self.act(cx, |editor, _, cx| editor.open_forms(true, cx))?;
        self.still(cx).await?;
        self.go_into("city", cx).await?;
        self.type_fast("B", cx)?;
        self.resize(WIDTH, cx).await?;
        self.type_fast("C", cx)?;
        self.resize(NARROW, cx).await?;
        self.type_fast("D", cx)?;
        self.still(cx).await?;
        let now = (self.header("jobTitle", cx)?, self.header("city", cx)?);
        ensure(
            now == (format!("{}A", start.0), format!("{}BCD", start.1)),
            &format!("letters went to another field: {now:?}"),
        )?;
        self.key("escape", cx).await?;
        ensure(
            !self.act(cx, |editor, window, cx| editor.shows_forms(window, cx))?,
            "Escape does not close a sheet that came back",
        )?;
        self.undo_works("the sheet closed", cx).await?;
        self.drawer_comes_back(cx).await
    }

    /// The drawer of a template has the keyboard also after a visit elsewhere.
    async fn drawer_comes_back(&self, cx: &mut AsyncApp) -> Check {
        let go = |cx: &mut AsyncApp, there: bool| {
            self.update(cx, |workspace, window, cx| {
                workspace.update(cx, |workspace, cx| {
                    if there {
                        workspace.show_templates(window, cx);
                    } else {
                        let id = workspace.tabs[0].clone();
                        workspace.open(&id, window, cx);
                    }
                });
            })
        };
        let open = |cx: &mut AsyncApp| {
            self.update(cx, |workspace, _, cx| {
                let view = workspace.read(cx).templates.clone();
                view.is_some_and(|view| view.read(cx).open.is_some())
            })
        };
        go(cx, true)?;
        let preset = of_field(Work::ALL[0]).next().ok_or("no preset")?;
        self.update(cx, |workspace, _, cx| {
            if let Some(view) = workspace.read(cx).templates.clone() {
                view.update(cx, |view, cx| view.pick(Some(preset), cx));
            }
        })?;
        self.settled(cx).await?;
        go(cx, false)?;
        self.settled(cx).await?;
        go(cx, true)?;
        self.settled(cx).await?;
        ensure(open(cx)?, "the template did not stay open")?;
        // A sheet over the drawer keeps the keyboard while the width changes.
        self.update(cx, |workspace, window, cx| {
            workspace.update(cx, |workspace, cx| {
                workspace.create(Start::Sample, None, Some(preset), window, cx);
            });
        })?;
        self.resize(WIDTH, cx).await?;
        self.resize(NARROW, cx).await?;
        self.key("escape", cx).await?;
        self.settled(cx).await?;
        let sheet = self.update(cx, |workspace, _, cx| workspace.read(cx).sheet.is_some())?;
        ensure(
            !sheet && open(cx)?,
            "Escape did not close the sheet over the drawer first",
        )?;
        self.key("escape", cx).await?;
        ensure(
            !open(cx)?,
            "a drawer that came back does not take the keyboard",
        )?;
        go(cx, false)?;
        self.settled(cx).await
    }
}
