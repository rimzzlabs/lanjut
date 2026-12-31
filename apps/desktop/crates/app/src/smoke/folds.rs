//! The parts of the Content tab open and close under their heads.

use super::speed::{at, moved, press, release};
use super::*;

impl Smoke {
    /// A press that draws nothing itself.
    fn tap(&self, x: f32, y: f32, cx: &mut AsyncApp) -> Check {
        self.update(cx, |_, window, cx| {
            window.dispatch_event(press(at(x, y)), cx);
            window.dispatch_event(release(at(x, y)), cx);
        })
    }

    pub(super) async fn folds(&self, cx: &mut AsyncApp) -> Check {
        self.go(cx, |workspace, window, cx| {
            let id = workspace.library.read(cx).resumes()[0].id.clone();
            workspace.open(&id, window, cx);
        })?;
        self.rest(cx).await?;
        self.tap(1150.0, 120.0, cx)?;
        self.film("fold-open", 24, cx).await?;
        self.rest(cx).await?;
        ensure(
            self.act(cx, |editor, _, _| editor.part == Some(Part::Personal))?,
            "a press on its head does not open the part",
        )?;
        self.picture("fold-open-rest", cx)?;
        // Close it, and change the mind in the middle.
        self.tap(1150.0, 120.0, cx)?;
        self.film("fold-close", 7, cx).await?;
        self.tap(1150.0, 120.0, cx)?;
        self.film("fold-again", 14, cx).await?;
        self.rest(cx).await?;
        ensure(
            self.act(cx, |editor, _, _| editor.part == Some(Part::Personal))?,
            "a part does not open again while it closes",
        )?;
        // Another part closes this one.
        self.act(cx, |editor, _, cx| {
            let id = editor.resume().sections[1].id.clone();
            editor.show_part(Some(Part::Section(id)), cx);
        })?;
        self.film("fold-other", 24, cx).await?;
        self.rest(cx).await?;
        self.picture("fold-other-rest", cx)?;
        self.places(cx).await
    }

    fn hand(&self, event: gpui::PlatformInput, cx: &mut AsyncApp) -> Check {
        self.update(cx, |_, window, cx| {
            window.dispatch_event(event, cx);
            window.draw(cx).clear(cx);
        })
    }

    /// Both edges follow the pointer only while the button is down, wherever
    /// it comes up.
    async fn edges(&self, cx: &mut AsyncApp) -> Check {
        let left = |smoke: &Self, cx: &mut AsyncApp| {
            smoke.update(cx, |workspace, window, cx| {
                workspace.read(cx).sidebar_space(window)
            })
        };
        let right = |smoke: &Self, cx: &mut AsyncApp| {
            smoke.act(cx, |editor, window, _| {
                f32::from(window.viewport_size().width) - editor.panel_width(window)
            })
        };
        for (name, way) in [("sidebar", 60.0), ("panel", -60.0)] {
            let edge = |cx: &mut AsyncApp| {
                if name == "sidebar" {
                    left(self, cx)
                } else {
                    right(self, cx)
                }
            };
            let start = edge(cx)?;
            // Over the edge itself, the strip, the page, and outside.
            for (over, x, y) in [
                ("the edge", start + way, 500.0),
                ("the strip", start + way, -20.0),
                ("the page", 700.0, 500.0),
                ("nothing", -300.0, 1400.0),
            ] {
                let from = edge(cx)?;
                // Beside the middle of the edge: it must not jump there.
                self.hand(moved(at(from + 2.0, 500.0), false), cx)?;
                self.hand(press(at(from + 2.0, 500.0)), cx)?;
                ensure(
                    (edge(cx)? - from).abs() < 1.0,
                    &format!("the edge of the {name} jumped at the start"),
                )?;
                self.hand(moved(at(from + way / 2.0 + 2.0, 500.0), true), cx)?;
                let there = edge(cx)?;
                ensure(
                    (there - from - way / 2.0).abs() < 1.5 || there == start + way,
                    &format!("the edge of the {name} is not under the pointer: {there}"),
                )?;
                self.hand(moved(at(from + way + 2.0, 500.0), true), cx)?;
                let last = edge(cx)?;
                self.hand(release(at(x, y)), cx)?;
                self.hand(moved(at(start, 500.0), false), cx)?;
                self.hand(moved(at(500.0, 300.0), false), cx)?;
                self.rest(cx).await?;
                ensure(
                    edge(cx)? == last,
                    &format!("the {name} moves on after a release over {over}"),
                )?;
                // Twice on the edge brings the default back.
                self.hand(moved(at(last, 500.0), false), cx)?;
                let gpui::PlatformInput::MouseDown(mut twice) = press(at(last, 500.0)) else {
                    return Err("no press".into());
                };
                twice.click_count = 2;
                self.hand(gpui::PlatformInput::MouseDown(twice), cx)?;
                self.hand(release(at(last, 500.0)), cx)?;
                self.rest(cx).await?;
                ensure(
                    (edge(cx)? - start).abs() < 1.0,
                    &format!("a double click did not bring the {name} back"),
                )?;
            }
            // The release went somewhere else.
            self.hand(press(at(start, 500.0)), cx)?;
            self.hand(moved(at(start + way, 500.0), true), cx)?;
            let last = edge(cx)?;
            self.hand(moved(at(start, 500.0), false), cx)?;
            self.hand(moved(at(start, 500.0), true), cx)?;
            ensure(
                edge(cx)? == last && last != start,
                &format!("the {name} follows a pointer with no button"),
            )?;
            // Escape goes back.
            self.hand(press(at(last, 500.0)), cx)?;
            self.hand(moved(at(start, 500.0), true), cx)?;
            self.key("escape", cx).await?;
            self.hand(moved(at(start, 500.0), true), cx)?;
            self.rest(cx).await?;
            ensure(
                (edge(cx)? - last).abs() < 1.0,
                &format!("Escape did not take the {name} back"),
            )?;
            self.hand(release(at(start, 500.0)), cx)?;
        }
        Ok(())
    }

