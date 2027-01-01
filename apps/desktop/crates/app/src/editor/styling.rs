//! The Styling tab: the language, the text, the room around it, the contact
//! labels, and the colors.

use std::rc::Rc;
use std::sync::Arc;

use gpui::{
    Anchor, AnyElement, Context, Div, FontFeatures, IntoElement, ParentElement as _, SharedString,
    Styled as _, Window, div, prelude::FluentBuilder as _, px,
};
use gpui_component::{ActiveTheme as _, Disableable as _, h_flex, switch::Switch, v_flex};
use lanjut_core::colors;
use lanjut_core::fonts::{CATALOG, catalog_family, is_serif};
use lanjut_core::labels::LANGUAGES;
use lanjut_core::links::{EMAIL_LABEL, platform_of, printed_links, usable_labels};
use lanjut_core::styling::{
    Group, Hex, Measure, SWATCHES, color_of, density_of, read_hex, set_color, set_density,
};
use lanjut_core::templates::Template;

use super::Editor;
use super::code::MONO;
use super::panel::block_head;
use crate::bar::widest_word;
use crate::copy::editor::{personal, styling as text};
use crate::copy::number;
use crate::field::Field;
use crate::menu::{self, Menu, Row};
use crate::notice::Notice;
use crate::slider::{Change, Scale, slider};
use crate::theme;
use crate::ui::{self, Look};
use crate::word::Word;
use crate::wrong::Framed as _;

/// The block that a check of the readiness scrolls to.
pub(super) const LABELS: &str = "contact-labels-block";

/// Between the label of the document language and the codes.
const LANGUAGE_GAP: f32 = 8.0;

fn shown_value(measure: Measure, value: f64) -> String {
    match measure {
        Measure::Name | Measure::Title | Measure::Body => number::percent(value * 100.0),
        Measure::Lines => number::decimal(&format!("{value:.2}")),
        _ if value.abs() < 0.001 => text::DEFAULT.into(),
        Measure::Sections => format!("{value:+.0} px"),
        Measure::Letters => number::decimal(&format!("{value:+.2} px")),
    }
}

fn level_of(part: &str, ratio: f64) -> &'static str {
    // A rule only has to be seen, so AAA does not exist for it.
    if part != "rule" && ratio >= 7.0 {
        "AAA"
    } else {
        "AA"
    }
}

/// The group of a font in the menu.
fn kind_of(id: &str) -> &'static str {
    let family = catalog_family(Some(id)).unwrap_or_default();
    if is_serif(family) {
        "serif"
    } else if family.contains("Mono") || family == "CourierPrime" {
        "mono"
    } else {
        "sans"
    }
}

