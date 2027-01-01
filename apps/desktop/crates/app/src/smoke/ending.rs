//! The end of a Windows session with changes that wait for their save. This
//! program starts a second one, hidden too, and sends only that one the
//! messages of Windows. The PC itself does not sign out.

use std::process::Command;

use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{
    FindWindowExW, GetWindowThreadProcessId, SMTO_ABORTIFHUNG, SendMessageTimeoutW, WM_ENDSESSION,
    WM_QUERYENDSESSION,
};
use windows::core::w;

use super::locks::{FOLDER, Second};
use super::*;
use crate::last_save;

/// The name of the second program's part. It never runs by itself.
pub const SECOND: &str = "ending-second";
/// Windows ends a program that does not answer for this long.
const PATIENCE: Duration = Duration::from_secs(5);

/// The hidden window of gpui in one program, which hears of the session.
#[allow(unsafe_code)] // Calls to Windows that only look.
fn listener(program: u32) -> Check<HWND> {
    let class = w!("Zed::PlatformWindow");
    let mut last = None;
    while let Ok(window) = unsafe { FindWindowExW(None, last, class, None) } {
        let mut owner = 0;
        unsafe { GetWindowThreadProcessId(window, Some(&raw mut owner)) };
        if owner == program {
            return Ok(window);
        }
        last = Some(window);
    }
    Err("the second program has no window for Windows".into())
}

/// Sends as Windows does, and gives the answer.
#[allow(unsafe_code)] // A message to a program that this test started.
fn tell(window: HWND, message: u32, ends: usize) -> usize {
    let mut answer = 0;
    let wait = PATIENCE.as_millis().try_into().unwrap_or(u32::MAX);
    unsafe {
        SendMessageTimeoutW(
            window,
            message,
            WPARAM(ends),
            LPARAM(0),
            SMTO_ABORTIFHUNG,
            wait,
            Some(&raw mut answer),
        );
    }
    answer
}

impl Smoke {
    fn first_name_on_disk(&self, id: &str) -> Check<String> {
        let resume = self.on_disk(id)?.ok_or("the résumé is gone")?;
        Ok(resume.header.fields.plain("firstName").to_owned())
    }

    fn has_profile(&self, name: &str) -> Check<bool> {
        let store = Store::open(&self.folder).map_err(text)?;
        let library = store.load().map_err(text)?;
        Ok(library.profiles.iter().any(|one| one.name == name))
    }

    pub(super) async fn ending(&self, cx: &mut AsyncApp) -> Check {
        // This program never opens it, so the second one holds its edit lock.
        let resume = sample("en", "Ending");
        let id = resume.id.clone();
        let store = Store::open(&self.folder).map_err(text)?;
        let saved = store.save_resume(&resume, None);
        ensure(saved.is_ok(), "the résumé of the test did not save")?;
        std::fs::write(self.signal("id"), &id).map_err(text)?;
        self.end_while("resume", cx, |this, name| {
            Ok(this.first_name_on_disk(&id)? == name)
        })
        .await?;
        self.end_while("profile", cx, Self::has_profile).await
    }

    /// Ends the second program while something it typed is not saved yet.
    async fn end_while(
        &self,
        what: &str,
        cx: &mut AsyncApp,
        is_saved: impl Fn(&Self, &str) -> Check<bool>,
    ) -> Check {
        for signal in ["ready", "failed"] {
            std::fs::remove_file(self.signal(signal)).ok();
        }
        std::fs::write(self.signal("what"), what).map_err(text)?;
        let mut program = Command::new(std::env::current_exe().map_err(text)?);
        program.arg(format!("{SMOKE}={SECOND}"));
        program.arg(format!("{FOLDER}{}", self.folder.display()));
        let mut second = Second(program.spawn().map_err(text)?);
        self.hear("ready", cx).await?;
        let window = listener(second.0.id())?;

        // Another program can say no, and the session goes on then.
        ensure(
            tell(window, WM_QUERYENDSESSION, 0) == 1,
            "the app holds up the end of the session",
        )?;
        tell(window, WM_ENDSESSION, 0);

        // A busy PC can be so slow that the usual save came first.
        for round in 0..8 {
            let name = format!("{what} {round}");
            self.say(&format!("type-{what}-{round}"))?;
            self.hear(&format!("typed-{what}-{round}"), cx).await?;
            if is_saved(self, &name)? {
                continue;
            }
            let start = Instant::now();
            tell(window, WM_ENDSESSION, 1);
            let code = second.0.wait().map_err(text)?;
            ensure(code.success(), "the app did not end as usual")?;
            ensure(start.elapsed() < PATIENCE, "the last save takes too long")?;
            return ensure(
                is_saved(self, &name)?,
                &format!("the end of the session lost a {what}"),
            );
        }
        Err("the usual save always came first".into())
    }

    /// The program that Windows ends.
    pub(super) async fn to_be_ended(&self, cx: &mut AsyncApp) -> Check {
        let what = std::fs::read_to_string(self.signal("what")).map_err(text)?;
        self.update(cx, |workspace, window, cx| {
            workspace.update(cx, |_, cx| Workspace::remember_window(window, cx));
            last_save::watch(cx);
        })?;
        let id = std::fs::read_to_string(self.signal("id")).map_err(text)?;
        self.go_to(&id, cx)?;
        let form = if what == "profile" {
            Some(self.open_profile(cx)?)
        } else {
            None
        };
        self.still(cx).await?;
        ensure(!self.is_frozen(cx)?, "another program edits the résumé")?;
        self.say("ready")?;
        for round in 0..8 {
            self.hear(&format!("type-{what}-{round}"), cx).await?;
            let name = format!("{what} {round}");
            match &form {
                Some(form) => self.name_profile(form, &name, cx)?,
                None => self.name_here(&name, cx)?,
            }
            self.say(&format!("typed-{what}-{round}"))?;
        }
        Ok(())
    }
}
