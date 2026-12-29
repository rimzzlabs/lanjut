//! The forms beside the preview: the document, the header, and each section.

use gpui::{
    AnyElement, Context, Entity, InteractiveElement as _, IntoElement, ParentElement as _,
    SharedString, Styled as _, Window, div, prelude::FluentBuilder as _, px,
};
use gpui_component::{
    ActiveTheme as _, Disableable as _, Icon, Sizable as _,
    button::{Button, ButtonVariants as _},
    h_flex,
    input::{Input as LineInput, Textarea, TextareaState},
    menu::{DropdownMenu as _, PopupMenuItem},
    scroll::ScrollableElement as _,
    switch::Switch,
    v_flex,
};
use gpui_kit_assets::IconName;
use lanjut_core::edit;
use lanjut_core::fonts::CATALOG;
use lanjut_core::labels::{LANGUAGE_LEVELS, LANGUAGES, SKILL_LEVELS};
use lanjut_core::layout::Template;
use lanjut_core::links::{MAX_LINKS, PLATFORMS, editable_links, platform_of};
use lanjut_core::model::{Entry, Resume, Section};
use lanjut_core::registry::{FieldKind, FieldSchema, HEADER_FIELDS, SectionKind};

use crate::copy::{self, editor as text, rich};
use crate::editor::{Bold, Editor, Italic, Panel};
use crate::field::Field;
use crate::theme;

type Pick = fn(&mut Resume, &str, &str);

/// A menu that shows the current choice and changes the résumé.
struct Choice {
    id: SharedString,
    label: &'static str,
    /// What the menu changes, such as the id of a link.
    target: String,
    current: String,
    options: Vec<(String, SharedString)>,
    pick: Pick,
}

impl Choice {
    fn button(self, cx: &mut Context<Editor>) -> impl IntoElement + use<> {
        let shown = self
            .options
            .iter()
            .find(|option| option.0 == self.current)
            .map_or_else(|| self.current.clone().into(), |option| option.1.clone());
        let editor = cx.entity();
        let Self {
            target,
            current,
            options,
            pick,
            ..
        } = self;
        Button::new(self.id)
            .outline()
            .label(shown)
            .accessibility_label(self.label)
            .w(px(156.0))
            .justify_between()
            .dropdown_caret(true)
            .dropdown_menu(move |menu, _, _| {
                options
                    .iter()
                    .fold(menu.scrollable(true).max_h(px(360.0)), |menu, option| {
                        let (value, label) = option.clone();
                        let (editor, target) = (editor.clone(), target.clone());
                        menu.item(
                            PopupMenuItem::new(label)
                                .checked(value == current)
                                .on_click(move |_, window, cx| {
                                    editor.update(cx, |editor, cx| {
                                        editor.change(window, cx, |resume| {
                                            pick(resume, &target, &value);
                                        });
                                    });
                                }),
                        )
                    })
            })
    }
}

fn labeled(label: impl Into<SharedString>, control: impl IntoElement) -> gpui::Div {
    v_flex()
        .gap_1()
        .min_w_0()
        .child(
            div()
                .text_sm()
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .child(label.into()),
        )
        .child(control)
}

fn icon_button(id: String, icon: IconName, label: &'static str) -> Button {
    Button::new(SharedString::from(id))
        .ghost()
        .small()
        .icon(icon)
        .accessibility_label(label)
        .tooltip(label)
}

/// A row that opens and closes what is under it.
fn disclosure(id: String, title: String, open: bool) -> Button {
    let chevron = if open {
        IconName::ChevronDown
    } else {
        IconName::ChevronRight
    };
    Button::new(SharedString::from(id))
        .ghost()
        .flex_1()
        .min_w_0()
        .px_2()
        .aria_expanded(open)
        .accessibility_label(title.clone())
        .child(
            h_flex()
                .w_full()
                .min_w_0()
                .gap_2()
                .child(Icon::new(chevron).small())
                .child(div().min_w_0().truncate().child(title)),
        )
}

/// Two columns keep the dates side by side, so the field before them, or the
/// last one, takes the whole row when it would stand alone.
fn takes_row(fields: &[FieldSchema], index: usize) -> bool {
    let is_date = |field: &FieldSchema| field.key.ends_with("Date");
    let field = &fields[index];
    if field.kind == FieldKind::Rich {
        return true;
    }
    let ends = fields
        .get(index + 1)
        .is_none_or(|next| next.kind == FieldKind::Rich || is_date(next));
    !is_date(field) && ends && index % 2 == 0
}

