//! Gives the main queue its turn while the window draws without a rest.
//!
//! GPUI runs its tasks, the autosave too, on the main queue. If a frame waits
//! each time `AppKit` enters the run loop, macOS draws that frame, leaves the
//! loop, and never looks at the queue. The tasks then wait until the drawing
//! stops (gpui issue 233). A mark goes through the queue to see this, and one
//! longer run of the loop gets a late mark through, with all before it.

use std::cell::Cell;
use std::ffi::c_void;
use std::ptr;
use std::time::{Duration, Instant};

/// The time between two marks, and the longest wait of one.
const LATE: Duration = Duration::from_millis(100);
/// How long the extra run can take, in seconds. The mark ends it earlier.
const LONGEST: f64 = 0.25;
/// The pause after an extra run that did not get the mark through, as when a
/// task of the queue is what waits here.
const PAUSE: Duration = Duration::from_secs(1);

const ON_EXIT: usize = 1 << 7;
const TIMED_OUT: i32 = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    Nothing,
    Mark,
    Run,
}

#[derive(Clone, Copy, Default)]
struct Turns {
    /// When the last mark went out, and whether it is still in the queue.
    marked: Option<Instant>,
    waits: bool,
    /// No extra run before this time.
    rests: Option<Instant>,
    runs: bool,
}

impl Turns {
    fn step(self, now: Instant) -> Step {
        let early = |at: Instant| now.saturating_duration_since(at) < LATE;
        if self.runs || self.marked.is_some_and(early) {
            return Step::Nothing;
        }
        if !self.waits {
            return Step::Mark;
        }
        if self.rests.is_some_and(|until| now < until) {
            return Step::Nothing;
        }
        Step::Run
    }

    /// The end of an extra run. Something else can stop it early, and the next
    /// one then follows at once.
    fn after(self, end: i32, now: Instant) -> Self {
        let rests = (self.waits && end == TIMED_OUT).then(|| now + PAUSE);
        Self {
            runs: false,
            rests,
            ..self
        }
    }
}

thread_local! {
    static TURNS: Cell<Turns> = const {
        Cell::new(Turns { marked: None, waits: false, rests: None, runs: false })
    };
}

fn change(with: impl FnOnce(&mut Turns)) {
    let mut turns = TURNS.get();
    with(&mut turns);
    TURNS.set(turns);
}

#[repr(C)]
struct Queue([u8; 0]);

#[allow(unsafe_code)]
unsafe extern "C" {
    static _dispatch_main_q: Queue;
    fn dispatch_async_f(queue: *const Queue, with: *mut c_void, work: extern "C" fn(*mut c_void));
}

type Seen = extern "C" fn(*mut c_void, usize, *mut c_void);

#[allow(unsafe_code)]
#[link(name = "CoreFoundation", kind = "framework")]
unsafe extern "C" {
    static kCFRunLoopDefaultMode: *const c_void;
    fn CFRunLoopGetMain() -> *mut c_void;
    fn CFRunLoopStop(run_loop: *mut c_void);
    fn CFRunLoopRunInMode(mode: *const c_void, seconds: f64, one_source: u8) -> i32;
    fn CFRunLoopAddObserver(run_loop: *mut c_void, observer: *mut c_void, mode: *const c_void);
    fn CFRunLoopObserverCreate(
        allocator: *const c_void,
        activities: usize,
        repeats: u8,
        order: isize,
        seen: Seen,
        context: *mut c_void,
    ) -> *mut c_void;
}

/// Runs on the main thread, for as long as the app runs.
#[allow(unsafe_code)]
pub fn keep() {
    // SAFETY: the calls take no pointer of ours, and the observer lives on.
    unsafe {
        let observer = CFRunLoopObserverCreate(ptr::null(), ON_EXIT, 1, 0, left, ptr::null_mut());
        CFRunLoopAddObserver(CFRunLoopGetMain(), observer, kCFRunLoopDefaultMode);
    }
}

/// The run loop goes back to `AppKit`, which looks for events next. An extra
/// run here therefore hides no key and no click.
extern "C" fn left(_: *mut c_void, _: usize, _: *mut c_void) {
    let now = Instant::now();
    match TURNS.get().step(now) {
        Step::Nothing => {}
        Step::Mark => mark(now),
        Step::Run => run(),
    }
}

#[allow(unsafe_code)]
fn mark(now: Instant) {
    change(|turns| {
        turns.marked = Some(now);
        turns.waits = true;
    });
    // SAFETY: `passed` takes no data.
    unsafe { dispatch_async_f(&raw const _dispatch_main_q, ptr::null_mut(), passed) };
}

#[allow(unsafe_code)]
extern "C" fn passed(_: *mut c_void) {
    let runs = TURNS.get().runs;
    change(|turns| turns.waits = false);
    if runs {
        // SAFETY: this ends the extra run only, the innermost one.
        unsafe { CFRunLoopStop(CFRunLoopGetMain()) };
    }
}

/// The loop looks at the queue from its second pass on, so this run does not
/// end after its first frame.
#[allow(unsafe_code)]
fn run() {
    change(|turns| turns.runs = true);
    // SAFETY: the run loop allows a run inside a run, and `runs` keeps it at one.
    let end = unsafe { CFRunLoopRunInMode(kCFRunLoopDefaultMode, LONGEST, 0) };
    TURNS.set(TURNS.get().after(end, Instant::now()));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mark_goes_out_again_only_after_a_while() {
        let now = Instant::now();
        assert_eq!(Turns::default().step(now), Step::Mark);
        let back = Turns {
            marked: Some(now),
            ..Turns::default()
        };
        assert_eq!(back.step(now + LATE / 2), Step::Nothing);
        assert_eq!(back.step(now + LATE), Step::Mark);
    }

    #[test]
    fn only_a_late_mark_makes_the_loop_run_again() {
        let now = Instant::now();
        let waits = Turns {
            marked: Some(now),
            waits: true,
            ..Turns::default()
        };
        assert_eq!(waits.step(now + LATE / 2), Step::Nothing);
        assert_eq!(waits.step(now + LATE), Step::Run);
        let runs = Turns {
            runs: true,
            ..waits
        };
        assert_eq!(
            runs.step(now + LATE),
            Step::Nothing,
            "never a run in the extra run"
        );
    }

    #[test]
    fn only_a_full_run_without_success_makes_a_pause() {
        let now = Instant::now();
        let runs = Turns {
            marked: Some(now),
            waits: true,
            runs: true,
            ..Turns::default()
        };
        let full = runs.after(TIMED_OUT, now);
        assert_eq!(full.step(now + LATE), Step::Nothing);
        assert_eq!(full.step(now + PAUSE), Step::Run);
        let cut = runs.after(TIMED_OUT - 1, now);
        assert_eq!(cut.step(now + LATE), Step::Run);
    }
}
