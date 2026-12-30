//! Tabs and rows that the pointer drags: the row itself moves, it never leaves
//! its list, and it lands in the place that it shows.

use gpui::{PlatformInput, point};

use lanjut_core::registry::SectionKind;

use super::speed::{at, down, moved, press, release};
use super::*;
use crate::editor::{EditorEvent, Tab};
use crate::theme::Choice;

/// The middle of the tabs, from the top of the page.
const ROW: f32 = 74.0;

impl Smoke {
    fn event(&self, event: PlatformInput, cx: &mut AsyncApp) -> Check {
        self.update(cx, |_, window, cx| {
            window.dispatch_event(event, cx);
            window.draw(cx).clear(cx);
        })
    }

    /// Presses and goes to the last place in some steps.
    fn carry(&self, from: (f32, f32), to: (f32, f32), cx: &mut AsyncApp) -> Check {
        self.event(moved(at(from.0, from.1), false), cx)?;
        self.event(press(at(from.0, from.1)), cx)?;
        for step in 1_u8..=5 {
            let share = f32::from(step) / 5.0;
            let x = (to.0 - from.0).mul_add(share, from.0);
            let y = (to.1 - from.1).mul_add(share, from.1);
            self.event(moved(at(x, y), true), cx)?;
        }
        Ok(())
    }

    fn let_down(&self, x: f32, y: f32, cx: &mut AsyncApp) -> Check {
        self.event(release(at(x, y)), cx)
    }

    fn tab_ids(&self, cx: &mut AsyncApp) -> Check<Vec<String>> {
        let tabs = self.open_tabs(cx)?;
        Ok(tabs.into_iter().map(|tab| tab.id).collect())
    }

    fn pulled(&self, cx: &mut AsyncApp) -> Check<Option<(f32, f32)>> {
        self.act(cx, |editor, _, _| editor.pulled())
    }

    fn middle_of(&self, index: usize, cx: &mut AsyncApp) -> Check<f32> {
        let (left, width) = self.tab_box(index, cx)?;
        Ok(left + width / 2.0)
    }

    async fn drag_tabs(&self, end: &str, cx: &mut AsyncApp) -> Check {
        let ids = self.tab_ids(cx)?;
        let shown = self.act(cx, |editor, _, _| editor.resume().id.clone())?;
        let first = self.middle_of(0, cx)?;
        let (second, wide) = self.tab_box(1, cx)?;
        // Far below the row, and past the middle of the next tab.
        self.carry((first, ROW), (second + wide, 700.0), cx)?;
        self.film(&format!("drag-tab-{end}"), 8, cx).await?;
        let (x, y) = self.pulled(cx)?.ok_or("the tab does not move")?;
        ensure(x > 5.0 && y == 0.0, "a tab leaves its row")?;
        ensure(self.tab_ids(cx)? == ids, "the order changes too early")?;
        self.let_down(second + wide, 700.0, cx)?;
        self.film(&format!("land-tab-{end}"), 8, cx).await?;
        self.rest(cx).await?;
        let now = self.tab_ids(cx)?;
        ensure(
            now[..2] == [ids[1].clone(), ids[0].clone()],
            "the tab did not land in the place that it showed",
        )?;
        // Far over the left end, and let go outside of the window.
        let last = now.len() - 1;
        let from = self.middle_of(last, cx)?;
        let (start, _) = self.tab_box(0, cx)?;
        let (own, _) = self.tab_box(last, cx)?;
        self.carry((from, ROW), (-600.0, -20.0), cx)?;
        let (x, y) = self.pulled(cx)?.ok_or("the tab does not move")?;
        ensure(
            (x - (start - own)).abs() < 1.5 && y == 0.0,
            &format!("the tab is {x} away, and the row starts at {}", start - own),
        )?;
        self.let_down(-600.0, -20.0, cx)?;
        self.rest(cx).await?;
        ensure(
            self.tab_ids(cx)?[0] == now[last],
            "the last tab is not first",
        )?;
        // And over the right end.
        let from = self.middle_of(0, cx)?;
        self.carry((from, ROW), (3000.0, 400.0), cx)?;
        self.let_down(3000.0, 400.0, cx)?;
        // At once the next one, before that one is home. It is the one that the
        // eye sees there.
        let from = self.middle_of(1, cx)?;
        self.carry((from, ROW), (0.0, ROW), cx)?;
        let id = self.act(cx, |editor, _, _| editor.pulled_id())?;
        self.let_down(0.0, ROW, cx)?;
        self.rest(cx).await?;
        let ids = self.tab_ids(cx)?;
        ensure(
            ids.last() == now.last(),
            "the first of two fast drags is lost",
        )?;
        ensure(
            ids.first() == id.as_ref(),
            "the second of two fast drags is lost",
        )?;
        let first = self.middle_of(0, cx)?;
        let (second, wide) = self.tab_box(1, cx)?;
        // Escape brings it back.
        self.carry((first, ROW), (second + wide, ROW), cx)?;
        self.key("escape", cx).await?;
        ensure(self.pulled(cx)?.is_none(), "Escape does not end the drag")?;
        self.event(moved(at(second + wide + 40.0, ROW), true), cx)?;
        self.let_down(second + wide + 40.0, ROW, cx)?;
        self.rest(cx).await?;
        ensure(
            self.tab_ids(cx)? == ids,
            "Escape does not bring the tab back",
        )?;
        ensure(
            self.act(cx, |editor, _, _| editor.resume().id.clone())? == shown,
            "a drag clicked a tab",
        )
    }