/// The heading of a section, or the name of its type when it has none.
fn section_name(section: &Section) -> String {
    let title = section.title.trim();
    if title.is_empty() {
        match section.kind() {
            Some(kind) => kind.default_title().into(),
            None => section.type_id.clone(),
        }
    } else {
        title.into()
    }
}

/// The first texts of an entry, to tell it from the others.
fn entry_name(section: &Section, entry: &Entry) -> String {
    let names: Vec<_> = section
        .entry_fields()
        .iter()
        .filter(|field| field.kind == FieldKind::Plain && !field.key.ends_with("Date"))
        .map(|field| entry.fields.plain(field.key).trim())
        .filter(|text| !text.is_empty())
        .take(2)
        .collect();
    if names.is_empty() {
        text::EMPTY_ENTRY.into()
    } else {
        names.join(" · ")
    }
}

/// Puts Markdown marks around the selected text, or before each of its lines.
fn mark(selected: &str, before: &str, after: &str, each_line: bool) -> String {
    if !each_line {
        return format!("{before}{selected}{after}");
    }
    selected
        .split('\n')
        .map(|line| format!("{before}{line}"))
        .collect::<Vec<_>>()
        .join("\n")
}

fn insert(
    state: &Entity<TextareaState>,
    marks: (&'static str, &'static str, bool),
    window: &mut Window,
    cx: &mut gpui::App,
) {
    state.update(cx, |state, cx| {
        let next = mark(&state.selected_value(), marks.0, marks.1, marks.2);
        state.replace(next, window, cx);
        state.focus(window, cx);
    });
}

impl Editor {
    pub(crate) fn form(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let sections = self.resume().sections.clone();
        let movable: Vec<_> = sections
            .iter()
            .filter(|section| section.kind() != Some(SectionKind::Summary))
            .map(|section| section.id.clone())
            .collect();
        let mut column = v_flex()
            .w_full()
            .p_4()
            .gap_3()
            .child(self.document_card(window, cx))
            .child(self.header_card(window, cx));
        for section in &sections {
            column = column.child(self.section_card(section, &movable, window, cx));
        }
        let column = column.child(self.add_section_buttons(cx));
        div()
            .size_full()
            .child(column)
            .overflow_y_scrollbar()
            .into_any_element()
    }

    fn is_open(&self, panel: &Panel) -> bool {
        self.panel.as_ref() == Some(panel)
    }

