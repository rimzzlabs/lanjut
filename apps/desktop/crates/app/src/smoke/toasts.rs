//! The toasts in the corner: they rise, lie behind each other, spread out under
//! the pointer, go with a swipe, and leave when their time is over.

use super::speed::{at, down, moved, press, release};
use super::*;
use crate::toast::check::{Seen, clear, count, run_unseen, seen};
use crate::toast::{self, Toast};

/// The middle of the button of the lowest toast.
const BUTTON: (f32, f32) = (1376.0, 847.0);
/// On the lowest toast, beside its button.
const LOWEST: (f32, f32) = (1200.0, 847.0);
const ELSEWHERE: (f32, f32) = (700.0, 860.0);

/// The toasts of one thing that goes on, and then is done.
struct Going;

/// The same but for the room that a pixel of the screen leaves.
fn same(is: gpui::Pixels, wanted: f32, room: f32) -> bool {
    (f32::from(is) - wanted).abs() < 0.01 + room
}

/// What Windows says of a pointer that moves in a window.
const MOVES: u32 = 0x0200;
/// What it says of one that left. GPUI tells of it only as a hover that ends.
const LEAVES: u32 = 0x02A3;

/// Sends the window a message about the pointer, as Windows does. Call it
/// outside an update, because GPUI hears of it at once.
#[allow(unsafe_code)] // A call to Windows, with the handle of an open window.
fn tell(number: isize, message: u32, x: i32, y: i32) {
    use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
    use windows::Win32::UI::WindowsAndMessaging::SendMessageW;
    let place = LPARAM(((y << 16) | x) as isize);
    let handle = HWND(number as *mut _);
    unsafe { SendMessageW(handle, message, Some(WPARAM(0)), Some(place)) };
}

impl Smoke {
    fn toasts(&self, cx: &mut AsyncApp) -> Check<Vec<Seen>> {
        self.update(cx, |_, window, cx| seen(window, cx))
    }

    fn toast(&self, toast: Toast, cx: &mut AsyncApp) -> Check {
        self.update(cx, |_, window, cx| toast::show(toast, window, cx))
    }

    fn delete_first(&self, cx: &mut AsyncApp) -> Check {
        self.update(cx, |workspace, window, cx| {
            let library = workspace.read(cx).library.clone();
            library.update(cx, |library, cx| {
                let resume = library.resumes()[0].clone();
                library.delete(&resume, window, cx);
            });
        })
    }

    fn saved_count(&self, cx: &mut AsyncApp) -> Check<usize> {
        self.update(cx, |workspace, _, cx| {
            workspace.read(cx).library.read(cx).library().resumes.len()
        })
    }

    fn mouse(&self, x: f32, y: f32, pressed: bool, cx: &mut AsyncApp) -> Check {
        self.update(cx, |_, window, cx| {
            window.dispatch_event(moved(at(x, y), pressed), cx);
        })
    }

    async fn wait(&self, time: u64, cx: &mut AsyncApp) -> Check {
        cx.background_executor()
            .timer(Duration::from_millis(time))
            .await;
        self.still(cx).await
    }

    pub(super) async fn toasts_part(&self, cx: &mut AsyncApp) -> Check {
        self.over_the_bar(cx).await?;
        self.deleted_and_back(cx).await?;
        self.three(cx).await?;
        self.swiped(cx).await?;
        self.time_is_over(cx).await?;
        self.out_of_the_window(cx).await?;
        self.by_keyboard(cx).await?;
        self.kinds(cx).await?;
        self.without_motion(cx).await
    }

    /// The window in points, which are no whole number at a broken scale.
    fn room(&self, cx: &mut AsyncApp) -> Check<gpui::Size<gpui::Pixels>> {
        self.update(cx, |_, window, _| window.viewport_size())
    }

