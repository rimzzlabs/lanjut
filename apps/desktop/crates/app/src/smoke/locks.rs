//! Two running copies of the app on one data folder. This program is the
//! first, and it starts the second one, hidden too. They wait for each other
//! through empty files, and check what each of them shows.

use std::process::{Child, Command};

use gpui_component::input::Undo as InputUndo;

use super::*;
use crate::profiles::{EditHere, Mode, ProfileForm};

/// The name of the second program's part. It never runs by itself.
pub const SECOND: &str = "second-window";
pub const FOLDER: &str = "--smoke-folder=";
/// The other window gives an item up at once, or loses it after two seconds.
const HANDOVER: Duration = Duration::from_secs(4);

/// Stops the second program if the first one fails.
pub(super) struct Second(pub Child);

impl Drop for Second {
    fn drop(&mut self) {
        _ = self.0.kill();
        _ = self.0.wait();
    }
}

impl Smoke {
    pub(super) fn signal(&self, name: &str) -> PathBuf {
        self.folder.join(format!("signal-{name}"))
    }

    pub(super) fn say(&self, name: &str) -> Check {
        std::fs::write(self.signal(name), "").map_err(text)
    }

    pub(super) async fn hear(&self, name: &str, cx: &mut AsyncApp) -> Check {
        for _ in 0..1500 {
            if self.signal(name).exists() {
                return Ok(());
            }
            if self.signal("failed").exists() {
                return Err(format!("the other program failed before {name}"));
            }
            cx.background_executor()
                .timer(Duration::from_millis(20))
                .await;
        }
        Err(format!("the other program never said {name}"))
    }

    pub(super) async fn until(
        &self,
        what: &str,
        cx: &mut AsyncApp,
        holds: impl Fn(&Self, &mut AsyncApp) -> Check<bool>,
    ) -> Check {
        let start = Instant::now();
        while start.elapsed() < HANDOVER {
            if holds(self, cx)? {
                return Ok(());
            }
            cx.background_executor()
                .timer(Duration::from_millis(20))
                .await;
        }
        Err(what.into())
    }

    pub(super) fn is_frozen(&self, cx: &mut AsyncApp) -> Check<bool> {
        let editor = self.editor(cx)?;
        self.update(cx, |_, _, cx| editor.read(cx).is_frozen())
    }

    fn shown_name(&self, cx: &mut AsyncApp) -> Check<String> {
        let editor = self.editor(cx)?;
        self.update(cx, |_, _, cx| {
            let fields = &editor.read(cx).resume().header.fields;
            fields.plain("firstName").to_owned()
        })
    }

    pub(super) fn name_here(&self, name: &str, cx: &mut AsyncApp) -> Check {
        let editor = self.editor(cx)?;
        self.update(cx, |_, window, cx| {
            editor.update(cx, |editor, cx| {
                editor.change(window, cx, |resume| {
                    resume.header.fields.set_plain("firstName", name);
                });
            });
        })
    }

    pub(super) fn edit_here(&self, cx: &mut AsyncApp) -> Check {
        let editor = self.editor(cx)?;
        self.update(cx, |_, _, cx| {
            editor.update(cx, |_, cx| cx.emit(EditorEvent::EditHere));
        })
    }

    pub(super) fn watch(&self, cx: &mut AsyncApp) -> Check {
        self.update(cx, |workspace, window, cx| {
            workspace.update(cx, |_, cx| Workspace::watch_windows(window, cx));
        })
    }