    /// A card with a heading that opens and closes it.
    fn card(
        &self,
        panel: Panel,
        title: String,
        muted: bool,
        tools: Option<AnyElement>,
        body: Option<AnyElement>,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let open = self.is_open(&panel);
        let id = match &panel {
            Panel::Document => "card-document".to_string(),
            Panel::Header => "card-header".to_string(),
            Panel::Section(id) => format!("card-{id}"),
        };
        v_flex()
            .w_full()
            .flex_none()
            .rounded(cx.theme().radius_lg)
            .border_1()
            .border_color(cx.theme().border)
            .bg(theme::card(cx))
            .child(
                h_flex()
                    .p_1p5()
                    .gap_1()
                    .child(
                        disclosure(id, title, open)
                            .when(muted, |this| this.text_color(cx.theme().muted_foreground))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.panel = (!this.is_open(&panel)).then(|| panel.clone());
                                this.entry = None;
                                cx.notify();
                            })),
                    )
                    .children(tools),
            )
            .children(body.map(|body| div().px_4().pb_4().pt_1().child(body)))
    }

    fn text_field(
        &mut self,
        field: Field,
        label: &'static str,
        placeholder: &'static str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> gpui::Div {
        let state = self.line(field, placeholder, window, cx);
        labeled(label, LineInput::new(&state).aria_label(label))
    }

    fn document_card(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let body = self
            .is_open(&Panel::Document)
            .then(|| self.document_form(window, cx).into_any_element());
        self.card(
            Panel::Document,
            text::DOCUMENT.into(),
            false,
            None,
            body,
            cx,
        )
    }

    fn document_form(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let name = self.text_field(
            Field::Title,
            text::FILE_NAME,
            copy::library::UNTITLED,
            window,
            cx,
        );
        let resume = self.resume();
        let (template, language) = (resume.template_id.clone(), resume.language.clone());
        let font = resume.font.clone().unwrap_or_default();
        let icons = resume.show_icons.unwrap_or(true);
        let template = Choice {
            id: "template".into(),
            label: text::TEMPLATE,
            target: String::new(),
            current: template,
            options: Template::ALL
                .iter()
                .map(|template| (template.id().into(), template.name().into()))
                .collect(),
            pick: |resume, _, value| resume.template_id = value.into(),
        };
        let language = Choice {
            id: "language".into(),
            label: text::LANGUAGE,
            target: String::new(),
            current: language,
            options: LANGUAGES
                .iter()
                .map(|labels| (labels.id.into(), labels.name.into()))
                .collect(),
            pick: |resume, _, value| resume.language = value.into(),
        };
        let fonts = CATALOG.iter().map(|font| (font.0.into(), font.2.into()));
        let font = Choice {
            id: "font".into(),
            label: text::FONT,
            target: String::new(),
            current: font,
            options: std::iter::once((String::new(), text::TEMPLATE_FONT.into()))
                .chain(fonts)
                .collect(),
            pick: |resume, _, value| {
                resume.font = (!value.is_empty()).then(|| value.to_string());
            },
        };
        v_flex()
            .gap_4()
            .child(name)
            .child(
                h_flex()
                    .gap_4()
                    .flex_wrap()
                    .child(labeled(text::TEMPLATE, template.button(cx)))
                    .child(labeled(text::LANGUAGE, language.button(cx)))
                    .child(labeled(text::FONT, font.button(cx))),
            )
            .child(
                Switch::new("icons")
                    .label(text::ICONS)
                    .checked(icons)
                    .on_change(cx.listener(|this, on: &bool, window, cx| {
                        let on = *on;
                        this.change(window, cx, |resume| resume.show_icons = Some(on));
                    })),
            )
    }

    fn header_card(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let body = self
            .is_open(&Panel::Header)
            .then(|| self.header_form(window, cx).into_any_element());
        self.card(Panel::Header, text::HEADER.into(), false, None, body, cx)
    }

    fn header_form(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let mut grid = div().grid().grid_cols(2).gap_3();
        for schema in HEADER_FIELDS {
            grid = grid.child(self.text_field(
                Field::Header(schema.key),
                schema.label,
                schema.placeholder,
                window,
                cx,
            ));
        }
        let links = editable_links(&self.resume().header);
        let count = self.resume().header.links.as_ref().map_or(0, Vec::len);
        let mut list = v_flex().gap_2();
        for link in links {
            let platform = Choice {
                id: format!("platform-{}", link.id).into(),
                label: text::LINKS,
                target: link.id.clone(),
                current: link.platform.into(),
                options: PLATFORMS
                    .iter()
                    .map(|platform| (platform.id.into(), platform.label.into()))
                    .collect(),
                pick: |resume, id, value| edit::set_link(resume, id, "platform", value),
            };
            let input = self.line(
                Field::LinkUrl(link.id.clone()),
                text::LINK_PLACEHOLDER,
                window,
                cx,
            );
            let name = platform_of(link.platform).map_or(text::LINK_ADDRESS, |known| known.label);
            let remove = format!("remove-link-{}", link.id);
            list = list.child(
                h_flex()
                    .gap_2()
                    .child(platform.button(cx))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .child(LineInput::new(&input).aria_label(name)),
                    )
                    .child(
                        icon_button(remove, IconName::Trash, text::REMOVE_LINK).on_click(
                            cx.listener(move |this, _, window, cx| {
                                this.change(window, cx, |resume| {
                                    edit::remove_link(resume, &link.id);
                                });
                            }),
                        ),
                    ),
            );
        }
        let add = Button::new("add-link")
            .outline()
            .small()
            .icon(IconName::Plus)
            .label(text::ADD_LINK)
            .disabled(count >= MAX_LINKS)
            .on_click(cx.listener(|this, _, window, cx| {
                this.change(window, cx, |resume| edit::add_link(resume, "website"));
            }));
        v_flex()
            .gap_4()
            .child(grid)
            .child(labeled(text::LINKS, list))
            .child(h_flex().child(add))
    }

    fn section_card(
        &mut self,
        section: &Section,
        movable: &[String],
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let panel = Panel::Section(section.id.clone());
        let body = self
            .is_open(&panel)
            .then(|| self.section_form(section, window, cx));
        let hidden = section.is_hidden();
        let place = movable.iter().position(|id| *id == section.id);
        let mover = |up: bool, disabled: bool, cx: &mut Context<Self>| {
            let id = section.id.clone();
            let (icon, label, name) = if up {
                (IconName::ArrowUp, text::MOVE_UP, "up")
            } else {
                (IconName::ArrowDown, text::MOVE_DOWN, "down")
            };
            icon_button(format!("{name}-{id}"), icon, label)
                .disabled(disabled)
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.change(window, cx, |resume| edit::move_section(resume, &id, up));
                }))
        };
        let (icon, label) = if hidden {
            (IconName::EyeOff, text::SHOW)
        } else {
            (IconName::Eye, text::HIDE)
        };
        let id = section.id.clone();
        let tools = h_flex()
            .flex_none()
            .when_some(place, |this, place| {
                this.child(mover(true, place == 0, cx)).child(mover(
                    false,
                    place + 1 == movable.len(),
                    cx,
                ))
            })
            .child(
                icon_button(format!("hide-{id}"), icon, label).on_click(cx.listener(
                    move |this, _, window, cx| {
                        this.change(window, cx, |resume| edit::set_hidden(resume, &id, !hidden));
                    },
                )),
            );
        self.card(
            panel,
            section_name(section),
            hidden,
            Some(tools.into_any_element()),
            body,
            cx,
        )
    }

    fn section_form(
        &mut self,
        section: &Section,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let Some(kind) = section.kind() else {
            return div()
                .text_sm()
                .text_color(cx.theme().muted_foreground)
                .child(text::UNKNOWN_SECTION)
                .into_any_element();
        };
        let title = self.text_field(
            Field::SectionTitle(section.id.clone()),
            text::SECTION_TITLE,
            kind.default_title(),
            window,
            cx,
        );
        let content = if section.is_body() {
            self.body_form(section, window, cx).into_any_element()
        } else if kind.is_grid() {
            self.grid_form(section, kind, window, cx).into_any_element()
        } else {
            self.entries_form(section, window, cx).into_any_element()
        };
        let id = section.id.clone();
        v_flex()
            .gap_4()
            .child(title)
            .child(content)
            .when(kind == SectionKind::Custom, |this| {
                this.child(
                    h_flex().child(
                        Button::new(SharedString::from(format!("remove-section-{id}")))
                            .outline()
                            .small()
                            .icon(IconName::Trash)
                            .label(text::REMOVE_SECTION)
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.panel = None;
                                this.change(window, cx, |resume| {
                                    edit::remove_custom_section(resume, &id);
                                });
                            })),
                    ),
                )
            })
            .into_any_element()
    }

    /// Rich text as Markdown, with buttons that write the marks.
    fn rich_field(
        &mut self,
        field: Field,
        label: &'static str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let id = format!("{field:?}");
        let state = self.area(field, window, cx);
        let tools = [
            (IconName::Bold, rich::BOLD, ("**", "**", false)),
            (IconName::Italic, rich::ITALIC, ("*", "*", false)),
            (IconName::List, rich::BULLETS, ("- ", "", true)),
            (IconName::ListOrdered, rich::NUMBERS, ("1. ", "", true)),
            (IconName::Link, rich::LINK, ("[", "](https://)", false)),
        ];
        let tools = h_flex().children(tools.into_iter().map(|(icon, label, marks)| {
            let state = state.clone();
            icon_button(format!("{label}-{id}"), icon, label)
                .on_click(move |_, window, cx| insert(&state, marks, window, cx))
        }));
        let (bold, italic) = (state.clone(), state.clone());
        labeled(
            label,
            v_flex()
                .gap_1()
                .child(tools)
                .child(
                    div()
                        .on_action(move |_: &Bold, window, cx| {
                            insert(&bold, ("**", "**", false), window, cx);
                        })
                        .on_action(move |_: &Italic, window, cx| {
                            insert(&italic, ("*", "*", false), window, cx);
                        })
                        .child(Textarea::new(&state).aria_label(label)),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(cx.theme().muted_foreground)
                        .child(rich::HINT),
                ),
        )
    }

    fn body_form(
        &mut self,
        section: &Section,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let Some(entry) = section.entries.first() else {
            let id = section.id.clone();
            return h_flex().child(self.add_entry_button(id, true, cx));
        };
        let field = Field::Entry {
            section: section.id.clone(),
            entry: entry.id.clone(),
            key: "body",
            kind: FieldKind::Rich,
        };
        let label = section
            .entry_fields()
            .first()
            .map_or("", |schema| schema.label);
        div().child(self.rich_field(field, label, window, cx))
    }

    fn add_entry_button(
        &self,
        section: String,
        body: bool,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        Button::new(SharedString::from(format!("add-{section}")))
            .outline()
            .small()
            .icon(IconName::Plus)
            .label(text::ADD_ENTRY)
            .on_click(cx.listener(move |this, _, window, cx| {
                let mut added = None;
                this.change(window, cx, |resume| {
                    if body {
                        edit::ensure_body(resume, &section);
                    } else {
                        added = edit::add_entry(resume, &section);
                    }
                });
                this.entry = added;
            }))
    }

    fn remove_entry_button(
        &self,
        section: &Section,
        entry: &Entry,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let (section, entry) = (section.id.clone(), entry.id.clone());
        icon_button(
            format!("remove-{entry}"),
            IconName::Trash,
            text::REMOVE_ENTRY,
        )
        .on_click(cx.listener(move |this, _, window, cx| {
            this.change(window, cx, |resume| {
                edit::remove_entry(resume, &section, &entry);
            });
        }))
    }

    fn entry_field(
        &mut self,
        section: &Section,
        entry: &Entry,
        schema: &FieldSchema,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let field = Field::Entry {
            section: section.id.clone(),
            entry: entry.id.clone(),
            key: schema.key,
            kind: schema.kind,
        };
        match schema.kind {
            FieldKind::Rich => self
                .rich_field(field, schema.label, window, cx)
                .into_any_element(),
            FieldKind::Plain => {
                let date = schema.key.ends_with("Date");
                self.text_field(field, schema.label, schema.placeholder, window, cx)
                    .when(date, |this| {
                        this.child(
                            div()
                                .text_xs()
                                .text_color(cx.theme().muted_foreground)
                                .child(text::DATE_HINT),
                        )
                    })
                    .into_any_element()
            }
        }
    }

    fn entries_form(
        &mut self,
        section: &Section,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let mut list = v_flex().gap_2();
        for entry in &section.entries {
            let open = self.entry.as_deref() == Some(entry.id.as_str());
            let mut fields = div().grid().grid_cols(2).gap_3().px_3().pb_3();
            if open {
                let schemas = section.entry_fields();
                for (index, schema) in schemas.iter().enumerate() {
                    let field = self.entry_field(section, entry, schema, window, cx);
                    fields = fields.child(
                        div()
                            .min_w_0()
                            .when(takes_row(schemas, index), |this| this.col_span_full())
                            .child(field),
                    );
                }
            }
            let id = entry.id.clone();
            list = list.child(
                v_flex()
                    .rounded(cx.theme().radius)
                    .border_1()
                    .border_color(cx.theme().border)
                    .child(
                        h_flex()
                            .p_1()
                            .gap_1()
                            .child(
                                disclosure(format!("entry-{id}"), entry_name(section, entry), open)
                                    .small()
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.entry = (!open).then(|| id.clone());
                                        cx.notify();
                                    })),
                            )
                            .child(self.remove_entry_button(section, entry, cx)),
                    )
                    .when(open, |this| this.child(fields)),
            );
        }
        v_flex()
            .gap_3()
            .when(section.entries.is_empty(), |this| {
                this.child(empty_note(cx))
            })
            .child(list)
            .child(h_flex().child(self.add_entry_button(section.id.clone(), false, cx)))
    }

    /// Skills and languages: one row for each, with its level.
    fn grid_form(
        &mut self,
        section: &Section,
        kind: SectionKind,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let levels: &[&str] = if kind == SectionKind::Skills {
            &SKILL_LEVELS
        } else {
            &LANGUAGE_LEVELS
        };
        let name = kind.fields()[0];
        let mut list = v_flex().gap_2();
        for entry in &section.entries {
            let input = self.line(
                Field::Entry {
                    section: section.id.clone(),
                    entry: entry.id.clone(),
                    key: name.key,
                    kind: name.kind,
                },
                name.placeholder,
                window,
                cx,
            );
            let level = Choice {
                id: format!("level-{}", entry.id).into(),
                label: kind.fields()[1].label,
                target: entry.id.clone(),
                current: entry.fields.plain("level").into(),
                options: std::iter::once((String::new(), text::NO_LEVEL.into()))
                    .chain(
                        levels
                            .iter()
                            .map(|level| ((*level).into(), (*level).into())),
                    )
                    .collect(),
                pick: set_level,
            };
            list = list.child(
                h_flex()
                    .gap_2()
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .child(LineInput::new(&input).aria_label(name.label)),
                    )
                    .child(level.button(cx))
                    .child(self.remove_entry_button(section, entry, cx)),
            );
        }
        let (columns, proficiency) = (section.id.clone(), section.id.clone());
        v_flex()
            .gap_3()
            .when(section.entries.is_empty(), |this| {
                this.child(empty_note(cx))
            })
            .child(list)
            .child(h_flex().child(self.add_entry_button(section.id.clone(), false, cx)))
            .child(
                h_flex()
                    .gap_6()
                    .child(
                        Switch::new("columns")
                            .label(text::COLUMNS)
                            .checked(section.column_count() == 2)
                            .on_change(cx.listener(move |this, on: &bool, window, cx| {
                                let count = if *on { 2 } else { 1 };
                                this.change(window, cx, |resume| {
                                    if let Some(section) = resume.section_mut(&columns) {
                                        section.columns = Some(count.into());
                                    }
                                });
                            })),
                    )
                    .child(
                        Switch::new("proficiency")
                            .label(text::PROFICIENCY)
                            .checked(section.shows_proficiency())
                            .on_change(cx.listener(move |this, on: &bool, window, cx| {
                                let on = *on;
                                this.change(window, cx, |resume| {
                                    if let Some(section) = resume.section_mut(&proficiency) {
                                        section.show_proficiency = Some(on);
                                    }
                                });
                            })),
                    ),
            )
    }

    fn add_section_buttons(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let add = |id: &'static str, label: &'static str, list: bool, cx: &mut Context<Self>| {
            Button::new(id)
                .outline()
                .small()
                .icon(IconName::Plus)
                .label(label)
                .on_click(cx.listener(move |this, _, window, cx| {
                    let mut added = None;
                    this.change(window, cx, |resume| {
                        added = Some(edit::add_custom_section(resume, list, text::NEW_SECTION));
                    });
                    this.panel = added.map(Panel::Section);
                    this.entry = None;
                }))
        };
        h_flex()
            .gap_2()
            .child(add("add-text", text::ADD_TEXT_SECTION, false, cx))
            .child(add("add-list", text::ADD_LIST_SECTION, true, cx))
    }
}

