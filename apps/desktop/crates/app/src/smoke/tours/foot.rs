//! The foot of the card of a tour in each language: the counter in one line, and
//! the buttons beside it or under it, all inside the card.

use lanjut_core::words::LANGUAGES;

use super::*;
use crate::bar::Seen;
use crate::tours::CARD;

/// The border and the padding of the card.
const EDGE: f32 = 17.0;

impl Smoke {
    pub(super) async fn tour_foot(&self, cx: &mut AsyncApp) -> Check {
        // The create sheet of the part before is still open.
        self.tours(cx, |workspace, window, cx| {
            workspace.close_sheet(window, cx);
        })?;
        self.settled(cx).await?;
        for language in LANGUAGES {
            self.tours(cx, |workspace, window, cx| {
                workspace.pick_language(language, window, cx);
                workspace.start_tour(Tour::Library, window, cx);
            })?;
            self.settled(cx).await?;
            // The second and the third step have all three buttons.
            for step in ["create", "nav"] {
                self.key("right", cx).await?;
                self.settled(cx).await?;
                self.update(cx, |_, window, cx| {
                    cx.set_global(Seen::default());
                    window.refresh();
                })?;
                self.settled(cx).await?;
                let places = self.update(cx, |_, _, cx| {
                    let seen = std::mem::take(&mut cx.global_mut::<Seen>().0);
                    let place = |id: &str| seen.get(id).copied();
                    place("tour-counter").zip(place("tour-buttons"))
                })?;
                let (counter, buttons) = places.ok_or("the card has no foot")?;
                let room = f32::from(buttons.right() - counter.left());
                println!(
                    "tour {language} {step}: counter {:?}, buttons {:?}",
                    counter.size, buttons.size
                );
                ensure(
                    counter.size.height < px(24.0),
                    &format!("{language}: the counter has two lines"),
                )?;
                ensure(
                    counter.right() <= buttons.left() || counter.bottom() <= buttons.top(),
                    &format!("{language}: the buttons lie on the counter"),
                )?;
                ensure(
                    (room - (CARD - 2.0 * EDGE)).abs() < 1.5,
                    &format!("{language}: the foot is {room} px wide"),
                )?;
            }
            self.tours(cx, |workspace, window, cx| workspace.end_tour(window, cx))?;
            self.settled(cx).await?;
        }
        self.tours(cx, |workspace, window, cx| {
            workspace.pick_language(LANGUAGES[0], window, cx);
        })
    }
}
