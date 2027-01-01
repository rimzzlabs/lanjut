//! `lanjut.exe --measure`: how long the frames of the common gestures take. A
//! gesture reaches the window as the events that Windows would send, and each
//! step is timed with the frame that it causes.

use gpui::{
    Modifiers, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, PlatformInput,
    Point, ScrollDelta, ScrollEvent, point,
};

use lanjut_core::sections::Order;

use super::*;
use crate::shell::BAR;
use crate::theme::Choice;
use crate::tours::steps::Tour;

/// How many résumés the library holds for the test.
const RESUMES: usize = 24;
/// The time that a frame may take on a 120 Hz screen.
const BUDGET: f32 = 8.0;

/// What the strip and the bar are higher than the bar of the web.
pub(super) const LOWER: f32 = STRIP + BAR - 52.0;

/// How much lower a place of the web app is in the window. The sidebar goes up
/// to the edge of the window, and its foot is the foot of the window.
fn lower(x: f32, y: f32) -> f32 {
    if x < 225.0 && y < 500.0 {
        0.0
    } else if y < 52.0 {
        STRIP + (BAR - 52.0) / 2.0
    } else {
        LOWER
    }
}

/// A place of the web app in the window.
pub(super) fn at(x: f32, y: f32) -> Point<Pixels> {
    point(px(x), px(y + lower(x, y)))
}

/// The other way round, for a measured place of the window.
pub(super) fn down(place: Point<Pixels>) -> f32 {
    let (x, y) = (f32::from(place.x), f32::from(place.y));
    let bar = y - lower(500.0, 0.0);
    if x < 225.0 && y < 500.0 {
        y
    } else if bar < 52.0 {
        bar
    } else {
        y - LOWER
    }
}

pub(super) fn wheel(position: Point<Pixels>, lines: f32) -> PlatformInput {
    PlatformInput::Scroll(ScrollEvent {
        position,
        delta: ScrollDelta::Lines(point(0.0, lines)),
        ..ScrollEvent::default()
    })
}

pub(super) fn press(position: Point<Pixels>) -> PlatformInput {
    PlatformInput::MouseDown(MouseDownEvent {
        button: MouseButton::Left,
        position,
        modifiers: Modifiers::default(),
        click_count: 1,
        first_mouse: false,
    })
}

pub(super) fn release(position: Point<Pixels>) -> PlatformInput {
    PlatformInput::MouseUp(MouseUpEvent {
        button: MouseButton::Left,
        position,
        modifiers: Modifiers::default(),
        click_count: 1,
    })
}

pub(super) fn moved(position: Point<Pixels>, pressed: bool) -> PlatformInput {
    PlatformInput::MouseMove(MouseMoveEvent {
        position,
        pressed_button: pressed.then_some(MouseButton::Left),
        modifiers: Modifiers::default(),
    })
}

impl Smoke {
    /// Runs one step of a gesture per frame, and prints the times.
    async fn gesture(
        &self,
        name: &str,
        frames: usize,
        cx: &mut AsyncApp,
        mut step: impl FnMut(usize, &Entity<Workspace>, &mut Window, &mut App),
    ) -> Check {
        // `--measure typing` draws the other gestures only as far as this one
        // needs them.
        let mut only = std::env::args().skip_while(|arg| arg != MEASURE).skip(1);
        let wanted = only.next().is_none_or(|part| name.contains(&part));
        let frames = if wanted { frames } else { frames.min(2) };
        let mut times = Vec::with_capacity(frames);
        let mut acts = 0.0;
        for frame in 0..frames {
            // What the frame puts off until it is drawn counts too.
            let start = Instant::now();
            self.update(cx, |workspace, window, cx| {
                step(frame, workspace, window, cx);
                if frame == 0 {
                    acts = start.elapsed().as_secs_f32() * 1000.0;
                }
                window.draw(cx).clear(cx);
            })?;
            times.push(start.elapsed().as_secs_f32() * 1000.0);
            cx.background_executor()
                .timer(Duration::from_millis(4))
                .await;
        }
        if !wanted {
            return Ok(());
        }
        let first = times[0];
        // Which frames were late, as the first ones of a motion often are.
        let slow: Vec<_> = (times.iter().enumerate())
            .filter(|(_, time)| **time > BUDGET)
            .map(|(at, time)| format!("{at}:{time:.0}"))
            .take(8)
            .collect();
        times.sort_by(f32::total_cmp);
        let part = |share: f32| times[((times.len() - 1) as f32 * share) as usize];
        let late = times.iter().filter(|time| **time > BUDGET).count();
        println!(
            "{name:<22} median {:>6.2}  p95 {:>6.2}  worst {:>6.2}  first {first:>6.2} (work {acts:>5.2}) ms  over {BUDGET} ms: {late}/{frames}  {}",
            part(0.5),
            part(0.95),
            part(1.0),
            slow.join(" "),
        );
        Ok(())
    }

