//! The edges between two parts of the window by the keyboard.

use super::speed::{at, moved, press, release};
use super::*;
use crate::editor::Tab;
use crate::editor::code::View;

impl Smoke {
    /// The keys of the edge of the sidebar. They change it only while it has
    /// the focus, and each one is saved.
    pub(super) async fn edge_keys(&self, cx: &mut AsyncApp) -> Check {
        let state = |cx: &mut AsyncApp| {
            self.update(cx, |workspace, window, cx| {
                let workspace = workspace.read(cx);
                (workspace.folded, workspace.sidebar_space(window))
            })
        };
        self.go(cx, |workspace, window, cx| {
            (workspace.folded, workspace.sidebar) = (false, None);
            workspace.settings_focus.focus(window, cx);
            cx.notify();
        })?;
        self.rest(cx).await?;
        let start = state(cx)?;
        self.key("right", cx).await?;
        ensure(state(cx)? == start, "an arrow moves an edge with no focus")?;
        // The next stops after the settings, up to the edge.
        for _ in 0..4 {
            self.key("tab", cx).await?;
            self.key("right", cx).await?;
            if state(cx)? != start {
                break;
            }
        }
        self.rest(cx).await?;
        ensure(
            state(cx)? == (false, 297.0),
            &format!("no Tab comes to the edge: {:?}", state(cx)?),
        )?;
        self.draw("edge-focus", cx).await?;
        for (key, folded, space, saved) in [
            ("ctrl-left", false, 297.0, 297.0),
            ("alt-left", false, 297.0, 297.0),
            ("end", false, 360.0, 360.0),
            ("left", false, 288.0, 288.0),
            ("enter", true, 48.0, 288.0),
            ("left", true, 48.0, 288.0),
            ("right", false, 288.0, 288.0),
            ("left", false, 225.0, 225.0),
            ("left", true, 48.0, 225.0),
            ("end", false, 225.0, 225.0),
            ("right", false, 297.0, 297.0),
            ("home", true, 48.0, 297.0),
            ("enter", false, 297.0, 297.0),
        ] {
            self.key(key, cx).await?;
            self.rest(cx).await?;
            let now = state(cx)?;
            let store = Store::open(&self.folder).map_err(text)?;
            let settings = store.settings();
            let kept = (
                settings.get("sidebarFolded").cloned(),
                settings.get("sidebarWidth").cloned(),
            );
            ensure(
                now == (folded, space) && kept == (Some(folded.into()), Some(saved.into())),
                &format!("{key} on the edge: {now:?}, saved {kept:?}"),
            )?;
        }
        self.go(cx, |workspace, _, cx| {
            workspace.sidebar = None;
            cx.notify();
        })?;
        self.rest(cx).await
    }

    /// The edge of the side panel, from its first tab.
    pub(super) async fn panel_keys(&self, cx: &mut AsyncApp) -> Check {
        let width =
            |cx: &mut AsyncApp| self.act(cx, |editor, window, _| editor.panel_width(window));
        self.act(cx, |editor, _, cx| editor.show_tab(Tab::Styling, cx))?;
        self.panel_default(cx).await?;
        let start = width(cx)?;
        self.click(1440.0 - start + 40.0, 74.0, cx).await?;
        self.key("right", cx).await?;
        ensure(width(cx)? == start, "an arrow moves the panel from a tab")?;
        self.key("shift-tab", cx).await?;
        for (key, wide) in [
            ("ctrl-right", start),
            ("enter", start),
            ("right", 357.0),
            ("right", 352.0),
            ("end", 352.0),
            ("left", 413.0),
            ("home", 640.0),
            ("left", 640.0),
            ("right", 579.0),
        ] {
            self.key(key, cx).await?;
            self.rest(cx).await?;
            let now = width(cx)?;
            ensure(
                (now - wide).abs() < 1.0,
                &format!("{key} on the edge of the panel: {now}, not {wide}"),
            )?;
        }
        self.draw("edge-panel", cx).await?;
        self.panel_default(cx).await?;
        ensure(
            width(cx)? == start,
            "a double click did not bring the panel back",
        )?;
        self.act(cx, |editor, _, cx| editor.show_tab(Tab::Content, cx))
    }

    /// Twice on the edge brings the default width back.
    async fn panel_default(&self, cx: &mut AsyncApp) -> Check {
        let width = self.act(cx, |editor, window, _| editor.panel_width(window))?;
        let place = at(1440.0 - width, 500.0);
        let gpui::PlatformInput::MouseDown(mut twice) = press(place) else {
            return Err("no press".into());
        };
        twice.click_count = 2;
        self.update(cx, |_, window, cx| {
            window.dispatch_event(moved(place, false), cx);
            window.dispatch_event(gpui::PlatformInput::MouseDown(twice), cx);
            window.dispatch_event(release(place), cx);
        })?;
        self.rest(cx).await
    }

    /// The edge between the code and the page, right after the code.
    pub(super) async fn split_keys(&self, cx: &mut AsyncApp) -> Check {
        let set = |on: bool, cx: &mut AsyncApp| {
            self.go(cx, |workspace, window, cx| {
                workspace.set_developer_mode(on, window, cx);
            })
        };
        let page = |cx: &mut AsyncApp| {
            self.act(cx, |editor, _, cx| {
                let desk = editor.preview().read(cx).scroll().bounds();
                f32::from(desk.size.width)
            })
        };
        set(true, cx)?;
        self.act(cx, |editor, window, cx| {
            editor.show_code(window, cx);
            editor.set_code_view(View::Split, window, cx);
        })?;
        self.settled(cx).await?;
        self.rest(cx).await?;
        let start = page(cx)?;
        self.act(cx, |editor, window, cx| editor.focus_code(window, cx))?;
        self.key("escape", cx).await?;
        for _ in 0..4 {
            self.key("tab", cx).await?;
            self.key("right", cx).await?;
            self.rest(cx).await?;
            if page(cx)? != start {
                break;
            }
        }
        let first = page(cx)?;
        ensure(
            (start - first - 60.7).abs() < 1.0,
            &format!("no Tab comes to the edge of the code: {start}, {first}"),
        )?;
        self.draw("edge-code", cx).await?;
        for (key, wide) in [
            ("alt-right", first),
            ("enter", first),
            ("end", 364.2),
            ("right", 364.2),
            ("home", 849.8),
            ("left", 849.8),
            ("right", 789.1),
        ] {
            self.key(key, cx).await?;
            self.rest(cx).await?;
            let now = page(cx)?;
            ensure(
                (now - wide).abs() < 1.5,
                &format!("{key} on the edge of the code: {now}, not {wide}"),
            )?;
        }
        self.act(cx, |editor, window, cx| editor.show_form(window, cx))?;
        set(false, cx)?;
        self.rest(cx).await
    }
}
