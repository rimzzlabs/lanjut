//! The personal form, and the links of the header.

use std::cell::Cell;
use std::rc::Rc;

use gpui::{
    AnyElement, Context, Div, IntoElement, ParentElement as _, SharedString, Styled as _, Window,
    div, prelude::FluentBuilder as _, px,
};
use gpui_component::{ActiveTheme as _, h_flex, v_flex};
use lanjut_core::edit;
use lanjut_core::links::{self, Link, MAX_LINKS, editable_links, platform_of};

use super::Editor;
use crate::copy::editor::personal as text;
use crate::field::Field;
use crate::icons;
use crate::menu::{self, Menu, Row};
use crate::ui::{self, Look};
use crate::word::Word;
use crate::wrong::Framed as _;

fn name_of(platform: &str) -> Word {
    let label = platform_of(platform).map_or("", |platform| platform.label);
    text::platform(platform, label)
}

impl Editor {
    pub(super) fn header_field(
        &mut self,
        key: &'static str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let (label, placeholder) = text::field(key);
        let state = self.line(Field::Header(key), placeholder, window, cx);
        let field = ui::field(&state, label, cx);
        // A profile takes its name from it.
        if !(self.of_profile && key == "firstName") {
            return ui::form_field(label, field);
        }
        let star = div()
            .text_color(cx.theme().danger)
            .line_height(px(19.0))
            .child("*");
        let label = h_flex().gap(px(2.0)).child(ui::label(label)).child(star);
        v_flex()
            .w_full()
            .min_w_0()
            .gap(px(12.0))
            .child(label)
            .child(field)
    }