    /// Starts a motion and draws its frames until it is over.
    async fn motion(
        &self,
        name: &str,
        cx: &mut AsyncApp,
        start: impl Fn(&mut Workspace, &mut Window, &mut Context<Workspace>),
    ) -> Check {
        self.gesture(name, 90, cx, |frame, workspace, window, cx| {
            if frame == 0 {
                workspace.update(cx, |workspace, cx| start(workspace, window, cx));
            }
        })
        .await?;
        self.rest(cx).await
    }

    async fn wheel_over(&self, name: &str, position: Point<Pixels>, cx: &mut AsyncApp) -> Check {
        self.gesture(name, 90, cx, |frame, _, window, cx| {
            if frame % 3 == 0 {
                let lines = if frame < 45 { -3.0 } else { 3.0 };
                window.dispatch_event(wheel(position, lines), cx);
            }
        })
        .await
    }

    async fn drag(&self, name: &str, from: f32, reach: f32, cx: &mut AsyncApp) -> Check {
        let start = at(from, 500.0);
        self.update(cx, |_, window, cx| {
            window.dispatch_event(moved(start, false), cx);
            window.dispatch_event(press(start), cx);
        })?;
        self.gesture(name, 60, cx, |frame, _, window, cx| {
            let share = 1.0 - (frame as f32 / 30.0 - 1.0).abs();
            window.dispatch_event(moved(at(from + reach * share, 500.0), true), cx);
        })
        .await?;
        self.update(cx, |_, window, cx| {
            window.dispatch_event(release(start), cx);
        })
    }

    async fn drag_a_tab(&self, cx: &mut AsyncApp) -> Check {
        let (left, width) = self.tab_box(0, cx)?;
        let start = at(left + width / 2.0, 74.0);
        self.update(cx, |_, window, cx| {
            window.dispatch_event(moved(start, false), cx);
            window.dispatch_event(press(start), cx);
            window.draw(cx).clear(cx);
        })?;
        self.gesture("drag of a tab", 90, cx, |frame, _, window, cx| {
            let share = 1.0 - (frame as f32 / 30.0 - 1.0).abs();
            let to = start + gpui::point(px(400.0 * share.max(0.0)), px(200.0));
            if frame < 60 {
                window.dispatch_event(moved(to, true), cx);
            } else if frame == 60 {
                window.dispatch_event(release(to), cx);
            }
        })
        .await
    }