    pub(super) async fn locks(&self, cx: &mut AsyncApp) -> Check {
        self.watch(cx)?;
        let id = self.open_id(cx)?;
        self.name_here("First", cx)?;
        self.settle_here(cx)?;
        std::fs::write(self.folder.join("signal-id"), &id).map_err(text)?;
        let mut program = Command::new(std::env::current_exe().map_err(text)?);
        program.arg(format!("{SMOKE}={SECOND}"));
        program.arg(format!("{FOLDER}{}", self.folder.display()));
        program.args(std::env::args().filter(|argument| argument.starts_with(PICTURES)));
        let mut second = Second(program.spawn().map_err(text)?);

        // It types, and the other window takes the résumé at once.
        self.hear("frozen", cx).await?;
        let editor = self.editor(cx)?;
        self.show_personal(&editor, "lock-typing", cx).await?;
        self.type_text(&editor, "Typed", cx)?;
        self.say("typed")?;
        self.hear("took", cx).await?;
        self.draw("lock-lost", cx).await?;
        ensure(
            self.is_frozen(cx)? && self.shown_name(cx)? == "Typed",
            "the first window did not freeze with what it showed",
        )?;
        // The field had the keyboard. No key reaches the résumé now.
        self.key("x", cx).await?;
        self.name_here("Mine", cx)?;
        self.update(cx, |_, window, cx| {
            window.dispatch_action(Box::new(InputUndo), cx);
            editor.update(cx, |editor, cx| editor.undo(window, cx));
        })?;
        ensure(
            self.shown_name(cx)? == "Typed" && !self.asks(cx)?,
            "a frozen résumé changed",
        )?;
        let other = self.other_tab(&id, cx)?;
        self.go_to(&other, cx)?;
        ensure(!self.is_frozen(cx)?, "another tab is frozen too")?;
        self.go_to(&id, cx)?;
        ensure(
            self.is_frozen(cx)? && self.shown_name(cx)? == "Theirs",
            "the way back to a frozen résumé is not its stored copy",
        )?;
        self.say("tabs")?;

        // The other window goes away from the résumé.
        self.hear("closed", cx).await?;
        self.until(
            "the list did not follow the other window",
            cx,
            |this, cx| {
                this.update(cx, |workspace, _, cx| {
                    let library = workspace.read(cx).library.read(cx);
                    let mut all = library.library().resumes.iter();
                    all.any(|resume| resume.title == "Named there")
                })
            },
        )
        .await?;
        ensure(self.is_frozen(cx)?, "the résumé unlocked by itself")?;
        self.edit_here(cx)?;
        self.until("a free résumé did not unlock", cx, |this, cx| {
            Ok(!this.is_frozen(cx)?)
        })
        .await?;
        self.name_here("Back", cx)?;
        self.settle_here(cx)?;
        let saved = self.on_disk(&id)?.ok_or("the résumé is not on disk")?;
        ensure(
            saved.header.fields.plain("firstName") == "Back" && !self.asks(cx)?,
            "the first window cannot save again",
        )?;
        self.profile_locks(cx).await?;
        self.untouched(&id, cx).await?;

        for _ in 0..500 {
            if let Some(done) = second.0.try_wait().map_err(text)? {
                return ensure(done.success(), "the second program failed");
            }
            cx.background_executor()
                .timer(Duration::from_millis(20))
                .await;
        }
        Err("the second program did not end".into())
    }

    pub(super) fn settle_here(&self, cx: &mut AsyncApp) -> Check {
        self.update(cx, |workspace, _, cx| {
            workspace.update(cx, |workspace, cx| workspace.settle(cx));
        })
    }

    pub(super) fn open_profile(&self, cx: &mut AsyncApp) -> Check<Entity<ProfileForm>> {
        self.update(cx, |workspace, window, cx| {
            workspace.update(cx, |workspace, cx| {
                workspace.show_profile(Mode::Active, window, cx);
                match &workspace.sheet {
                    Some(Sheet::Profile(form)) => Some(form.clone()),
                    _ => None,
                }
            })
        })?
        .ok_or_else(|| "the profile did not open".into())
    }

    fn profile_name(&self, form: &Entity<ProfileForm>, cx: &mut AsyncApp) -> Check<(bool, String)> {
        self.update(cx, |_, _, cx| {
            let fields = form.read(cx).fields.read(cx);
            let name = fields.resume().header.fields.plain("firstName");
            (fields.is_frozen(), name.to_owned())
        })
    }