    async fn drag_more_tabs(&self, cx: &mut AsyncApp) -> Check {
        let ids = self.tab_ids(cx)?;
        let first = self.middle_of(0, cx)?;
        // Some pixels are no drag, and still a click.
        self.carry((first, ROW), (first + 3.0, ROW + 60.0), cx)?;
        ensure(self.pulled(cx)?.is_none(), "a small move drags a tab")?;
        self.event(moved(at(first + 3.0, ROW), true), cx)?;
        self.let_down(first + 3.0, ROW, cx)?;
        self.rest(cx).await?;
        ensure(
            self.act(cx, |editor, _, _| editor.resume().id.clone())? == ids[0],
            "a press with a small move does not open the tab",
        )?;
        // Nothing moves while a name is edited.
        self.act(cx, |editor, window, cx| {
            let id = editor.resume().id.clone();
            editor.start_rename(&id, window, cx);
        })?;
        self.still(cx).await?;
        let from = self.middle_of(1, cx)?;
        self.carry((from, ROW), (from + 90.0, ROW), cx)?;
        ensure(self.pulled(cx)?.is_none(), "a tab moves during a rename")?;
        self.let_down(from + 90.0, ROW, cx)?;
        // A hidden window has no focus to lose, so the field would stay.
        self.act(cx, |editor, window, cx| {
            editor.end_rename(false, window, cx)
        })?;
        self.rest(cx).await?;
        // The tab closes under the pointer.
        let last = self.tab_ids(cx)?.len() - 1;
        let from = self.middle_of(last, cx)?;
        self.carry((from, ROW), (from - 60.0, ROW), cx)?;
        let id = self.tab_ids(cx)?[last].clone();
        self.act(cx, |_, _, cx| cx.emit(EditorEvent::Close(id.clone())))?;
        self.still(cx).await?;
        ensure(self.pulled(cx)?.is_none(), "a tab that is gone still moves")?;
        self.let_down(from - 60.0, ROW, cx)?;
        self.rest(cx).await
    }

