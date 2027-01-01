//! The blocks of the document glide to their new places, and nothing waits
//! for them.

use lanjut_core::edit;
use lanjut_core::page_text::Address;
use lanjut_core::registry::SectionKind;
use lanjut_core::sections::Order;

use super::*;

impl Smoke {
    fn blocks_glide(&self, cx: &mut AsyncApp) -> Check<bool> {
        self.act(cx, |editor, _, cx| editor.preview().read(cx).glides())
    }

    async fn glide(
        &self,
        name: &str,
        change: impl FnOnce(&mut Resume) + 'static,
        cx: &mut AsyncApp,
    ) -> Check {
        self.act(cx, |editor, window, cx| editor.change(window, cx, change))?;
        self.laid_out(cx).await?;
        ensure(self.blocks_glide(cx)?, &format!("nothing moves for {name}"))?;
        self.film(name, 14, cx).await?;
        self.rest(cx).await?;
        ensure(
            !self.blocks_glide(cx)?,
            &format!("{name} does not come to rest"),
        )
    }

    pub(super) async fn glides_all(&self, cx: &mut AsyncApp) -> Check {
        self.open_sample(cx).await?;
        self.settled(cx).await?;
        self.draw("glide-before", cx).await?;
        self.glide("order", |resume| Order::SkillsFirst.apply(resume), cx)
            .await?;
        self.draw("glide-after", cx).await?;

        // Undo in the middle of a way.
        self.act(cx, |editor, window, cx| editor.undo(window, cx))?;
        self.laid_out(cx).await?;
        self.film("undo", 4, cx).await?;
        self.act(cx, |editor, window, cx| editor.redo(window, cx))?;
        self.laid_out(cx).await?;
        ensure(self.blocks_glide(cx)?, "a redo in the middle moves nothing")?;
        self.film("redo", 10, cx).await?;
        self.rest(cx).await?;

        let resume = self.now(cx)?;
        let id = |kind| {
            let section = resume.section_of(kind).ok_or("a section is missing")?;
            Ok::<_, String>(section.id.clone())
        };
        let (skills, work) = (id(SectionKind::Skills)?, id(SectionKind::Experience)?);
        let hidden = skills.clone();
        self.glide(
            "hide",
            move |resume| edit::set_hidden(resume, &hidden, true),
            cx,
        )
        .await?;
        self.glide(
            "show",
            move |resume| edit::set_hidden(resume, &skills, false),
            cx,
        )
        .await?;
        let section = work.clone();
        self.glide(
            "add",
            move |resume| {
                if let Some(entry) = edit::add_entry(resume, &section) {
                    edit::set_plain(resume, (&section, &entry), "title", "A new job");
                }
            },
            cx,
        )
        .await?;
        let resume = self.now(cx)?;
        let first = resume.section_of(SectionKind::Experience);
        let first = first.and_then(|section| section.entries.first());
        let entry = first.ok_or("there is no job")?.id.clone();
        self.glide(
            "delete",
            move |resume| edit::remove_entry(resume, &work, &entry),
            cx,
        )
        .await?;
        self.glide(
            "template",
            |resume| resume.template_id = "klasik".into(),
            cx,
        )
        .await?;

        self.glide_a_page(cx).await?;

        // A slider: the pages follow at once.
        self.act(cx, |editor, window, cx| {
            editor.change(window, cx, |resume| {
                resume.section_spacing = Some(12.into())
            });
        })?;
        self.laid_out(cx).await?;
        ensure(!self.blocks_glide(cx)?, "the pages run behind a slider")?;
        self.settled(cx).await?;
        self.glide_and_click(cx).await?;
        self.glide_and_type(cx).await
    }

    /// Jobs that need one more page, and the undo that takes it away, seen from
    /// the end of the document.
    async fn glide_a_page(&self, cx: &mut AsyncApp) -> Check {
        let count = |smoke: &Self, cx: &mut AsyncApp| {
            smoke.act(cx, |editor, _, cx| editor.preview().read(cx).page_count())
        };
        let before = count(self, cx)?;
        let work = self.now(cx)?;
        let work = work.section_of(SectionKind::Experience);
        let work = work.ok_or("there is no job")?.id.clone();
        self.to_the_end(cx).await?;
        self.glide(
            "page-more",
            move |resume| {
                for number in 0..14 {
                    if let Some(entry) = edit::add_entry(resume, &work) {
                        let title = format!("Job {number}");
                        edit::set_plain(resume, (&work, &entry), "title", &title);
                    }
                }
            },
            cx,
        )
        .await?;
        ensure(count(self, cx)? > before, "no page came")?;
        self.to_the_end(cx).await?;
        self.act(cx, |editor, window, cx| editor.undo(window, cx))?;
        self.laid_out(cx).await?;
        self.film("page-less", 20, cx).await?;
        self.rest(cx).await?;
        ensure(count(self, cx)? == before, "the page did not go")
    }

    async fn to_the_end(&self, cx: &mut AsyncApp) -> Check {
        self.act(cx, |editor, _, cx| {
            editor.preview().update(cx, |preview, cx| {
                let most = preview.scroll().max_offset();
                preview.scroll().set_offset(gpui::point(px(0.0), -most.y));
                cx.notify();
            });
        })?;
        self.rest(cx).await
    }

    /// A click in the middle of a way goes to the text whose place it is.
    async fn glide_and_click(&self, cx: &mut AsyncApp) -> Check {
        let title = self.entry(SectionKind::Experience, "title", cx)?;
        for order in [Order::ExperienceFirst, Order::SkillsFirst] {
            self.act(cx, |editor, window, cx| {
                editor.change(window, cx, move |resume| order.apply(resume));
            })?;
            self.laid_out(cx).await?;
            self.film("click", 3, cx).await?;
            self.show_on_page(&title, cx).await?;
            self.click_text(&title, 2, cx).await?;
            let open = self.act(cx, |editor, _, _| editor.open_address().cloned())?;
            ensure(
                open.as_ref() == Some(&title),
                &format!("a click on the way opened {open:?}"),
            )?;
            self.key("escape", cx).await?;
            self.rest(cx).await?;
        }
        Ok(())
    }

    /// Lines that push a block to the next page: that one moves, and the block
    /// with the caret does not. No letter is lost.
    async fn glide_and_type(&self, cx: &mut AsyncApp) -> Check {
        let body: Address = self.entry(SectionKind::Experience, "description", cx)?;
        self.show_on_page(&body, cx).await?;
        self.click_text(&body, 0, cx).await?;
        self.key("home", cx).await?;
        let mut moved = false;
        for line in 0..14 {
            self.type_fast(&format!("line {line}"), cx)?;
            self.key_now("enter", cx)?;
            self.laid_out(cx).await?;
            moved |= self.blocks_glide(cx)?;
            self.update(cx, |_, window, cx| window.draw(cx).clear(cx))?;
            let still = self.act(cx, |editor, _, cx| {
                editor.preview().read(cx).typed_block_stands()
            })?;
            ensure(still, "the block with the caret moves")?;
        }
        ensure(moved, "no block changed its page")?;
        self.settled(cx).await?;
        self.draw("glide-typed", cx).await?;
        let words = lanjut_core::export_text::to_text(&self.now(cx)?);
        for line in 0..14 {
            ensure(
                words.contains(&format!("line {line}")),
                &format!("line {line} is lost"),
            )?;
        }
        self.key("escape", cx).await
    }
}