    pub(super) fn name_profile(
        &self,
        form: &Entity<ProfileForm>,
        name: &str,
        cx: &mut AsyncApp,
    ) -> Check {
        self.update(cx, |_, window, cx| {
            let fields = form.read(cx).fields.clone();
            fields.update(cx, |fields, cx| {
                fields.change(window, cx, |resume| {
                    resume.header.fields.set_plain("firstName", name);
                });
            });
        })
    }

    async fn profile_locks(&self, cx: &mut AsyncApp) -> Check {
        let form = self.open_profile(cx)?;
        self.name_profile(&form, "Owner", cx)?;
        self.say("profile")?;
        self.hear("profile-took", cx).await?;
        self.draw("lock-profile-lost", cx).await?;
        ensure(
            self.profile_name(&form, cx)? == (true, "Owner".into()),
            "the profile did not freeze with what it showed",
        )?;
        self.update(cx, |_, _, cx| form.update(cx, |_, cx| cx.emit(EditHere)))?;
        self.until("the profile did not come back", cx, |this, cx| {
            Ok(this.profile_name(&form, cx)? == (false, "Second".into()))
        })
        .await?;
        self.say("end")
    }

    fn close_sheet(&self, cx: &mut AsyncApp) -> Check {
        self.update(cx, |workspace, window, cx| {
            workspace.update(cx, |workspace, cx| workspace.close_sheet(window, cx));
        })
    }

    fn profile_on_disk(&self, cx: &mut AsyncApp) -> Check<String> {
        let id = self.update(cx, |workspace, _, cx| {
            let library = workspace.read(cx).library.read(cx);
            library.active().map(|profile| profile.id.clone())
        })?;
        let store = Store::open(&self.folder).map_err(text)?;
        let stored = store.read_profile(&id.ok_or("no profile is active")?);
        let stored = stored.map_err(|_| "the profile cannot be read")?;
        let stored = stored.ok_or("the profile is not on disk")?;
        Ok(stored.header.fields.plain("firstName").to_owned())
    }

    /// This window holds a profile and a résumé, and changes nothing in them.
    /// It has the paste dialog open as the résumé goes.
    async fn untouched(&self, id: &str, cx: &mut AsyncApp) -> Check {
        self.close_sheet(cx)?;
        self.open_profile(cx)?;
        let editor = self.editor(cx)?;
        let name = self.shown_name(cx)?;
        let input = self.update(cx, |_, window, cx| {
            crate::toast::check::clear(window, cx);
            editor.update(cx, |editor, cx| editor.ask_paste(window, cx))
        })?;
        let pasted = lanjut_core::yaml::to_yaml(&lanjut_core::model::sample("en", "Pasted"));
        self.update(cx, |_, window, cx| {
            input.update(cx, |input, cx| input.replace_all(pasted, window, cx));
        })?;
        self.still(cx).await?;
        // Replace has the keyboard before the résumé goes.
        self.update(cx, |_, window, cx| {
            input.focus_handle(cx).focus(window, cx);
            window.focus_next(cx);
        })?;
        self.say("untouched")?;
        self.hear("untouched-took", cx).await?;
        self.draw("lock-paste", cx).await?;
        self.key("enter", cx).await?;
        self.still(cx).await?;
        let noted = self.update(cx, |_, _, cx| crate::toast::check::count(cx))?;
        let (asks, shown) = (self.asks(cx)?, self.shown_name(cx)?);
        ensure(
            asks && noted == 0 && shown == name,
            &format!("a paste into a frozen résumé: {asks}, {noted}, {shown}, not {name}"),
        )?;
        self.update(cx, |_, window, cx| window.close_dialog(cx))?;
        self.close_sheet(cx)?;
        let saved = self.on_disk(id)?.ok_or("the résumé is not on disk")?;
        ensure(
            saved.header.fields.plain("firstName") == "Typed there",
            "the first window wrote over the second",
        )
    }