    /// A row of tabs with more of them than room goes on by itself.
    async fn drag_long_row(&self, cx: &mut AsyncApp) -> Check {
        for _ in 0..7 {
            let id = self.tab_ids(cx)?[0].clone();
            self.act(cx, |_, _, cx| cx.emit(EditorEvent::Duplicate(id)))?;
            self.still(cx).await?;
        }
        self.rest(cx).await?;
        self.act(cx, |editor, _, _| {
            let x = gpui::px(0.0);
            editor.tabs.scroll.set_offset(gpui::point(x, x));
        })?;
        self.rest(cx).await?;
        let ids = self.tab_ids(cx)?;
        let from = self.middle_of(0, cx)?;
        self.carry((from, ROW), (3000.0, 500.0), cx)?;
        self.film("drag-row", 6, cx).await?;
        for _ in 0..400 {
            self.update(cx, |_, window, cx| {
                window.refresh();
                window.draw(cx).clear(cx);
            })?;
            cx.background_executor()
                .timer(Duration::from_millis(8))
                .await;
            let done = self.act(cx, |editor, _, _| {
                let scroll = &editor.tabs.scroll;
                scroll.offset().x <= -scroll.max_offset().x + gpui::px(1.0)
            })?;
            if done {
                break;
            }
        }
        self.still(cx).await?;
        self.picture("drag-row-end", cx)?;
        self.let_down(3000.0, 500.0, cx)?;
        self.rest(cx).await?;
        self.picture("drag-row-rest", cx)?;
        ensure(
            self.tab_ids(cx)?.last() == ids.first(),
            "the row does not go on to its end",
        )
    }

    fn section_ids(&self, cx: &mut AsyncApp) -> Check<Vec<String>> {
        self.act(cx, |editor, _, _| {
            let sections = &editor.resume().sections;
            sections.iter().map(|section| section.id.clone()).collect()
        })
    }

    async fn drag_sections(&self, end: &str, cx: &mut AsyncApp) -> Check {
        self.act(cx, |editor, _, cx| {
            editor.show_tab(Tab::Content, cx);
            editor.show_part(None, cx);
        })?;
        self.rest(cx).await?;
        let left = self.act(cx, |editor, window, _| {
            f32::from(window.viewport_size().width) - editor.panel_width(window)
        })?;
        let ids = self.section_ids(cx)?;
        // The first one that can move is under the summary.
        self.carry((left + 9.0, 230.0), (left - 500.0, 300.0), cx)?;
        self.film(&format!("drag-section-{end}"), 8, cx).await?;
        let (x, y) = self.pulled(cx)?.ok_or("the section does not move")?;
        ensure(
            x == 0.0 && (y - 70.0).abs() < 1.0,
            "it is not at the pointer",
        )?;
        self.let_down(left - 500.0, 300.0, cx)?;
        self.film(&format!("land-section-{end}"), 8, cx).await?;
        self.rest(cx).await?;
        let now = self.section_ids(cx)?;
        ensure(
            now[1] == ids[2] && now[2] == ids[1],
            "the section did not land in the place that it showed",
        )?;
        // Over the start of the list: it stops under the summary.
        self.carry((left + 9.0, 285.0), (left + 9.0, -900.0), cx)?;
        self.still(cx).await?;
        let (_, y) = self.pulled(cx)?.ok_or("the section does not move")?;
        ensure((y + 55.0).abs() < 1.5, "a section leaves its list")?;
        self.let_down(left + 9.0, -900.0, cx)?;
        self.rest(cx).await?;
        ensure(self.section_ids(cx)? == ids, "the section is not back")
    }

    fn entry_ids(&self, kind: SectionKind, cx: &mut AsyncApp) -> Check<Vec<String>> {
        self.act(cx, |editor, _, _| {
            let sections = editor.resume().sections.iter();
            let own = sections.filter(|section| section.kind() == Some(kind));
            let entries = own.flat_map(|section| section.entries.iter());
            entries.map(|entry| entry.id.clone()).collect()
        })
    }

    fn open_section(&self, kind: SectionKind, cx: &mut AsyncApp) -> Check<String> {
        self.act(cx, |editor, _, cx| {
            let sections = &editor.resume().sections;
            let own = sections.iter().find(|section| section.kind() == Some(kind));
            let id = own.map(|section| section.id.clone()).unwrap_or_default();
            editor.show_part(Some(Part::Section(id.clone())), cx);
            id
        })
    }

