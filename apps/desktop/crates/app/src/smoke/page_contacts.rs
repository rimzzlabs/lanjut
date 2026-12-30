//! The contacts of the page, which open the fields of the side panel.

use lanjut_core::page_text::{Address, read_line};

use super::*;

impl Smoke {
    pub(super) async fn page_contact_forms(&self, cx: &mut AsyncApp) -> Check {
        self.settled(cx).await?;
        self.page_contacts(cx).await?;
        self.page_emptied_contact(cx).await
    }

    async fn page_contacts(&self, cx: &mut AsyncApp) -> Check {
        let city = Address::Header("city");
        let before = self.now(cx)?;
        self.open_page_value(&city, cx).await?;
        self.type_fast("x", cx)?;
        self.settled(cx).await?;
        self.draw("page-contact", cx).await?;
        ensure(
            self.line_value(&city, cx)? != read_line(&before, &city).unwrap_or_default(),
            "a key in the form of the location went nowhere",
        )?;
        self.key("enter", cx).await?;
        ensure(!self.value_is_open(cx)?, "Enter did not close a contact")?;
        let link = self.now(cx)?;
        let link = lanjut_core::links::editable_links(&link.header);
        let link = Address::Link(link.first().ok_or("no link")?.id.clone());
        self.open_page_value(&link, cx).await?;
        self.draw("page-link-form", cx).await?;
        self.key("ctrl-a", cx).await?;
        self.type_fast("no address", cx)?;
        self.key("enter", cx).await?;
        self.settled(cx).await?;
        self.draw("page-link-wrong", cx).await?;
        ensure(
            self.value_is_open(cx)?,
            "Enter closed a form with an address that nobody can open",
        )?;
        self.key("escape", cx).await?;
        while self.now(cx)?.header.fields != before.header.fields {
            self.key("ctrl-z", cx).await?;
        }
        self.act(cx, |editor, window, cx| {
            editor.end_text(false, window, cx);
            editor.close_value(window, cx);
        })
    }

    /// What every contact holds now.
    fn contacts(&self, cx: &mut AsyncApp) -> Check<Vec<(Address, String)>> {
        let resume = self.now(cx)?;
        let links = lanjut_core::links::editable_links(&resume.header);
        let links = links.iter().map(|link| Address::Link(link.id.clone()));
        let fields = ["phone", "email", "city", "country"].map(Address::Header);
        let all = fields.into_iter().chain(links).map(|address| {
            let value = read_line(&resume, &address).unwrap_or_default();
            (address, value)
        });
        Ok(all.collect())
    }

    /// A contact that is emptied in its form keeps its line until the form
    /// closes, and what comes next goes to that contact only. An emptied link
    /// leaves the page at once, as on the web.
    async fn page_emptied_contact(&self, cx: &mut AsyncApp) -> Check {
        let before = self.contacts(cx)?;
        for (address, value) in &before {
            if *address == Address::Header("country") {
                continue;
            }
            self.open_page_value(address, cx).await?;
            self.key("ctrl-a", cx).await?;
            self.key("backspace", cx).await?;
            self.settled(cx).await?;
            let kept = !self.printed(address, cx)?.is_empty();
            ensure(
                self.line_value(address, cx)?.is_empty()
                    && kept == matches!(address, Address::Header(_)),
                &format!("the line of the emptied {address:?} shows: {kept}"),
            )?;
            self.type_fast("12", cx)?;
            self.settled(cx).await?;
            for (other, now) in self.contacts(cx)? {
                let was = before.iter().find(|(known, _)| *known == other);
                let was = was.map(|(_, value)| value.as_str());
                let fits = if other == *address {
                    now.contains("12")
                } else {
                    was == Some(now.as_str())
                };
                ensure(fits, &format!("{address:?} was typed, {other:?} has {now}"))?;
            }
            self.key("ctrl-a", cx).await?;
            self.key("backspace", cx).await?;
            self.key("escape", cx).await?;
            self.settled(cx).await?;
            // The country still prints on the line of an empty city.
            ensure(
                self.printed(address, cx)?.is_empty() == (*address != Address::Header("city")),
                &format!("{address:?} is empty, and its line is not as on the web"),
            )?;
            for _ in 0..6 {
                if self.line_value(address, cx)? != *value {
                    self.key("ctrl-z", cx).await?;
                }
            }
            self.settled(cx).await?;
            ensure(
                self.contacts(cx)? == before && !self.printed(address, cx)?.is_empty(),
                &format!("an undo did not bring {address:?} back"),
            )?;
        }
        Ok(())
    }
}