impl Editor {
    fn block(
        &self,
        head: (&'static str, Word, Word),
        reset: Option<(Group, Word)>,
        rows: Vec<AnyElement>,
        cx: &mut Context<Self>,
    ) -> Div {
        let reset = reset.map(|(group, label)| {
            ui::enabled(
                ui::icon_button(label, "arrow-counter-clockwise", label, 32.0, cx),
                !group.is_default(self.resume()),
            )
            .on_click(cx.listener(move |this, _, window, cx| {
                this.change(window, cx, |resume| group.reset(resume));
            }))
            .into_any_element()
        });
        v_flex()
            .w_full()
            .py(px(20.0))
            .gap(px(16.0))
            .border_b_1()
            .border_color(cx.theme().border)
            .child(block_head(head.0, head.1, head.2, reset, cx))
            .child(v_flex().w_full().gap(px(12.0)).children(rows))
    }

    fn measure(
        &self,
        id: &'static str,
        label: Word,
        measure: Measure,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let value = measure.read(self.resume());
        let (low, high, step) = measure.range();
        let editor = cx.entity();
        // A letter has no sections, and no titles of entries.
        let rests = self.shows_letter() && matches!(measure, Measure::Sections | Measure::Title);
        let change: Change = Rc::new(move |value, window, cx| {
            editor.update(cx, |this, cx| {
                this.adjust(window, cx, |resume| measure.write(resume, value));
            });
        });
        let control = slider(
            id,
            label,
            value,
            Scale { low, high, step },
            (!rests).then_some(change),
            window,
            cx,
        );
        ui::setting(
            label,
            h_flex()
                .flex_none()
                .gap(px(16.0))
                .child(
                    ui::muted(shown_value(measure, value), 12.0, cx)
                        .text_color(cx.theme().foreground.opacity(0.8))
                        .font_features(FontFeatures(Arc::new(vec![("tnum".into(), 1)]))),
                )
                .child(control),
            cx,
        )
        .into_any_element()
    }

    fn language(&self, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let editor = cx.entity();
        let codes = ["EN", "ID", "FR", "ES", "DE", "PT", "ZH"];
        let place = |id: &str| {
            let is = |code: &&str| code.eq_ignore_ascii_case(id);
            codes.iter().position(is).unwrap_or(0)
        };
        // A long word stays whole, and the codes get narrower for it. On the web
        // the row then runs out of the panel.
        let word = widest_word(text::LANGUAGE.text(), 14.0, window);
        let room = self.panel_width(window) - 33.0 - word - LANGUAGE_GAP - 6.0;
        let least = (room / 7.0).floor().clamp(24.0, ui::SEGMENT);
        ui::setting(
            text::LANGUAGE,
            ui::segments(
                "language",
                &codes,
                place(&self.resume().language),
                least,
                move |index, window, cx| {
                    editor.update(cx, |this, cx| {
                        this.change(window, cx, |resume| {
                            let code = codes[index].to_ascii_lowercase();
                            if LANGUAGES.iter().any(|language| language.id == code) {
                                resume.language = code;
                            }
                        });
                    });
                },
                cx,
            ),
            cx,
        )
        .gap(px(LANGUAGE_GAP))
        .into_any_element()
    }

    /// Some templates print the contacts as one line of text.
    fn contact_icons(&self, cx: &mut Context<Self>) -> AnyElement {
        let has_icons = Template::of(self.resume()).has_icons();
        ui::setting(
            text::ICONS,
            Switch::new("contact-icons")
                .checked(has_icons && self.resume().show_icons.unwrap_or(true))
                .disabled(!has_icons)
                .accessibility_label(text::ICONS)
                .on_click(cx.listener(|this, on: &bool, window, cx| {
                    this.change(window, cx, |resume| resume.show_icons = Some(*on));
                })),
            cx,
        )
        .into_any_element()
    }

    fn font(&self, cx: &mut Context<Self>) -> AnyElement {
        let current = self.resume().font.clone().unwrap_or_default();
        let shown = catalog_family(Some(&current)).map_or(text::DEFAULT, |_| {
            let font = CATALOG.iter().find(|font| font.0 == current);
            font.map_or(text::DEFAULT, |font| Word::Own(font.2))
        });
        let editor = cx.entity();
        let button = ui::select("font", text::FONT, shown, cx).flex_none();
        let menu = Menu::new("fonts", button, move |_| {
            let item = |id: &'static str, label: Word| {
                let editor = editor.clone();
                menu::item(label, move |window, cx| {
                    editor.update(cx, |this, cx| {
                        this.change(window, cx, |resume| {
                            resume.font = (!id.is_empty()).then(|| id.into());
                        });
                    });
                })
                .checked(current == id)
                .into()
            };
            let groups = text::FONT_GROUPS.iter().flat_map(|(kind, name)| {
                let fonts = CATALOG.iter().filter(|font| kind_of(font.0) == *kind);
                std::iter::once(Row::Label((*name).into()))
                    .chain(fonts.map(|font| item(font.0, Word::Own(font.2))))
            });
            std::iter::once(item("", text::DEFAULT))
                .chain(groups)
                .collect()
        });
        ui::setting(
            text::FONT,
            menu.anchor(Anchor::TopRight, 4.0).least(176.0),
            cx,
        )
        .into_any_element()
    }

    fn density(&self, cx: &mut Context<Self>) -> AnyElement {
        let editor = cx.entity();
        ui::setting(
            text::DENSITY,
            ui::segmented(
                "density",
                &text::DENSITIES,
                density_of(self.resume()).unwrap_or(usize::MAX),
                move |index, window, cx| {
                    editor.update(cx, |this, cx| {
                        this.change(window, cx, |resume| set_density(resume, index));
                    });
                },
                cx,
            ),
            cx,
        )
        .into_any_element()
    }

    fn contact_labels(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let header = &self.resume().header;
        let email = header.fields.plain("email").trim().to_owned();
        let mut rows = Vec::new();
        if !email.is_empty() {
            rows.push((EMAIL_LABEL.to_owned(), text::EMAIL, email));
        }
        rows.extend(printed_links(header).into_iter().map(|link| {
            let label = platform_of(link.platform).map_or("", |platform| platform.label);
            let name = personal::platform(link.platform, label);
            (link.id, name, link.url.trim().to_owned())
        }));
        if rows.is_empty() {
            return vec![
                ui::muted(ui::email::whole(text::LABELS_EMPTY), 14.0, cx).into_any_element(),
            ];
        }
        let used = usable_labels(self.resume().contact_labels.as_ref(), header);
        let mut fields: Vec<_> = rows
            .into_iter()
            .map(|(key, name, address)| {
                let state = self.line(Field::ContactLabel(key), "", window, cx);
                // The address can change while its label stays.
                state.update(cx, |state, cx| state.set_placeholder(address, window, cx));
                v_flex()
                    .w_full()
                    .gap(px(12.0))
                    .child(ui::muted(name, 14.0, cx))
                    .child(ui::field(&state, name, cx))
                    .into_any_element()
            })
            .collect();
        if !used.is_empty() {
            let body = if used.contains_key(EMAIL_LABEL) {
                format!(
                    "{} {}",
                    text::LABELS_WARNING_BODY,
                    text::LABELS_EMAIL_WARNING
                )
            } else {
                text::LABELS_WARNING_BODY.into()
            };
            fields.push(
                Notice::warning("contact-labels", ui::email::whole(body))
                    .title(text::LABELS_WARNING)
                    .into_any_element(),
            );
        }
        fields
    }