    pub(crate) fn pick_platform(
        &mut self,
        id: &str,
        platform: &'static str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(link) = crate::field::link_of(self.resume(), id) else {
            return;
        };
        if link.platform == platform {
            return;
        }
        // Each platform of a row remembers what it held.
        if !link.url.trim().is_empty() {
            let before = (id.to_owned(), link.platform);
            self.link_memory.insert(before, link.url.clone());
        }
        let known = self.link_memory.get(&(id.to_owned(), platform)).cloned();
        let url = known.unwrap_or_else(|| links::switched(&link, platform));
        self.change(window, cx, |resume| {
            edit::set_link(resume, id, "platform", platform);
            edit::set_link(resume, id, "url", &url);
        });
    }

    fn platform_menu(
        link: &Link,
        inner: Option<Rc<Cell<bool>>>,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let (editor, id, chosen) = (cx.entity(), link.id.clone(), link.platform);
        // On the gray of an open section the light border needs a white ground.
        let colors = crate::theme::extra(cx);
        let look = if colors.dark {
            Look::Ghost
        } else {
            Look::Outline
        };
        let button = ui::button(SharedString::from(format!("platform-{id}")), look, cx)
            .when(colors.dark, |this| {
                this.border_1()
                    .border_color(colors.outline_border)
                    .bg(colors.field)
            })
            .w(px(58.0))
            .flex_none()
            .accessibility_label(format!("{}: {}", text::PLATFORM, name_of(chosen)))
            .child(
                ui::content()
                    .child(icons::platform(chosen).text_color(cx.theme().foreground))
                    .child(ui::quiet_icon("caret-down", cx)),
            );
        let menu = SharedString::from(format!("platforms-{id}"));
        Menu::new(menu, button, move |_| {
            let rows = text::GROUPS.iter().flat_map(|(group, ids)| {
                let choices = ids.iter().map(|platform| {
                    let (editor, id) = (editor.clone(), id.clone());
                    menu::item(name_of(platform), move |window, cx| {
                        editor.update(cx, |this, cx| {
                            this.pick_platform(&id, platform, window, cx);
                        });
                    })
                    .drawn(|ink| icons::platform(platform).text_color(ink).into_any_element())
                    .checked(*platform == chosen)
                    .into()
                });
                std::iter::once(Row::Label((*group).into())).chain(choices)
            });
            rows.collect()
        })
        .least(240.0)
        .tells(inner)
    }

    /// A link with its platform. In the form on the page it cannot go away,
    /// and `inner` says whether its list of platforms is open.
    pub(super) fn link_row(
        &mut self,
        link: &Link,
        inner: Option<Rc<Cell<bool>>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let platform = platform_of(link.platform);
        let prefix = platform.and_then(|platform| platform.prefix).unwrap_or("");
        let placeholder = if prefix.is_empty() {
            text::URL_PLACEHOLDER
        } else {
            text::HANDLE_PLACEHOLDER
        };
        let state = self.line(Field::LinkUrl(link.id.clone()), "", window, cx);
        state.update(cx, |state, cx| {
            state.set_placeholder(placeholder, window, cx)
        });
        let name = name_of(link.platform);
        let shown = if prefix.is_empty() || links::is_off_prefix(link.platform, &link.url) {
            "https://".to_owned()
        } else {
            prefix.to_owned()
        };
        let wrong = self.left_links.contains(&link.id) && links::is_unusable(link);
        let input =
            ui::prefixed(ui::field(&state, text::address(&name), cx), shown, cx).framed(wrong, cx);
        let id = link.id.clone();
        let stays = inner.is_some();
        v_flex()
            .w_full()
            .gap(px(6.0))
            .child(
                h_flex()
                    .w_full()
                    .gap(px(8.0))
                    .child(Self::platform_menu(link, inner, cx))
                    .child(div().flex_1().min_w_0().child(input))
                    .children((!stays).then(|| {
                        ui::button(
                            SharedString::from(format!("remove-link-{id}")),
                            Look::Ghost,
                            cx,
                        )
                        .size(px(36.0))
                        .px(px(0.0))
                        .accessibility_label(text::remove(&name))
                        .tooltip(text::remove(&name))
                        .child(ui::quiet_icon("x", cx))
                        .on_click(cx.listener(
                            move |this, _, window, cx| {
                                this.change(window, cx, |resume| edit::remove_link(resume, &id));
                            },
                        ))
                    })),
            )
            .child(crate::wrong::wrong(
                SharedString::from(format!("wrong-{}", link.id)),
                wrong.then_some(text::NOT_AN_ADDRESS),
                6.0,
            ))
    }

    /// In a section of the panel, the web puts more room under a text.
    fn links_field(
        &mut self,
        in_section: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let links = editable_links(&self.resume().header);
        let full = links.len() >= MAX_LINKS;
        let rows: Vec<_> = links
            .iter()
            .map(|link| self.link_row(link, None, window, cx).into_any_element())
            .collect();
        let label = if full {
            text::links_full()
        } else {
            text::ADD_LINK.into()
        };
        v_flex()
            .w_full()
            .gap(px(12.0))
            .child(ui::label(text::LINKS).line_height(px(20.0)).h(px(20.0)))
            .child(
                ui::hint(text::links_hint(), cx)
                    .when(rows.is_empty(), |this| this.mt(px(-4.0)))
                    .when(in_section, |this| this.mb(px(16.0))),
            )
            .when(!rows.is_empty(), |this| {
                this.child(v_flex().w_full().gap(px(8.0)).children(rows))
            })
            .child(
                h_flex().child(
                    ui::enabled(
                        ui::labeled("add-link", Look::Outline, "plus", label, cx),
                        !full,
                    )
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.change(window, cx, edit::add_next_link);
                    })),
                ),
            )
    }

    /// The personal form. `under_names` is what the names give rise to.
    pub(super) fn personal_form(
        &mut self,
        under_names: Option<AnyElement>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let mut pair = |this: &mut Self, keys: [&'static str; 2], cx: &mut Context<Self>| {
            let fields = keys.map(|key| this.header_field(key, window, cx));
            div()
                .grid()
                .grid_cols(2)
                .gap(px(12.0))
                .w_full()
                .children(fields)
        };
        let names = pair(self, ["firstName", "lastName"], cx);
        let places = pair(self, ["city", "country"], cx);
        let links = self.links_field(under_names.is_none(), window, cx);
        v_flex()
            .w_full()
            .gap(px(28.0))
            .child(self.photo_field(window, cx))
            .child(names)
            .children(under_names)
            .child(self.header_field("jobTitle", window, cx))
            .child(self.header_field("email", window, cx))
            .child(links)
            .child(places)
            .child(self.header_field("phone", window, cx).child(ui::muted(
                text::PHONE_HINT,
                14.0,
                cx,
            )))
    }
}