    /// The blocks of a short and of a long résumé change their order, and the
    /// pages their look.
    async fn glide_pages(&self, editor: &Entity<Editor>, cx: &mut AsyncApp) -> Check {
        let before = self.now(cx)?;
        for (name, look, still, more) in [
            ("order, as it is", "look, as it is", "still, as it is", 0),
            ("order, long", "look, long", "still, long", 16),
        ] {
            self.update(cx, |_, window, cx| {
                editor.update(cx, |editor, cx| {
                    editor.change(window, cx, |resume| {
                        let work = resume
                            .sections
                            .iter_mut()
                            .find(|section| section.type_id == "experience");
                        let Some(work) = work else { return };
                        for index in 0..more {
                            let mut entry = work.entries[index % 3].clone();
                            entry.id = format!("{}-{index}", entry.id);
                            work.entries.push(entry);
                        }
                    });
                });
            })?;
            self.settled(cx).await?;
            let pages = self.update(cx, |_, _, cx| {
                editor.read(cx).preview().read(cx).page_count()
            })?;
            println!("{name}: {pages} pages");
            // The hidden window gets no frames for what moves by itself, and
            // the desk draws only when it is told to.
            let moves = |cx: &mut App| {
                let preview = editor.read(cx).preview().clone();
                if preview.read(cx).glides() {
                    preview.update(cx, |_, cx| cx.notify());
                }
            };
            // The same frames with nothing on its way.
            self.gesture(still, 80, cx, |_, _, _, cx| {
                let preview = editor.read(cx).preview().clone();
                preview.update(cx, |_, cx| cx.notify());
            })
            .await?;
            self.gesture(name, 80, cx, |frame, _, window, cx| {
                moves(cx);
                if frame % 20 == 0 {
                    let order = [Order::SkillsFirst, Order::ExperienceFirst][frame / 20 % 2];
                    editor.update(cx, |editor, cx| {
                        editor.change(window, cx, |resume| order.apply(resume));
                    });
                }
            })
            .await?;
            self.gesture(look, 80, cx, |frame, _, window, cx| {
                moves(cx);
                if frame % 40 == 0 {
                    let id = ["klasik", "ketat"][frame / 40 % 2];
                    editor.update(cx, |editor, cx| {
                        editor.change(window, cx, |resume| resume.template_id = id.into());
                    });
                }
            })
            .await?;
        }
        // What comes after this measures the résumé as it was.
        self.update(cx, |_, window, cx| {
            editor.update(cx, |editor, cx| {
                editor.change(window, cx, |resume| *resume = before);
            });
        })?;
        self.settled(cx).await
    }

