//! The forms of the sections with dated entries, and the parts that every form
//! of a section uses.

use gpui::{
    AnyElement, Context, Div, IntoElement, ParentElement as _, SharedString, Styled as _, Window,
    div, prelude::FluentBuilder as _, px,
};
use gpui_component::{ActiveTheme as _, h_flex, v_flex};
use lanjut_core::edit;
use lanjut_core::model::{Entry, Section};
use lanjut_core::registry::{FieldKind, SectionKind};

use super::Editor;
use crate::copy::editor as text;
use crate::dashes::dashes;
use crate::field::{Field, is_url};
use crate::ui::{self, Look};

/// The ids of an entry, and the kind of its section.
#[derive(Clone, Copy)]
pub(super) struct Place<'a> {
    pub kind: SectionKind,
    pub section: &'a str,
    pub entry: &'a str,
}

impl Place<'_> {
    fn field(&self, key: &'static str, kind: FieldKind) -> Field {
        Field::Entry {
            section: self.section.into(),
            entry: self.entry.into(),
            key,
            kind,
        }
    }
}

impl Editor {
    /// One text input, without its label.
    pub(super) fn text_input(
        &mut self,
        place: Place<'_>,
        key: &'static str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let (label, placeholder) = text::field(place.kind, key);
        let state = self.line(place.field(key, FieldKind::Plain), placeholder, window, cx);
        let input = ui::field(&state, label, cx);
        if is_url(key) {
            ui::prefixed(input, "https://", cx)
        } else {
            input
        }
    }

    pub(super) fn text_field(
        &mut self,
        place: Place<'_>,
        key: &'static str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let input = self.text_input(place, key, window, cx);
        ui::form_field(text::field(place.kind, key).0, input)
    }

    pub(super) fn rich_field(
        &mut self,
        place: Place<'_>,
        key: &'static str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let copy = text::field(place.kind, key);
        let state = self.rich(place.field(key, FieldKind::Rich), copy, window, cx);
        ui::form_field(copy.0, state)
    }

    pub(super) fn remove_button(
        &self,
        place: Place<'_>,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let (section, entry) = (place.section.to_owned(), place.entry.to_owned());
        ui::trash(
            SharedString::from(format!("remove-{entry}")),
            text::remove(place.kind),
            cx,
        )
        .on_click(cx.listener(move |this, _, window, cx| {
            this.change(window, cx, |resume| {
                edit::remove_entry(resume, &section, &entry);
            });
        }))
    }

    /// The first field of an entry, with the button that takes the entry away.
    pub(super) fn first_field(
        &mut self,
        place: Place<'_>,
        key: &'static str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let input = self.text_input(place, key, window, cx);
        ui::form_field(
            text::field(place.kind, key).0,
            h_flex()
                .w_full()
                .gap(px(8.0))
                .child(div().flex_1().min_w_0().child(input))
                .child(self.remove_button(place, cx)),
        )
    }