    fn swatch(
        &self,
        part: &'static str,
        color: Option<&'static str>,
        label: Word,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let current = color_of(self.resume(), part);
        let on = current.as_deref() == color;
        let sign = match color {
            Some(hex) => div()
                .size(px(16.0))
                .rounded_full()
                .bg(theme::hex(hex))
                .into_any_element(),
            None => ui::plain_icon("prohibit", cx).into_any_element(),
        };
        ui::small(ui::button(
            SharedString::from(format!("{part}-{}", color.unwrap_or("template"))),
            Look::Ghost,
            cx,
        ))
        .w(px(36.0))
        .px(px(0.0))
        .accessibility_label(label)
        .tooltip(label)
        .toggled(on)
        .when(on, |this| this.bg(cx.theme().muted))
        .child(sign)
        .on_click(cx.listener(move |this, _, window, cx| {
            this.change(window, cx, |resume| set_color(resume, part, color));
        }))
    }

    fn color(
        &mut self,
        part: &'static str,
        name: Word,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let color = color_of(self.resume(), part);
        let badge = color.map(|hex| {
            let ratio = colors::contrast_on_paper(&hex);
            div()
                .px(px(8.0))
                .py(px(2.0))
                .rounded_full()
                .bg(cx.theme().muted)
                .text_size(px(12.0))
                .line_height(px(16.0))
                .font_weight(gpui::FontWeight::MEDIUM)
                .child(text::contrast(level_of(part, ratio), ratio))
        });
        let state = self.line(Field::Color(part), text::HEX_PLACEHOLDER, window, cx);
        let problem = match read_hex(part, &state.read(cx).value()) {
            Hex::Invalid => Some(text::HEX_INVALID.into()),
            Hex::Low(ratio) => Some(text::too_light(ratio, colors::contrast_floor(part))),
            _ => None,
        };
        let swatches = std::iter::once((None, text::TEMPLATE_COLOR))
            .chain(
                SWATCHES
                    .iter()
                    .map(|(name, hex)| (Some(*hex), text::swatch(name))),
            )
            .map(|(hex, label)| self.swatch(part, hex, label, cx).into_any_element())
            .collect::<Vec<_>>();
        v_flex()
            .w_full()
            .gap(px(8.0))
            .child(
                h_flex()
                    .justify_between()
                    .child(ui::muted(name, 14.0, cx))
                    .children(badge),
            )
            .child(h_flex().flex_wrap().gap(px(4.0)).children(swatches))
            .child(
                ui::field(&state, text::HEX, cx)
                    .font_family(MONO)
                    .framed(problem.is_some(), cx),
            )
            .child(crate::wrong::wrong(
                SharedString::from(format!("wrong-{part:?}")),
                problem,
                8.0,
            ))
            .into_any_element()
    }

    pub(super) fn styling_tab(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let general = vec![self.language(window, cx), self.contact_icons(cx)];
        let typography = vec![
            self.font(cx),
            self.measure("name-size", text::NAME_SIZE, Measure::Name, window, cx),
            self.measure("title-size", text::TITLE_SIZE, Measure::Title, window, cx),
            self.measure("body-size", text::BODY_SIZE, Measure::Body, window, cx),
        ];
        let spacing = vec![
            self.density(cx),
            self.measure("sections", text::SECTIONS, Measure::Sections, window, cx),
            self.measure("lines", text::LINES, Measure::Lines, window, cx),
            self.measure("letters", text::LETTERS, Measure::Letters, window, cx),
        ];
        let labels = self.contact_labels(window, cx);
        let colors = text::PARTS
            .iter()
            .map(|(part, name)| self.color(part, *name, window, cx))
            .collect();
        v_flex()
            .w_full()
            .px(px(16.0))
            .child(self.block(
                ("globe-simple", text::GENERAL, text::GENERAL_HINT),
                None,
                general,
                cx,
            ))
            .child(self.block(
                ("text-aa", text::TYPOGRAPHY, text::TYPOGRAPHY_HINT),
                Some((Group::Typography, text::RESET_TYPOGRAPHY)),
                typography,
                cx,
            ))
            .child(self.block(
                (
                    "arrows-out-line-vertical",
                    text::SPACING,
                    text::SPACING_HINT,
                ),
                Some((Group::Spacing, text::RESET_SPACING)),
                spacing,
                cx,
            ))
            .child(
                self.block(
                    ("tag", text::LABELS, text::LABELS_HINT),
                    Some((Group::ContactLabels, text::RESET_LABELS)),
                    labels,
                    cx,
                )
                .relative()
                .child(self.anchor(LABELS)),
            )
            .child(
                self.block(
                    ("palette", text::COLORS, text::COLORS_HINT),
                    Some((Group::Colors, text::RESET_COLORS)),
                    colors,
                    cx,
                )
                .border_b_0(),
            )
    }
}