    /// A skill, a language, and a certificate take the place of the next one.
    async fn drag_entries(&self, kind: SectionKind, cx: &mut AsyncApp) -> Check {
        let name = format!("{kind:?}").to_lowercase();
        self.open_section(kind, cx)?;
        self.rest(cx).await?;
        let left = self.act(cx, |editor, window, _| {
            f32::from(window.viewport_size().width) - editor.panel_width(window)
        })?;
        let ids = self.entry_ids(kind, cx)?;
        ensure(ids.len() > 1, &format!("{name} has one entry only"))?;
        // The fields and the buttons of the section are over its rows.
        let ends = |smoke: &Self, cx: &mut AsyncApp| {
            smoke.act(cx, |editor, _, _| {
                (editor.row_middle(&ids[0]), editor.row_middle(&ids[1]))
            })
        };
        let (Some(first), Some(next)) = ends(self, cx)? else {
            return Err(format!("{name} shows no entry"));
        };
        let middle = down(point(px(left), px(first)));
        let (x, y) = (left + 32.0, middle);
        // The grip of a certificate is beside its first field.
        let y = if kind == SectionKind::Certifications {
            let top = self.act(cx, |editor, _, _| editor.row_top(&ids[0]))?;
            down(point(px(left), px(top.unwrap_or_default()))) + 48.0
        } else {
            y
        };
        let way = next - first;
        self.carry((x, y), (x + 200.0, y + way), cx)?;
        self.film(&format!("drag-{name}"), 6, cx).await?;
        ensure(self.pulled(cx)?.is_some(), &format!("{name} does not move"))?;
        self.let_down(x + 200.0, y + way, cx)?;
        self.film(&format!("land-{name}"), 6, cx).await?;
        self.rest(cx).await?;
        let now = self.entry_ids(kind, cx)?;
        ensure(
            now[0] == ids[1] && now[1] == ids[0],
            &format!("{name} did not land in the place that it showed"),
        )
    }

    /// The row is where the pointer took it, in this frame.
    fn is_under(&self, id: &str, top: f32, cx: &mut AsyncApp) -> Check {
        let seen = self.act(cx, |editor, _, _| editor.row_top(id))?;
        let seen = seen.ok_or("the row is not drawn")?;
        ensure(
            (seen - top).abs() < 1.0,
            &format!("the row is at {seen} and the pointer holds it at {top}"),
        )
    }

