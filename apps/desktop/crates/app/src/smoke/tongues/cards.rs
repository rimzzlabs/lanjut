//! The cards of the library and the create sheet at the widths where their
//! words wrap: `tongue-cards-de`, and `-dark` at the end for the dark theme.

use lanjut_core::words::LANGUAGES;

use super::*;

pub const PICTURES: &str = "tongue-cards-";

impl Smoke {
    pub(super) async fn card_looks(&self, part: &str, cx: &mut AsyncApp) -> Check {
        let part = part.trim_start_matches(PICTURES);
        let (language, is_dark) = part
            .strip_suffix("-dark")
            .map_or((part, false), |part| (part, true));
        let known = LANGUAGES.into_iter().find(|id| *id == language);
        let language = known.ok_or("no such language")?;
        self.open_sample(cx).await?;
        self.ask_letter(LetterAct::New, cx).await?;
        self.update(cx, |workspace, window, cx| {
            workspace.update(cx, |workspace, cx| {
                workspace.pick_language(language, window, cx);
                if is_dark {
                    workspace.set_theme(Choice::Dark, window, cx);
                }
            });
        })?;
        for (width, height) in [(1440, 900), (1200, 900), (1000, 900), (900, 600)] {
            self.resize_both(width, height, cx).await?;
            self.overlay(&format!("c-{part}-{width}"), cx, |workspace, window, cx| {
                workspace.close(window, cx);
                let library = workspace.library.clone();
                // The words under the first row are below the edge there.
                let view = library.read(cx);
                let (_, rows) = view.rows_of_grid(&view.found(&view.resumes(), cx), window);
                let end = view.start_of_cards() + rows[0].top + rows[0].height + 20.0;
                let hidden = end - (height as f32 - crate::titlebar::STRIP - crate::shell::BAR);
                let offset = view.scroll.offset();
                view.scroll
                    .set_offset(gpui::point(offset.x, px(-hidden.max(0.0))));
            })
            .await?;
            self.overlay(
                &format!("c-{part}-{width}-create"),
                cx,
                |workspace, window, cx| workspace.create(Start::Sample, None, None, window, cx),
            )
            .await?;
            self.update(cx, |workspace, window, cx| {
                workspace.update(cx, |workspace, cx| workspace.close_sheet(window, cx));
            })?;
            cx.background_executor().timer(ANIMATION).await;
        }
        Ok(())
    }

    /// The page is as long as the rows that were counted before it was drawn,
    /// in each language and with each number of columns.
    pub(in crate::smoke) async fn card_rows(&self, cx: &mut AsyncApp) -> Check {
        let mut others = Vec::new();
        for width in [1200, 1000] {
            self.resize_both(width, 620, cx).await?;
            for language in LANGUAGES {
                self.update(cx, |workspace, window, cx| {
                    workspace.update(cx, |workspace, cx| {
                        workspace.pick_language(language, window, cx);
                    });
                })?;
                self.settled(cx).await?;
                let (page, cards) = self.update(cx, |workspace, window, cx| {
                    let view = workspace.read(cx).library.read(cx);
                    let (_, rows) = view.rows_of_grid(&view.found(&view.resumes(), cx), window);
                    let cards = rows.last().map_or(0.0, |row| row.top + row.height);
                    (f32::from(view.scroll.max_offset().y), cards)
                })?;
                println!("{language} {width}: the page scrolls {page}, the cards are {cards}");
                ensure(page > 0.0, "the page does not scroll")?;
                others.push((language, width, page - cards));
            }
        }
        // A text below the cards can have one line of 20 px less. A line of a card
        // has 16 px, so it cannot hide there.
        let least = others.iter().map(|other| other.2).fold(f32::MAX, f32::min);
        for (language, width, other) in others {
            let rest = (other - least) % 20.0;
            ensure(
                rest < 1.0 || rest > 19.0,
                &format!("{language} {width}: the cards are not as high as counted"),
            )?;
        }
        self.resize_both(WIDTH, HEIGHT, cx).await?;
        self.update(cx, |workspace, window, cx| {
            workspace.update(cx, |workspace, cx| {
                workspace.pick_language(LANGUAGES[0], window, cx);
            });
        })
    }
}
