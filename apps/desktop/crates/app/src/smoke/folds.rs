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
        self.act(cx, |editor, _, cx| {
            editor.show_tab(crate::editor::Tab::Content, cx);
        })?;
        self.rest(cx).await?;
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