    async fn deleted_and_back(&self, cx: &mut AsyncApp) -> Check {
        self.point(ELSEWHERE.0, ELSEWHERE.1, cx).await?;
        let before = self.saved_count(cx)?;
        self.delete_first(cx)?;
        self.film("toast-in", 34, cx).await?;
        self.still(cx).await?;
        self.picture("toast-one", cx)?;
        let all = self.toasts(cx)?;
        let one = all.first().ok_or("no toast says that it was deleted")?;
        let (place, room, pixel) = (one.bounds, self.room(cx)?, self.snap(cx)? * 2.0);
        let beside = [
            (place.size.width, 356.0),
            (place.size.height, 58.0),
            (room.width - place.right(), 24.0),
            (room.height - place.bottom(), 24.0),
        ];
        ensure(
            beside.iter().all(|(is, wanted)| same(*is, *wanted, pixel)),
            &format!("the toast is at {place:?}"),
        )?;
        ensure(self.saved_count(cx)? == before - 1, "it was not deleted")?;
        self.click(BUTTON.0, BUTTON.1, cx).await?;
        ensure(self.saved_count(cx)? == before, "Undo did nothing")?;
        ensure(self.toasts(cx)?.is_empty(), "Undo left the toast there")?;
        self.point(ELSEWHERE.0, ELSEWHERE.1, cx).await
    }

    async fn three(&self, cx: &mut AsyncApp) -> Check {
        for _ in 0..3 {
            self.delete_first(cx)?;
            self.film("toast-next", 6, cx).await?;
        }
        self.film("toast-pile", 26, cx).await?;
        self.still(cx).await?;
        self.picture("toast-three", cx)?;
        let pixel = self.snap(cx)? * 2.0;
        // Each edge is on a whole pixel of the screen.
        let stand = |tops: &[f32], wanted: [f32; 3]| {
            let pairs = tops.iter().zip(wanted);
            tops.len() == 3
                && pairs
                    .into_iter()
                    .all(|(is, wanted)| (is - wanted).abs() <= pixel.ceil())
        };
        let tops = |all: &[Seen]| -> Vec<f32> {
            let tops = all.iter().map(|one| down(one.bounds.origin).round());
            tops.collect()
        };
        let all = self.toasts(cx)?;
        // The place of a smaller one is its middle, so its upper edge is lower.
        ensure(
            stand(&tops(&all), [818.0, 805.0, 793.0]),
            &format!("the pile is at {:?}", tops(&all)),
        )?;
        ensure(
            all[0].is_open && !all[1].is_open && !all[2].is_open,
            "one behind the others shows its text",
        )?;
        self.mouse(LOWEST.0, LOWEST.1, false, cx)?;
        self.film("toast-spread", 30, cx).await?;
        self.still(cx).await?;
        self.picture("toast-spread", cx)?;
        let all = self.toasts(cx)?;
        ensure(
            stand(&tops(&all), [818.0, 746.0, 674.0]) && all.iter().all(|one| one.is_open),
            &format!("they spread to {:?}", tops(&all)),
        )?;
        // The room between two of them belongs to them too.
        self.point(1200.0, 811.0, cx).await?;
        let gap = tops(&self.toasts(cx)?);
        ensure(stand(&gap, [818.0, 746.0, 674.0]), "the gap closed them")?;
        // It turns around in the middle.
        self.mouse(ELSEWHERE.0, ELSEWHERE.1, false, cx)?;
        self.film("toast-turn-a", 6, cx).await?;
        self.mouse(LOWEST.0, LOWEST.1, false, cx)?;
        self.film("toast-turn-b", 6, cx).await?;
        self.mouse(ELSEWHERE.0, ELSEWHERE.1, false, cx)?;
        self.film("toast-close", 26, cx).await?;
        self.still(cx).await?;
        // Undo of the second one, from the spread list.
        self.point(LOWEST.0, LOWEST.1, cx).await?;
        self.click(BUTTON.0, 775.0, cx).await?;
        ensure(self.toasts(cx)?.len() == 2, "the second Undo did not work")
    }

