//! Whether a part that is kept between two frames shows something old. The
//! other parts of the test draw the whole window again, so they cannot see it.
//! With `--compare` and a folder for the pictures, each wait first runs the
//! window as a person gets it, and then draws all of it again.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use super::*;

const COMPARE: &str = "--compare";

static OLD: AtomicUsize = AtomicUsize::new(0);

impl Smoke {
    pub(super) async fn shows_what_is_new(&self, cx: &mut AsyncApp) -> Check {
        let Some(folder) = &self.pictures else {
            return Ok(());
        };
        if !std::env::args().any(|argument| argument == COMPARE) {
            return Ok(());
        }
        // The frames that a person gets, until nothing moves.
        let mut still = 0;
        for _ in 0..150 {
            self.update(cx, |_, _, cx| crate::moving::wake(cx))?;
            self.update(cx, |_, window, cx| window.draw(cx).clear(cx))?;
            still = if crate::moving::is_awaited() {
                0
            } else {
                still + 1
            };
            if still > 25 {
                break;
            }
            cx.background_executor()
                .timer(Duration::from_millis(8))
                .await;
        }
        // The time stands still, so that nothing moves between the two.
        crate::moving::slow_down(Some(Duration::ZERO));
        let pictures = [false, true].map(|whole| {
            self.update(cx, |_, window, cx| {
                if whole {
                    window.refresh();
                } else {
                    crate::moving::wake(cx);
                }
            })?;
            self.update(cx, |_, window, cx| {
                window.draw(cx).clear(cx);
                window.render_to_image().map_err(text)
            })?
        });
        crate::moving::slow_down(None);
        let [Ok(kept), Ok(whole)] = pictures else {
            return Ok(());
        };
        let other = kept.pixels().zip(whole.pixels()).filter(|(a, b)| {
            let apart = a.0.iter().zip(b.0).map(|(a, b)| a.abs_diff(b)).max();
            apart > Some(8)
        });
        let count = other.count();
        if count > 0 {
            let part = std::env::args()
                .find_map(|argument| argument.strip_prefix("--smoke-test=").map(str::to_owned));
            let index = OLD.fetch_add(1, Ordering::Relaxed);
            let name = format!("old-{}-{index:03}", part.unwrap_or_default());
            println!("{name}: {count} pixels");
            for (picture, end) in [(kept, "kept"), (whole, "whole")] {
                picture
                    .save(folder.join(format!("{name}-{end}.png")))
                    .map_err(text)?;
            }
        }
        Ok(())
    }
}