    /// The second window takes both, and types.
    async fn take_untouched(&self, id: &str, cx: &mut AsyncApp) -> Check {
        self.hear("untouched", cx).await?;
        self.go_to(id, cx)?;
        let form = self.open_profile(cx)?;
        self.still(cx).await?;
        ensure(
            self.is_frozen(cx)? && self.profile_name(&form, cx)?.0,
            "the second window can edit what the first one has open",
        )?;
        self.update(cx, |_, _, cx| form.update(cx, |_, cx| cx.emit(EditHere)))?;
        self.edit_here(cx)?;
        self.until("an untouched profile did not come over", cx, |this, cx| {
            let is_free = !this.profile_name(&form, cx)?.0;
            Ok(is_free && !this.is_frozen(cx)?)
        })
        .await?;
        self.name_profile(&form, "Kept", cx)?;
        self.close_sheet(cx)?;
        ensure(
            self.profile_on_disk(cx)? == "Kept",
            "a profile that came over does not save",
        )?;
        self.name_here("Typed there", cx)?;
        self.settle_here(cx)?;
        let saved = self.on_disk(id)?.ok_or("the résumé is not on disk")?;
        ensure(
            saved.header.fields.plain("firstName") == "Typed there",
            "a résumé that came over does not save",
        )?;
        self.say("untouched-took")
    }

    /// What the second program does.
    pub(super) async fn second(&self, cx: &mut AsyncApp) -> Check {
        let done = self.second_steps(cx).await;
        if done.is_err() {
            self.say("failed")?;
        }
        done
    }

    async fn second_steps(&self, cx: &mut AsyncApp) -> Check {
        self.watch(cx)?;
        let id = std::fs::read_to_string(self.signal("id")).map_err(text)?;
        self.go_to(&id, cx)?;
        self.draw("lock-frozen", cx).await?;
        self.name_here("Never", cx)?;
        ensure(
            self.is_frozen(cx)? && self.shown_name(cx)? == "First",
            "the second window can edit a résumé that is open in the first",
        )?;
        self.say("frozen")?;
        self.hear("typed", cx).await?;
        self.edit_here(cx)?;
        self.until("the handover did not come", cx, |this, cx| {
            Ok(!this.is_frozen(cx)?)
        })
        .await?;
        ensure(
            self.shown_name(cx)? == "Typed" && !self.asks(cx)?,
            "the handover lost what the first window typed last",
        )?;
        self.name_here("Theirs", cx)?;
        self.settle_here(cx)?;
        self.say("took")?;

        self.hear("tabs", cx).await?;
        let other = self.update(cx, |workspace, window, cx| {
            workspace.update(cx, |workspace, cx| {
                workspace.close(window, cx);
                let all = workspace.library.read(cx).resumes();
                workspace.save_tabs();
                let shown = workspace.store.settings()["openTabs"].clone();
                let other = all.iter().map(|resume| resume.id.clone());
                let other = other
                    .filter(|other| *other != id)
                    .find(|other| shown.to_string().contains(other.as_str()));
                if let Some(other) = &other {
                    workspace.rename(other, "Named there", window, cx);
                }
                other
            })
        })?;
        other.ok_or("the first window has no other tab")?;
        // The lock goes with the next look around.
        cx.background_executor()
            .timer(Duration::from_millis(500))
            .await;
        self.say("closed")?;

        self.hear("profile", cx).await?;
        let form = self.open_profile(cx)?;
        self.draw("lock-profile", cx).await?;
        ensure(
            self.profile_name(&form, cx)?.0,
            "the second window can edit a profile that is open in the first",
        )?;
        self.update(cx, |_, _, cx| form.update(cx, |_, cx| cx.emit(EditHere)))?;
        self.until("the profile did not come over", cx, |this, cx| {
            Ok(this.profile_name(&form, cx)? == (false, "Owner".into()))
        })
        .await?;
        self.name_profile(&form, "Second", cx)?;
        self.update(cx, |_, window, cx| {
            form.update(cx, |form, cx| form.leave(window, cx));
        })?;
        self.say("profile-took")?;
        self.hear("end", cx).await?;
        self.close_sheet(cx)?;
        self.take_untouched(&id, cx).await
    }
}