    async fn swiped(&self, cx: &mut AsyncApp) -> Check {
        self.point(LOWEST.0, LOWEST.1, cx).await?;
        let pull = |x: f32, y: f32, window: &mut Window, cx: &mut App| {
            window.dispatch_event(moved(at(LOWEST.0 + x, LOWEST.1 + y), true), cx);
        };
        let start = |window: &mut Window, cx: &mut App| {
            window.dispatch_event(press(at(LOWEST.0, LOWEST.1)), cx);
        };
        let end = |x: f32, y: f32, window: &mut Window, cx: &mut App| {
            window.dispatch_event(release(at(LOWEST.0 + x, LOWEST.1 + y)), cx);
        };
        // A short and slow pull comes back.
        self.update(cx, |_, window, cx| {
            start(window, cx);
            pull(30.0, 2.0, window, cx);
        })?;
        self.wait(400, cx).await?;
        let held = self.toasts(cx)?[0].bounds.left();
        ensure(held == px(1090.0), &format!("it was pulled to {held:?}"))?;
        self.update(cx, |_, window, cx| end(30.0, 2.0, window, cx))?;
        self.still(cx).await?;
        ensure(self.toasts(cx)?.len() == 2, "a short pull took it away")?;
        self.update(cx, |_, window, cx| {
            start(window, cx);
            pull(20.0, 3.0, window, cx);
            pull(50.0, 6.0, window, cx);
            end(50.0, 6.0, window, cx);
        })?;
        self.film("toast-swipe", 24, cx).await?;
        ensure(self.toasts(cx)?.len() == 1, "a swipe did not take it away")?;
        self.still(cx).await?;
        self.update(cx, |_, window, cx| {
            start(window, cx);
            pull(0.0, 50.0, window, cx);
            end(0.0, 50.0, window, cx);
        })?;
        self.still(cx).await?;
        ensure(self.toasts(cx)?.is_empty(), "a swipe down did nothing")
    }

    async fn time_is_over(&self, cx: &mut AsyncApp) -> Check {
        self.update(cx, |_, _, cx| run_unseen(cx))?;
        self.point(ELSEWHERE.0, ELSEWHERE.1, cx).await?;
        let short = Some(Duration::from_millis(1200));
        self.toast(toast::success("It was saved.").timeout(short), cx)?;
        self.still(cx).await?;
        // Under the pointer the time stands still.
        self.point(LOWEST.0, LOWEST.1, cx).await?;
        self.wait(1500, cx).await?;
        ensure(self.toasts(cx)?.len() == 1, "the pointer did not hold it")?;
        self.mouse(ELSEWHERE.0, ELSEWHERE.1, false, cx)?;
        self.still(cx).await?;
        cx.background_executor()
            .timer(Duration::from_millis(900))
            .await;
        ensure(self.toasts(cx)?.is_empty(), "its time never ends")?;
        self.film("toast-out", 16, cx).await?;
        self.still(cx).await
    }

    /// The pointer goes from a toast straight out of the window, where it moves
    /// no more.
    async fn out_of_the_window(&self, cx: &mut AsyncApp) -> Check {
        self.point(ELSEWHERE.0, ELSEWHERE.1, cx).await?;
        for text in ["One.", "Two.", "Three."] {
            let short = Some(Duration::from_millis(1500));
            self.toast(toast::success(text).timeout(short), cx)?;
        }
        self.still(cx).await?;
        let number = self.update(cx, |_, window, _| window::window_number(window))??;
        let scale = self.update(cx, |_, window, _| window.scale_factor())?;
        let is_spread = |cx: &mut AsyncApp| {
            self.update(cx, |_, window, cx| {
                window.draw(cx).clear(cx);
                let all = seen(window, cx);
                all.len() == 3 && all.iter().all(|one| one.is_open)
            })
        };
        // It comes back once. The real pointer is not here, so Windows can
        // say at any wait that it left, and nothing waits in between.
        for round in 0..2 {
            let x = LOWEST.0.mul_add(scale, round as f32) as i32;
            tell(number, MOVES, x, (LOWEST.1 * scale) as i32);
            ensure(is_spread(cx)?, "the pointer did not spread them")?;
            tell(number, LEAVES, 0, 0);
            ensure(!is_spread(cx)?, "they wait for a pointer that left")?;
        }
        self.wait(1700, cx).await?;
        ensure(self.toasts(cx)?.is_empty(), "their time stands still")?;
        self.point(ELSEWHERE.0, ELSEWHERE.1, cx).await
    }

    async fn by_keyboard(&self, cx: &mut AsyncApp) -> Check {
        let before = self.saved_count(cx)?;
        self.delete_first(cx)?;
        self.still(cx).await?;
        self.key("alt-t", cx).await?;
        self.picture("toast-focus", cx)?;
        self.key("escape", cx).await?;
        ensure(self.toasts(cx)?.len() == 1, "Escape took the toast away")?;
        self.key("alt-t", cx).await?;
        self.key("enter", cx).await?;
        ensure(
            self.saved_count(cx)? == before && self.toasts(cx)?.is_empty(),
            "the keyboard did not reach Undo",
        )
    }