fn set_level(resume: &mut Resume, entry: &str, value: &str) {
    let section = resume
        .sections
        .iter()
        .find(|section| section.entries.iter().any(|other| other.id == entry))
        .map(|section| section.id.clone());
    if let Some(section) = section {
        edit::set_plain(resume, (&section, entry), "level", value);
    }
}

fn empty_note(cx: &gpui::App) -> impl IntoElement + use<> {
    div()
        .text_sm()
        .text_color(cx.theme().muted_foreground)
        .child(text::EMPTY_SECTION)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn marks_go_around_the_text_or_before_each_line() {
        assert_eq!(mark("text", "**", "**", false), "**text**");
        assert_eq!(mark("one\ntwo", "- ", "", true), "- one\n- two");
        assert_eq!(mark("", "- ", "", true), "- ");
    }

    #[test]
    fn the_dates_of_every_section_share_a_row() {
        for kind in lanjut_core::registry::CANONICAL_ORDER {
            let fields = kind.fields();
            let mut column = 0;
            for (index, field) in fields.iter().enumerate() {
                if field.key == "startDate" {
                    assert_eq!(column, 0, "{kind:?}");
                }
                column = if takes_row(fields, index) {
                    0
                } else {
                    (column + 1) % 2
                };
            }
        }
    }

    #[test]
    fn a_level_goes_to_its_own_entry() {
        let mut resume = lanjut_core::model::sample("en", "Sample");
        let skills = resume.section_of(SectionKind::Skills).unwrap();
        let id = skills.entries[0].id.clone();
        set_level(&mut resume, &id, "Expert");
        let skills = resume.section_of(SectionKind::Skills).unwrap();
        assert_eq!(skills.entries[0].fields.plain("level"), "Expert");
    }
}