    pub(super) async fn measure(&self, cx: &mut AsyncApp) -> Check {
        self.prepare(cx).await?;
        let store = Store::open(&self.folder).map_err(text)?;
        let languages = ["en", "id", "fr", "es", "de", "pt"];
        for index in 0..RESUMES {
            let mut resume = sample(languages[index % 6], &format!("Résumé {index}"));
            resume.template_id = Template::ALL[index % Template::ALL.len()].id().into();
            store
                .save_resume(&resume, None)
                .map_err(|_| "could not save")?;
        }
        let start = Instant::now();
        let first = self.update(cx, |workspace, window, cx| {
            workspace.update(cx, |workspace, cx| {
                workspace
                    .library
                    .update(cx, |library, cx| library.reload(cx));
            });
            window.draw(cx).clear(cx);
            workspace.read(cx).library.read(cx).resumes()[0].id.clone()
        })?;
        println!("library, first frame   {:?}", start.elapsed());
        self.draw("library", cx).await?;
        // A file that was just written is read again each time. The files of a
        // person are older than that.
        cx.background_executor()
            .timer(Duration::from_millis(2200))
            .await;
        self.update(cx, |workspace, _, cx| {
            workspace.update(cx, |workspace, cx| {
                workspace.library.update(cx, LibraryView::reload);
            });
        })?;
        self.wheel_over("library scroll", at(800.0, 500.0), cx)
            .await?;
        self.gesture("hover over cards", 60, cx, |frame, _, window, cx| {
            let x = 300.0 + 18.0 * frame as f32;
            window.dispatch_event(moved(at(x, 400.0), false), cx);
        })
        .await?;
        self.gesture("sidebar fold", 40, cx, |frame, workspace, _, cx| {
            if frame % 20 == 0 {
                workspace.update(cx, |workspace, cx| {
                    workspace.folded = !workspace.folded;
                    cx.notify();
                });
            }
        })
        .await?;
        let edge = self.update(cx, |workspace, window, cx| {
            workspace.read(cx).sidebar_space(window)
        })?;
        self.drag("sidebar drag", edge, 60.0, cx).await?;

        self.motion("dialog opens", cx, |workspace, window, cx| {
            workspace.library.update(cx, |library, cx| {
                let resume = library.resumes()[0].clone();
                library.ask_delete(&resume, window, cx);
            });
        })
        .await?;
        self.motion("dialog closes", cx, |_, window, cx| window.close_dialog(cx))
            .await?;
        self.motion("open a résumé", cx, |workspace, window, cx| {
            workspace.open(&first, window, cx);
        })
        .await?;
        self.motion("close a résumé", cx, |workspace, window, cx| {
            workspace.close(window, cx);
        })
        .await?;
        self.motion("open it again", cx, |workspace, window, cx| {
            workspace.open(&first, window, cx);
        })
        .await?;
        let editor = self.editor(cx)?;
        self.show_personal(&editor, "editor", cx).await?;
        self.wheel_over("preview scroll", at(600.0, 500.0), cx)
            .await?;
        self.wheel_over("panel scroll", at(1250.0, 500.0), cx)
            .await?;
        let input = self
            .first_name(&editor, cx)?
            .ok_or("the form has no first name")?;
        self.gesture("typing", 40, cx, |frame, _, window, cx| {
            let value = "Alexandria".chars().cycle().take(frame % 20 + 1);
            let value: String = value.collect();
            input.update(cx, |input, cx| input.replace_all(value, window, cx));
        })
        .await?;
        self.gesture("panel tab switch", 48, cx, |frame, _, _, cx| {
            if frame % 12 == 0 {
                let tab = Tab::ALL[frame / 12 % 4];
                editor.update(cx, |editor, cx| editor.show_tab(tab, cx));
            }
        })
        .await?;
        self.glide_pages(&editor, cx).await?;
        let edge = self.update(cx, |_, window, cx| {
            f32::from(window.viewport_size().width) - editor.read(cx).panel_width(window)
        })?;
        self.drag("panel drag", edge, -120.0, cx).await?;
        let ids: Vec<String> = self.update(cx, |workspace, _, cx| {
            let all = workspace.read(cx).library.read(cx).resumes();
            all.into_iter()
                .take(3)
                .map(|resume| resume.id.clone())
                .collect()
        })?;
        self.gesture(
            "résumé tab switch",
            60,
            cx,
            |frame, workspace, window, cx| {
                if frame % 10 == 0 {
                    // The first one is on the screen already.
                    let id = ids[(frame / 10 + 1) % ids.len()].clone();
                    workspace.update(cx, |workspace, cx| workspace.open(&id, window, cx));
                }
            },
        )
        .await?;
        self.drag_a_tab(cx).await?;
        for (name, choice) in [("to dark", Choice::Dark), ("to light", Choice::Light)] {
            self.motion(name, cx, |workspace, window, cx| {
                workspace.set_theme(choice, window, cx);
            })
            .await?;
        }
        self.motion("tour starts", cx, |workspace, window, cx| {
            workspace.start_tour(Tour::Editor, window, cx);
        })
        .await?;
        self.motion("tour goes on", cx, |workspace, window, cx| {
            workspace.move_tour(true, window, cx);
        })
        .await?;
        self.motion("tour ends", cx, |workspace, window, cx| {
            workspace.end_tour(window, cx);
        })
        .await?;
        self.update(cx, |workspace, window, cx| {
            workspace.update(cx, |workspace, cx| workspace.show_templates(window, cx));
        })?;
        self.draw("templates", cx).await?;
        self.wheel_over("template scroll", at(800.0, 500.0), cx)
            .await?;
        self.motion("templates to tracker", cx, |workspace, window, cx| {
            workspace.show_tracker(window, cx);
        })
        .await?;
        self.motion("tracker to library", cx, |workspace, window, cx| {
            workspace.close(window, cx);
        })
        .await?;
        // What a person does, before a pile that no one makes in one frame.
        self.motion("one toast", cx, |workspace, window, cx| {
            workspace.library.update(cx, |library, cx| {
                let resume = library.resumes()[0].clone();
                library.delete(&resume, window, cx);
            });
        })
        .await?;
        self.motion("three toasts", cx, |workspace, window, cx| {
            for _ in 0..3 {
                workspace.library.update(cx, |library, cx| {
                    let resume = library.resumes()[0].clone();
                    library.delete(&resume, window, cx);
                });
            }
        })
        .await?;
        self.gesture("toasts spread", 80, cx, |frame, _, window, cx| {
            if frame % 20 == 0 {
                let y = if frame % 40 == 0 { 847.0 } else { 400.0 };
                window.dispatch_event(moved(at(1200.0, y), false), cx);
            }
        })
        .await?;
        let folder = self.folder.clone();
        self.gesture("start", 300, cx, |frame, _, window, cx| {
            if frame == 0 {
                super::splash::start_in(folder.clone(), window, cx);
            }
        })
        .await
    }
}