    /// Skills goes to the first place and back, with its form open, at the end
    /// of a list that scrolls.
    async fn drag_open_section(&self, cx: &mut AsyncApp) -> Check {
        self.resize_both(WIDTH, 648, cx).await?;
        let id = self.open_section(SectionKind::Skills, cx)?;
        self.rest(cx).await?;
        self.act(cx, |editor, _, cx| {
            let most = editor.panel_scroll.max_offset();
            editor.panel_scroll.set_offset(point(px(0.0), -most.y));
            cx.notify();
        })?;
        self.rest(cx).await?;
        self.act(cx, |editor, _, cx| {
            // Its head must show to be taken.
            let top = editor.row_top(&id).unwrap_or_default();
            let mut offset = editor.panel_scroll.offset();
            offset.y = (offset.y + px((220.0 - top).max(0.0))).min(px(0.0));
            editor.panel_scroll.set_offset(offset);
            cx.notify();
        })?;
        self.rest(cx).await?;
        self.picture("drag-open-before", cx)?;
        let ids = self.section_ids(cx)?;
        let place = |ids: &[String]| ids.iter().position(|other| *other == id);
        let before = place(&ids);
        let left = self.act(cx, |editor, window, _| {
            f32::from(window.viewport_size().width) - editor.panel_width(window)
        })?;
        let top = self.act(cx, |editor, _, _| editor.row_top(&id))?;
        let top = top.ok_or("Skills is not in the window")?;
        let x = left + 24.0;
        let window_at = |y: f32| point(px(x), px(y));
        self.event(moved(window_at(top + 27.0), false), cx)?;
        self.event(press(window_at(top + 27.0)), cx)?;
        for step in 1..=12_u8 {
            let by = -4.0 * f32::from(step);
            self.event(moved(window_at(top + 27.0 + by), true), cx)?;
            // The first 8 px can still be a click.
            if step > 2 {
                self.is_under(&id, top + by, cx)?;
            }
        }
        self.film("drag-open", 8, cx).await?;
        self.is_under(&id, top - 48.0, cx)?;
        // At the upper end the list goes on by itself, to the first place.
        self.event(moved(window_at(130.0), true), cx)?;
        for _ in 0..300 {
            self.still(cx).await?;
            let at_top = self.act(cx, |editor, _, _| {
                editor.panel_scroll.offset().y >= px(-0.5)
            })?;
            if at_top {
                break;
            }
        }
        self.event(moved(window_at(100.0), true), cx)?;
        self.still(cx).await?;
        self.picture("drag-open-top", cx)?;
        self.event(release(window_at(100.0)), cx)?;
        self.film("land-open", 8, cx).await?;
        self.rest(cx).await?;
        self.picture("drag-open-rest", cx)?;
        let now = place(&self.section_ids(cx)?);
        ensure(now == Some(1), &format!("Skills is at {now:?}"))?;
        // And back to the end.
        let top = self.act(cx, |editor, _, _| editor.row_top(&id))?;
        let top = top.ok_or("Skills is not in the window")?;
        self.event(moved(window_at(top + 27.0), false), cx)?;
        self.event(press(window_at(top + 27.0)), cx)?;
        self.event(moved(window_at(top + 47.0), true), cx)?;
        self.is_under(&id, top + 20.0, cx)?;
        for _ in 0..300 {
            self.event(moved(window_at(600.0), true), cx)?;
            self.still(cx).await?;
            let over = self.act(cx, |editor, _, _| {
                let ids = editor.resume().sections.iter();
                let ids = editor.drawn_order(ids.map(|section| section.id.clone()).collect());
                place(&ids)
            })?;
            if over >= before {
                break;
            }
        }
        let over = self.act(cx, |editor, _, _| {
            let ids = editor.resume().sections.iter();
            let ids = editor.drawn_order(ids.map(|section| section.id.clone()).collect());
            place(&ids)
        })?;
        self.event(release(window_at(600.0)), cx)?;
        self.rest(cx).await?;
        self.picture("drag-open-back", cx)?;
        let now = place(&self.section_ids(cx)?);
        ensure(
            now == over && now >= before,
            &format!("Skills is at {now:?} and not at {before:?}"),
        )?;
        self.resize_both(WIDTH, HEIGHT, cx).await
    }

    pub(super) async fn drags(&self, cx: &mut AsyncApp) -> Check {
        self.open_sample(cx).await?;
        let ids = self.update(cx, |workspace, _, cx| {
            let resumes = workspace.read(cx).library.read(cx).resumes();
            let ids = resumes.iter().map(|resume| resume.id.clone());
            ids.collect::<Vec<_>>()
        })?;
        for id in &ids {
            self.go_to(id, cx)?;
            self.still(cx).await?;
        }
        for (choice, end) in [(Choice::Dark, "dark"), (Choice::Light, "light")] {
            self.update(cx, |workspace, window, cx| {
                workspace.update(cx, |workspace, cx| {
                    workspace.set_theme(choice, window, cx);
                });
            })?;
            self.film(&format!("theme-{end}"), 16, cx).await?;
            self.rest(cx).await?;
            self.drag_tabs(end, cx).await?;
            self.drag_sections(end, cx).await?;
        }
        self.row_presses(cx).await?;
        self.drag_open_section(cx).await?;
        for kind in [
            SectionKind::Skills,
            SectionKind::Languages,
            SectionKind::Certifications,
        ] {
            self.drag_entries(kind, cx).await?;
        }
        self.drag_more_tabs(cx).await?;
        self.drag_long_row(cx).await
    }
}