    /// The keys of the edge of the sidebar. They change it only while it has
    /// the focus, and each one is saved.
    async fn edge_keys(&self, cx: &mut AsyncApp) -> Check {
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

    /// A click on the grip of a section opens it, as one on its head does.
    async fn grips(&self, cx: &mut AsyncApp) -> Check {
        let left = self.act(cx, |editor, window, _| {
            f32::from(window.viewport_size().width) - editor.panel_width(window)
        })?;
        // The second section can move. The far end of its grip lies over the
        // icon.
        let (x, y) = (left + 25.0, 230.0);
        self.point_at(x, y, cx)?;
        self.rest(cx).await?;
        self.film("grip", 4, cx).await?;
        self.rest(cx).await?;
        self.picture("grip", cx)?;
        for open in [true, false] {
            self.tap(x, y, cx)?;
            self.rest(cx).await?;
            let is_open = self.act(cx, |editor, _, _| editor.part.is_some())?;
            ensure(is_open == open, "a click on the grip was lost")?;
        }
        Ok(())
    }

    /// The scrollbar of the panel comes with the wheel, and fades out at rest.
    async fn bars(&self, cx: &mut AsyncApp) -> Check {
        self.resize_both(WIDTH, 648, cx).await?;
        self.act(cx, |editor, _, cx| {
            editor.show_part(Some(crate::editor::Part::Personal), cx);
        })?;
        self.rest(cx).await?;
        let place = at(1300.0, 400.0);
        self.hand(moved(place, false), cx)?;
        self.hand(super::speed::wheel(place, -2.0), cx)?;
        self.film("bar-in", 10, cx).await?;
        self.film("bar-out", 60, cx).await?;
        self.resize_both(WIDTH, HEIGHT, cx).await?;
        self.act(cx, |editor, _, cx| editor.show_part(None, cx))?;
        self.rest(cx).await
    }

    fn point_at(&self, x: f32, y: f32, cx: &mut AsyncApp) -> Check {
        self.hand(moved(at(x, y), false), cx)?;
        self.hand(moved(at(x, y), false), cx)
    }

    /// The letters of the page change in steps during the drag, and each is
    /// drawn in its true size at rest.
    async fn drag_panel(&self, cx: &mut AsyncApp) -> Check {
        self.picture("panel-before", cx)?;
        let edge = self.act(cx, |editor, window, _| {
            f32::from(window.viewport_size().width) - editor.panel_width(window)
        })?;
        self.update(cx, |_, window, cx| {
            window.dispatch_event(moved(at(edge, 500.0), false), cx);
            window.dispatch_event(press(at(edge, 500.0)), cx);
        })?;
        for step in 0..8 {
            self.update(cx, |_, window, cx| {
                let x = edge - 11.0 * step as f32;
                window.dispatch_event(moved(at(x, 500.0), true), cx);
            })?;
            self.film(&format!("panel-drag-{step}"), 1, cx).await?;
        }
        self.rest(cx).await?;
        self.picture("panel-wide", cx)?;
        self.update(cx, |_, window, cx| {
            window.dispatch_event(moved(at(edge, 500.0), true), cx);
            window.dispatch_event(release(at(edge, 500.0)), cx);
        })?;
        self.rest(cx).await?;
        self.picture("panel-after", cx)
    }

    /// The pointer comes over something and leaves it again.
    async fn glow(&self, name: &str, x: f32, y: f32, cx: &mut AsyncApp) -> Check {
        for (way, place) in [("in", at(x, y)), ("out", at(700.0, 895.0))] {
            self.update(cx, |_, window, cx| {
                window.dispatch_event(moved(place, false), cx);
            })?;
            self.fade_film(&format!("glow-{name}-{way}"), 6, cx).await?;
        }
        self.rest(cx).await
    }

    /// Tabs and cards glide to their new places.
    async fn places(&self, cx: &mut AsyncApp) -> Check {
        for index in [1, 2] {
            self.go(cx, |workspace, window, cx| {
                let id = workspace.library.read(cx).resumes()[index].id.clone();
                workspace.open(&id, window, cx);
            })?;
            self.film(&format!("tab-{index}"), 14, cx).await?;
            self.rest(cx).await?;
        }
        self.glow("tab", 500.0, 74.0, cx).await?;
        self.glow("panel-tab", 1390.0, 74.0, cx).await?;
        self.act(cx, |editor, _, cx| {
            editor.show_tab(crate::editor::Tab::Styling, cx);
        })?;
        self.rest(cx).await?;
        // The ring and the number of a slider, and a page that changes its size.
        self.glow("slider", 1356.0, 386.0, cx).await?;
        self.click(1356.0, 386.0, cx).await?;
        self.fade_film("slider-held", 6, cx).await?;
        self.rest(cx).await?;
        self.drag_panel(cx).await?;
        self.edges(cx).await?;
        self.edge_keys(cx).await?;
        self.act(cx, |editor, _, cx| {
            editor.show_tab(crate::editor::Tab::Content, cx);
        })?;
        self.rest(cx).await?;
        self.grips(cx).await?;
        self.bars(cx).await?;
        self.act(cx, |editor, _, cx| {
            let ids: Vec<_> = editor.tabs.open.iter().map(|tab| tab.id.clone()).collect();
            cx.emit(crate::editor::EditorEvent::Move(
                ids[2].clone(),
                ids[0].clone(),
            ));
        })?;
        self.film("tab-move", 18, cx).await?;
        self.rest(cx).await?;
        self.act(cx, |editor, _, cx| {
            let id = editor.tabs.open[1].id.clone();
            cx.emit(crate::editor::EditorEvent::Close(id));
        })?;
        self.film("tab-close", 18, cx).await?;
        self.rest(cx).await?;
        let more = self.act(cx, |editor, _, _| editor.tabs.scroll.max_offset().x)?;
        ensure(more < px(1.0), "two short tabs can be scrolled")?;
        self.go(cx, |workspace, window, cx| workspace.close(window, cx))?;
        self.rest(cx).await?;
        for list in [false, true] {
            let name = if list { "rows" } else { "cards" };
            self.go(cx, |workspace, window, cx| {
                workspace
                    .library
                    .update(cx, |library, cx| library.set_list(list, window, cx));
            })?;
            self.rest(cx).await?;
            self.go(cx, |workspace, window, cx| {
                workspace.library.update(cx, |library, cx| {
                    library.set_by_name(!list, window, cx);
                });
            })?;
            self.fade_film(&format!("{name}-sort"), 24, cx).await?;
            self.rest(cx).await?;
            if list {
                self.glow("row", 900.0, 180.0, cx).await?;
            }
        }
        self.go(cx, |workspace, window, cx| {
            workspace.library.update(cx, |library, cx| {
                library.set_list(false, window, cx);
            });
        })?;
        self.rest(cx).await?;
        self.go(cx, |workspace, window, cx| {
            workspace.library.update(cx, |library, cx| {
                let resume = library.resumes()[0].clone();
                library.duplicate(&resume, window, cx);
            });
        })?;
        self.fade_film("cards-more", 24, cx).await?;
        self.rest(cx).await?;
        self.go(cx, |workspace, window, cx| {
            workspace.library.update(cx, |library, cx| {
                let resume = library.resumes()[0].clone();
                library.delete(&resume, window, cx);
            });
        })?;
        self.fade_film("cards-less", 24, cx).await?;
        self.rest(cx).await?;
        self.glides(cx).await
    }

    /// The tour of the templates brings its page back to the top, and a person
    /// who scrolls in the meantime keeps their place.
    async fn glides(&self, cx: &mut AsyncApp) -> Check {
        self.go(cx, |workspace, window, cx| {
            workspace.show_templates(window, cx)
        })?;
        self.rest(cx).await?;
        let gallery = self.update(cx, |workspace, _, cx| {
            let view = workspace.read(cx).templates.clone();
            view.map(|view| view.read(cx).gallery_scroll.clone())
        })?;
        let gallery = gallery.ok_or("the gallery is not there")?;
        let down = gpui::point(px(0.0), px(-900.0));
        let view = self.update(cx, |workspace, _, cx| {
            let view = workspace.read(cx).templates.as_ref();
            view.map(gpui::Entity::entity_id)
        })?;
        let view = view.ok_or("the gallery is not there")?;
        gallery.set_offset(down);
        self.rest(cx).await?;
        self.update(cx, |_, window, cx| {
            crate::glide::to(&gallery, 0.0, view, window, cx);
        })?;
        self.film("glide-stopped", 4, cx).await?;
        gallery.set_offset(down);
        self.rest(cx).await?;
        ensure(gallery.offset() == down, "a glide goes on over a scroll")?;
        self.go(cx, |workspace, window, cx| {
            workspace.start_tour(crate::tours::steps::Tour::Template, window, cx);
        })?;
        self.film("glide", 40, cx).await?;
        self.rest(cx).await?;
        ensure(gallery.offset().y == px(0.0), "the tour is not at the top")?;
        self.go(cx, |workspace, window, cx| workspace.end_tour(window, cx))?;
        self.rest(cx).await
    }
}