    /// Each kind, in both themes, and one that takes the place of another.
    async fn kinds(&self, cx: &mut AsyncApp) -> Check {
        for end in ["light", "dark"] {
            if end == "dark" {
                self.set_dark(cx)?;
                self.settled(cx).await?;
                self.delete_first(cx)?;
                self.still(cx).await?;
                self.picture("toast-one-dark", cx)?;
                self.update(cx, |_, window, cx| clear(window, cx))?;
            }
            self.toast(toast::info("A copy of the letter is there."), cx)?;
            self.toast(toast::success("The file was saved."), cx)?;
            let why = "The disk is full, so nothing of it was written.";
            self.toast(
                toast::error(why).title("It was not saved").timeout(None),
                cx,
            )?;
            self.point(LOWEST.0, LOWEST.1, cx).await?;
            self.picture(&format!("toast-kinds-{end}"), cx)?;
            self.update(cx, |_, window, cx| clear(window, cx))?;
            self.toast(toast::warning("Two résumés were left out."), cx)?;
            self.toast(toast::loading("It is being saved.").id::<Going>(), cx)?;
            self.toast(
                toast::plain("Deleted.").action(crate::copy::library::UNDO, |_, _| {}),
                cx,
            )?;
            // The mark of the loading toast never rests.
            self.film(&format!("toast-more-{end}"), 20, cx).await?;
            self.toast(toast::success("Saved.").id::<Going>(), cx)?;
            self.still(cx).await?;
            ensure(self.toasts(cx)?.len() == 3, "it did not take the place")?;
            self.update(cx, |_, window, cx| clear(window, cx))?;
            self.point(ELSEWHERE.0, ELSEWHERE.1, cx).await?;
        }
        Ok(())
    }

    /// In a narrow window the buttons over the page stay free.
    async fn over_the_bar(&self, cx: &mut AsyncApp) -> Check {
        self.open_sample(cx).await?;
        self.toast(toast::success("Saved."), cx)?;
        self.still(cx).await?;
        let foot = |all: Vec<Seen>| all.first().map(|one| down(one.bounds.bottom_right()));
        let (all, room, pixel) = (self.toasts(cx)?, self.room(cx)?, self.snap(cx)? * 2.0);
        let under = all.first().map(|one| room.height - one.bounds.bottom());
        ensure(
            under.is_some_and(|under| same(under, 24.0, pixel)),
            &format!("beside the page it stands {under:?} over the edge"),
        )?;
        self.resize(1016, cx).await?;
        self.still(cx).await?;
        self.toast(toast::success("Saved again."), cx)?;
        self.still(cx).await?;
        self.picture("toast-narrow", cx)?;
        let kept = foot(self.toasts(cx)?);
        self.resize(WIDTH, cx).await?;
        self.update(cx, |_, window, cx| clear(window, cx))?;
        println!("in a narrow window the toast ends at {kept:?}");
        ensure(kept.is_some_and(|foot| foot < 840.0), "it covers the bar")?;
        self.update(cx, |workspace, window, cx| {
            workspace.update(cx, |workspace, cx| workspace.close(window, cx));
        })?;
        self.still(cx).await
    }

    async fn without_motion(&self, cx: &mut AsyncApp) -> Check {
        self.update(cx, |_, _, cx| cx.set_reduce_motion(true))?;
        self.toast(toast::success("Saved."), cx)?;
        self.film("toast-still", 6, cx).await?;
        let all = self.toasts(cx)?;
        let one = all.first().ok_or("no toast without motion")?;
        let pixel = self.snap(cx)? * 2.0;
        let under = self.room(cx)?.height - one.bounds.bottom();
        ensure(
            same(under, 24.0, pixel) && one.opacity < 1.0,
            "without motion it moves",
        )?;
        self.still(cx).await?;
        self.update(cx, |_, window, cx| {
            clear(window, cx);
            cx.set_reduce_motion(false);
        })?;
        ensure(self.update(cx, |_, _, cx| count(cx))? == 0, "one is left")
    }
}
