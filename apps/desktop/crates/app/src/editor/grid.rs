//! The forms of the skills, the languages, and the certificates. Their rows
//! move by hand.

use gpui::{
    AnyElement, Context, Div, IntoElement, ParentElement as _, SharedString, Styled as _, Window,
    div, prelude::FluentBuilder as _, px,
};
use gpui_component::{ActiveTheme as _, h_flex, switch::Switch, v_flex};
use lanjut_core::labels::{LANGUAGE_LEVELS, SKILL_LEVELS, labels};
use lanjut_core::model::{Entry, Section};
use lanjut_core::registry::SectionKind;
use lanjut_core::{edit, sections};

use super::Editor;
use super::entries::Place;
use crate::copy::editor as text;
use crate::menu::{self, Menu};
use crate::ui;

impl Editor {
    /// Changes the open section itself, and not one of its entries.
    fn change_section(
        &mut self,
        id: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
        change: impl FnOnce(&mut Section),
    ) {
        self.change(window, cx, |resume| {
            if let Some(section) = resume.sections.iter_mut().find(|other| other.id == id) {
                change(section);
            }
        });
    }

    fn level(
        &self,
        place: Place<'_>,
        entry: &Entry,
        levels: &'static [&'static str],
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let value = entry.fields.plain("level").to_owned();
        // A level is named as the page prints it.
        let words = labels(&self.resume().language);
        let kind = place.kind;
        let shown = if value.is_empty() {
            ui::muted(text::PROFICIENCY, 14.0, cx)
        } else {
            div()
                .truncate()
                .child(SharedString::from(words.level(kind, &value)))
        };
        let width = if kind == SectionKind::Languages {
            176.0
        } else {
            160.0
        };
        let editor = cx.entity();
        let (section, id) = (place.section.to_owned(), entry.id.clone());
        let button = ui::select(
            SharedString::from(format!("level-{id}")),
            text::PROFICIENCY,
            shown,
            cx,
        )
        .w_full();
        let menu = SharedString::from(format!("levels-{id}"));
        let menu = Menu::new(menu, button, move |_| {
            let choices = levels.iter().map(|level| {
                let (editor, section, id) = (editor.clone(), section.clone(), id.clone());
                menu::item(words.level(kind, level), move |window, cx| {
                    editor.update(cx, |this, cx| {
                        this.change(window, cx, |resume| {
                            edit::set_plain(resume, (&section, &id), "level", level);
                        });
                    });
                })
                .checked(value == **level)
                .into()
            });
            choices.collect()
        });
        div()
            .w(px(width))
            .flex_none()
            .child(menu.wide().least(width))
    }

    fn sortable(
        &self,
        place: Place<'_>,
        label: String,
        top: bool,
        form: impl IntoElement,
        cx: &Context<Self>,
    ) -> AnyElement {
        let grip = Self::grip(place, label, cx);
        let row = h_flex()
            .w_full()
            .gap(px(8.0))
            .when(top, |this| this.items_start())
            .child(grip.when(top, |this| this.mt(px(32.0))))
            .child(div().flex_1().min_w_0().child(form))
            .relative()
            .child(self.anchor(place.entry))
            .when(self.is_dragged(place.entry, cx), |this| this.opacity(0.4));
        Self::makes_room(row, place.section, place.entry, cx).into_any_element()
    }

    pub(super) fn grid_form(
        &mut self,
        section: &Section,
        kind: SectionKind,
        icon: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let levels: &'static [&'static str] = if kind == SectionKind::Skills {
            &SKILL_LEVELS
        } else {
            &LANGUAGE_LEVELS
        };
        let form = v_flex()
            .w_full()
            .gap(px(12.0))
            .child(Self::add_button(&section.id, kind, cx));
        if section.entries.is_empty() {
            return form.child(Self::empty(icon, kind, cx));
        }
        let shows = section.shows_proficiency();
        let ids = section.entries.iter().map(|entry| entry.id.clone());
        let order = self.drawn_order(ids.collect(), cx);
        let rows: Vec<_> = order
            .iter()
            .filter_map(|id| section.entries.iter().find(|entry| entry.id == *id))
            .map(|entry| {
                let place = Place {
                    kind,
                    section: &section.id,
                    entry: &entry.id,
                };
                let input = self.text_input(place, "name", window, cx);
                let row = h_flex()
                    .gap(px(8.0))
                    .child(div().flex_1().min_w_0().child(input))
                    .children(shows.then(|| self.level(place, entry, levels, cx)))
                    .child(self.remove_button(place, cx));
                let name = entry.fields.plain("name").to_owned();
                self.sortable(place, name, false, row, cx)
            })
            .collect();
        let (editor, by_columns, by_level) = (cx.entity(), section.id.clone(), section.id.clone());
        form.child(ui::setting(
            text::COLUMNS,
            ui::segmented(
                "columns",
                &["1", "2"],
                section.column_count() - 1,
                move |index, window, cx| {
                    editor.update(cx, |this, cx| {
                        this.change_section(&by_columns, window, cx, |section| {
                            section.columns = Some((index + 1).into());
                        });
                    });
                },
                cx,
            ),
            cx,
        ))
        .child(ui::setting(
            text::SHOW_PROFICIENCY,
            Switch::new("show-proficiency")
                .checked(shows)
                .accessibility_label(text::SHOW_PROFICIENCY)
                .on_click(cx.listener(move |this, on: &bool, window, cx| {
                    this.change_section(&by_level, window, cx, |section| {
                        section.show_proficiency = Some(*on);
                    });
                })),
            cx,
        ))
        .child(Self::takes_drops(
            v_flex().w_full().gap(px(8.0)).children(rows),
            cx,
        ))
    }

    pub(super) fn certificates_form(
        &mut self,
        section: &Section,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let kind = SectionKind::Certifications;
        let form = v_flex()
            .w_full()
            .gap(px(16.0))
            .child(Self::add_button(&section.id, kind, cx));
        if section.entries.is_empty() {
            return form.child(Self::empty("certificate", kind, cx));
        }
        let ids = section.entries.iter().map(|entry| entry.id.clone());
        let order = self.drawn_order(ids.collect(), cx);
        let count = order.len();
        let rows: Vec<_> = order
            .iter()
            .filter_map(|id| section.entries.iter().find(|entry| entry.id == *id))
            .enumerate()
            .map(|(index, entry)| {
                let place = Place {
                    kind,
                    section: &section.id,
                    entry: &entry.id,
                };
                let row = v_flex()
                    .w_full()
                    .gap(px(12.0))
                    .child(self.first_field(place, "name", window, cx))
                    .child(self.columns(place, &["issuer", "url"], window, cx))
                    .when(index + 1 < count, |this| {
                        this.pb(px(16.0))
                            .border_b_1()
                            .border_color(cx.theme().border)
                    });
                let name = entry.fields.plain("name").to_owned();
                self.sortable(place, name, true, row, cx)
            })
            .collect();
        form.child(Self::takes_drops(
            v_flex().w_full().gap(px(16.0)).children(rows),
            cx,
        ))
    }

    pub(super) fn custom_form(
        &mut self,
        section: &Section,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let list = section.is_list_variant();
        let (editor, id) = (cx.entity(), section.id.clone());
        let variant = ui::segmented(
            "variant",
            &text::custom::VARIANTS,
            usize::from(list),
            move |index, window, cx| {
                editor.update(cx, |this, cx| {
                    this.change(window, cx, |resume| {
                        sections::set_variant(resume, &id, index == 1);
                    });
                });
            },
            cx,
        );
        let form = if list {
            self.dated_form(section, SectionKind::Custom, "list-bullets", window, cx)
        } else {
            self.body_form(section, SectionKind::Custom, window, cx)
        };
        v_flex()
            .w_full()
            .items_start()
            .gap(px(16.0))
            .child(variant)
            .child(form.w_full())
    }
}