    /// Fields in two columns when the form is wide enough, and else in one.
    pub(super) fn columns(
        &mut self,
        place: Place<'_>,
        keys: &[&'static str],
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let wide = self.is_wide(window);
        let fields: Vec<_> = keys
            .iter()
            .map(|key| self.text_field(place, key, window, cx))
            .collect();
        let grid = div().grid().w_full();
        let grid = if wide {
            grid.grid_cols(2).gap(px(12.0))
        } else {
            // Two fields of a certificate are as near as any others.
            let near = place.kind == SectionKind::Certifications;
            grid.gap(px(if near { 12.0 } else { 24.0 }))
        };
        grid.children(fields)
    }

    fn dated_entry(
        &mut self,
        place: Place<'_>,
        entry: &Entry,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let (first, more, rich): (_, &[&str], _) = match place.kind {
            SectionKind::Experience | SectionKind::Internship => (
                "title",
                &["company", "location", "companyContext", "website"],
                "description",
            ),
            SectionKind::Projects => ("title", &["company", "website"], "description"),
            SectionKind::Organizations => ("role", &["organization"], "description"),
            SectionKind::Education => ("institution", &["degree", "location"], "details"),
            _ => ("title", &["subtitle"], "description"),
        };
        let form = v_flex()
            .w_full()
            .gap(px(12.0))
            .child(self.first_field(place, first, window, cx));
        let form = if let [only] = more {
            form.child(self.text_field(place, only, window, cx))
        } else {
            form.child(self.columns(place, more, window, cx))
        };
        form.child(self.dates(place, entry, window, cx))
            .child(self.rich_field(place, rich, window, cx))
    }

    pub(crate) fn add_entry(&mut self, section: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.change(window, cx, |resume| {
            edit::add_entry(resume, section);
        });
    }

    pub(super) fn add_button(
        section: &str,
        kind: SectionKind,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let section = section.to_owned();
        ui::labeled(
            "add-entry",
            Look::Outline,
            "plus",
            text::section(kind).add,
            cx,
        )
        .w_full()
        .on_click(cx.listener(move |this, _, window, cx| {
            this.add_entry(&section, window, cx);
        }))
    }

    pub(super) fn empty(
        icon: &str,
        kind: SectionKind,
        cx: &Context<Self>,
    ) -> impl IntoElement + use<> {
        let copy = text::section(kind);
        v_flex()
            .w_full()
            .items_center()
            .px(px(17.0))
            .py(px(21.0))
            .gap(px(12.0))
            .rounded(px(ui::RADIUS_LG))
            .relative()
            .child(dashes(ui::RADIUS_LG, 1.0, cx.theme().border))
            .child(
                div()
                    .size(px(32.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(10.0))
                    .bg(cx.theme().muted)
                    .child(ui::plain_icon(icon, cx)),
            )
            .child(
                v_flex()
                    .items_center()
                    .gap(px(4.0))
                    .child(ui::label(copy.empty))
                    .child(ui::muted(copy.empty_hint, 12.0, cx).text_center()),
            )
    }

    pub(super) fn dated_form(
        &mut self,
        section: &Section,
        kind: SectionKind,
        icon: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let section = &self.in_form_order(section);
        let count = section.entries.len();
        let entries: Vec<_> = section
            .entries
            .iter()
            .enumerate()
            .map(|(index, entry)| {
                let place = Place {
                    kind,
                    section: &section.id,
                    entry: &entry.id,
                };
                self.dated_entry(place, entry, window, cx)
                    .relative()
                    .child(self.anchor(&entry.id))
                    .when(index + 1 < count, |this| {
                        this.pb(px(16.0))
                            .border_b_1()
                            .border_color(cx.theme().border)
                    })
            })
            .collect();
        v_flex()
            .w_full()
            .gap(px(12.0))
            .child(Self::add_button(&section.id, kind, cx))
            .when(count == 0, |this| this.child(Self::empty(icon, kind, cx)))
            .when(count > 0, |this| {
                this.child(v_flex().w_full().gap(px(16.0)).children(entries))
            })
    }

    /// The form of the open section.
    pub(super) fn section_form(
        &mut self,
        section: &Section,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let Some(kind) = section.kind() else {
            return ui::muted(text::UNKNOWN_SECTION, 14.0, cx).into_any_element();
        };
        match kind {
            SectionKind::Summary => self.body_form(section, kind, window, cx),
            SectionKind::Experience => self.dated_form(section, kind, "briefcase", window, cx),
            SectionKind::Internship => self.dated_form(section, kind, "backpack", window, cx),
            SectionKind::Projects => self.dated_form(section, kind, "folder-simple", window, cx),
            SectionKind::Organizations => self.dated_form(section, kind, "users", window, cx),
            SectionKind::Education => self.dated_form(section, kind, "graduation-cap", window, cx),
            SectionKind::Certifications => self.certificates_form(section, window, cx),
            SectionKind::Skills => self.grid_form(section, kind, "lightning", window, cx),
            SectionKind::Languages => self.grid_form(section, kind, "translate", window, cx),
            SectionKind::Custom => self.custom_form(section, window, cx),
        }
        .into_any_element()
    }

    /// The one text of the summary, or of a custom section.
    pub(super) fn body_form(
        &mut self,
        section: &Section,
        kind: SectionKind,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let Some(entry) = section.entries.first() else {
            // A file can come without the entry that holds the text.
            let id = section.id.clone();
            cx.defer_in(window, move |this, window, cx| {
                this.adjust(window, cx, |resume| edit::ensure_body(resume, &id));
            });
            return div();
        };
        let place = Place {
            kind,
            section: &section.id,
            entry: &entry.id,
        };
        self.rich_field(place, "body", window, cx)
    }
}
