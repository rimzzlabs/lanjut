//! The note about the older Lanjut in an empty library. The folder is an
//! invented one: no test looks at the real one.

use std::cell::RefCell;
use std::rc::Rc;

use gpui::Bounds;
use lanjut_core::backup::Profile;
use lanjut_core::words::{LANGUAGES, set_language};

use super::*;
use crate::bar::Buttons;
use crate::feedback::outside;
use crate::old_lanjut;

pub const PART: &str = "old-note";

/// The usual window, and the smallest one with its frame.
const SIZES: [(&str, i32, i32); 2] = [("wide", WIDTH, HEIGHT), ("small", 916, 608)];

impl Smoke {
    fn says_old(&self, cx: &mut AsyncApp) -> Check<bool> {
        self.update(cx, |workspace, _, cx| {
            workspace.read(cx).library.read(cx).says_old(cx)
        })
    }

    fn reload_library(&self, cx: &mut AsyncApp) -> Check {
        self.update(cx, |workspace, _, cx| {
            let library = workspace.read(cx).library.clone();
            library.update(cx, |library, cx| library.reload(cx));
        })
    }

    fn button(&self, id: &str, cx: &mut AsyncApp) -> Check<Option<Bounds<gpui::Pixels>>> {
        self.update(cx, |_, _, cx| cx.global::<Buttons>().0.get(id).copied())
    }

    /// The note in each language, both windows, and both themes.
    async fn old_looks(&self, cx: &mut AsyncApp) -> Check {
        for (size, width, height) in SIZES {
            self.resize_both(width, height, cx).await?;
            for language in LANGUAGES {
                set_language(language);
                self.update(cx, |_, _, cx| cx.set_global(Buttons::default()))?;
                let name = format!("old-{size}-{language}");
                self.draw_both(&name, cx).await?;
                let wide = self.update(cx, |_, window, _| window.viewport_size().width)?;
                for id in ["restore-old", "download-old"] {
                    let at = self.button(id, cx)?.ok_or(format!("{name}: no {id}"))?;
                    ensure(
                        at.right() <= wide,
                        &format!("{name}: {id} leaves the window"),
                    )?;
                }
            }
        }
        set_language(LANGUAGES[0]);
        self.resize_both(WIDTH, HEIGHT, cx).await
    }

    pub(super) async fn old_note(&self, cx: &mut AsyncApp) -> Check {
        self.draw("old-none", cx).await?;
        ensure(!self.says_old(cx)?, "the note shows without an old folder")?;

        let elsewhere = self.folder.with_extension("older");
        std::fs::create_dir_all(&elsewhere).map_err(text)?;
        let looked = self.update(cx, |_, window, cx| {
            old_lanjut::look_at(&elsewhere, cx);
            window.refresh();
        });
        std::fs::remove_dir_all(&elsewhere).map_err(text)?;
        looked?;
        ensure(self.says_old(cx)?, "the note does not show")?;
        self.old_looks(cx).await?;

        // The address goes to the test, and not to the browser.
        let opened = Rc::new(RefCell::new(Vec::<String>::new()));
        let list = opened.clone();
        self.update(cx, |_, _, cx| {
            let open = move |address: &str, _: &mut App| list.borrow_mut().push(address.into());
            outside::pretend(0, open, cx);
        })?;
        self.click_button("download-old", cx).await?;
        ensure(
            *opened.borrow() == [old_lanjut::RELEASE],
            "the download does not open the release",
        )?;

        // A profile is no résumé. A résumé of any profile ends the note.
        let store = Store::open(&self.folder).map_err(text)?;
        let mut profile = Profile::new("one");
        profile.id = "one".into();
        store
            .save_profile(&profile, None)
            .map_err(|_| "could not save a profile")?;
        self.reload_library(cx)?;
        ensure(self.says_old(cx)?, "a profile ends the note")?;
        let mut resume = sample("en", "Restored");
        resume.profile_id = Some("one".into());
        store
            .save_resume(&resume, None)
            .map_err(|_| "could not save")?;
        self.reload_library(cx)?;
        self.draw("old-over", cx).await?;
        ensure(!self.says_old(cx)?, "the note stays beside a résumé")
    }
}
