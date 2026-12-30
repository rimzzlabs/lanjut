//! The Content tab: one row for each section, and the form of the open one.

use gpui::{
    Anchor, AnyElement, Context, InteractiveElement as _, IntoElement, ParentElement as _,
    SharedString, StatefulInteractiveElement as _, Styled as _, Window, div, point,
    prelude::FluentBuilder as _, px,
};
use gpui_component::{ActiveTheme as _, h_flex, v_flex};
use lanjut_core::edit;
use lanjut_core::model::Section;
use lanjut_core::readiness::Target;
use lanjut_core::registry::SectionKind;
use lanjut_core::sections::is_movable;

use super::drag::SECTIONS;
use super::{Editor, Part, Tab};
use crate::copy::editor as text;
use crate::fold::{Fold, fold};
use crate::glow::glow;
use crate::icons;
use crate::menu::{self, Menu, Row};
use crate::motion;
use crate::settle::{Places, places};
use crate::ui::{self, Look};

/// The height of a closed row, with the line under it.
pub(super) const ROW: f32 = 55.0;

const fn icon_of(kind: Option<SectionKind>) -> &'static str {
    match kind {
        Some(SectionKind::Summary) => "scroll",
        Some(SectionKind::Experience) => "briefcase",
        Some(SectionKind::Internship) => "backpack",
        Some(SectionKind::Projects) => "folder-simple",
        Some(SectionKind::Organizations) => "users",
        Some(SectionKind::Education) => "graduation-cap",
        Some(SectionKind::Certifications) => "certificate",
        Some(SectionKind::Skills) => "sparkle",
        Some(SectionKind::Languages) => "translate",
        Some(SectionKind::Custom) | None => "shapes",
    }
}

fn title_of(section: &Section) -> SharedString {
    match section.kind() {
        Some(SectionKind::Custom) if section.title.trim().is_empty() => text::custom::BLANK.into(),
        Some(SectionKind::Custom) | None => section.title.clone().into(),
        Some(kind) => text::section(kind).title.into(),
    }
}

impl Editor {
    /// Opens or closes a part. Only one is open, so the rows above it are all
    /// closed, and its place is known before it shows.
    pub fn show_part(&mut self, part: Option<Part>, cx: &mut Context<Self>) {
        let place = match &part {
            Some(Part::Personal) => Some(0),
            Some(Part::Section(id)) => {
                let sections = &self.resume().sections;
                let at = sections.iter().position(|section| section.id == *id);
                at.map(|at| at + 1)
            }
            None => None,
        };
        if let Some(place) = place {
            let top = -px(ROW * place as f32);
            if self.panel_scroll.offset().y < top {
                self.panel_scroll.set_offset(point(px(0.0), top));
            }
        }
        self.part = part;
        self.left_links.clear();
        self.date_open = None;
        cx.notify();
    }

    /// Shows where a check of the readiness is fixed.
    pub fn jump(&mut self, target: Target, cx: &mut Context<Self>) {
        self.readiness_open = false;
        let part = match target {
            // The one check there is about the contact labels.
            Target::Styling => {
                self.show_tab(Tab::Styling, cx);
                return self.scroll_to(super::styling::LABELS, true, cx);
            }
            Target::Personal => Some(Part::Personal),
            Target::Section(kind) => {
                let section = self.resume().section_of(kind);
                section.map(|section| Part::Section(section.id.clone()))
            }
        };
        self.show_tab(Tab::Content, cx);
        self.show_part(part, cx);
    }

    fn mark(&self, target: Target, cx: &Context<Self>) -> Option<impl IntoElement + use<>> {
        let done = self.readiness.of(target)?;
        let (icon, ink, label) = if done {
            (
                "check-circle-fill",
                cx.theme().link,
                text::readiness::COMPLETE,
            )
        } else {
            (
                "circle-dashed",
                cx.theme().muted_foreground,
                text::readiness::NEEDS_WORK,
            )
        };
        Some(
            div()
                .id("mark")
                .aria_label(label)
                .ml(px(-6.0))
                .child(icons::icon(icon).size(px(14.0)).text_color(ink)),
        )
    }

    fn head(
        &self,
        part: Part,
        (icon, title): (&str, SharedString),
        target: Option<Target>,
        hidden: bool,
        fold: &Fold,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let open = self.part.as_ref() == Some(&part);
        let theme = cx.theme();
        let ink = if open { theme.link } else { theme.foreground };
        let (muted, plain) = (theme.muted_foreground, theme.foreground);
        h_flex()
            .id("head")
            .role(gpui::Role::Button)
            .aria_label(title.clone())
            .aria_expanded(open)
            .tab_index(0)
            .w_full()
            .h(px(ROW - 1.0))
            .px(px(16.0))
            .gap(px(12.0))
            .cursor_pointer()
            .focus_visible(|this| this.shadow(ui::focus_ring(cx)))
            .child(icons::icon(icon).text_color(ink))
            .child(ui::label(title).min_w_0().truncate().text_color(if hidden {
                muted
            } else {
                plain
            }))
            .children(target.and_then(|target| self.mark(target, cx)))
            .child(div().flex_1())
            .child(fold.turn(ui::plain_icon("caret-down", cx)))
            .on_click(cx.listener(move |this, _, _, cx| this.toggle_part(&part, cx)))
    }

    fn toggle_part(&mut self, part: &Part, cx: &mut Context<Self>) {
        let next = (self.part.as_ref() != Some(part)).then(|| part.clone());
        self.show_part(next, cx);
    }

    fn item(
        fold: Fold,
        head: impl IntoElement,
        form: Option<AnyElement>,
        cx: &Context<Self>,
    ) -> gpui::Div {
        let form = form.map(|form| {
            let form = div().w_full().px(px(16.0)).pb(px(16.0)).child(form);
            form.into_any_element()
        });
        let ground = cx.theme().muted.opacity(0.5 * fold.share());
        v_flex()
            .relative()
            .w_full()
            .border_b_1()
            .border_color(cx.theme().border)
            .bg(ground)
            .child(head)
            .children(form.map(|form| fold.content(form)))
    }

    fn custom_menu(&self, section: &Section, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let (editor, id, title) = (cx.entity(), section.id.clone(), section.title.clone());
        let button = ui::button("section-menu", Look::Ghost, cx)
            .size(px(32.0))
            .px(px(0.0))
            .rounded(px(10.0))
            .accessibility_label(text::custom::MENU)
            .child(ui::plain_icon("dots-three-vertical-bold", cx));
        Menu::new("custom-menu", button, move |_| {
            let (renames, removes) = (editor.clone(), editor.clone());
            let (id, title, gone) = (id.clone(), title.clone(), id.clone());
            let rename = menu::item(text::custom::RENAME, move |window, cx| {
                renames.update(cx, |this, cx| {
                    this.ask_section_name(Some((&id, &title)), window, cx);
                });
            });
            let delete = menu::item(text::custom::DELETE, move |window, cx| {
                removes.update(cx, |this, cx| {
                    this.change(window, cx, |resume| {
                        edit::remove_custom_section(resume, &gone);
                    });
                });
            });
            vec![
                rename.icon("pencil-simple").into(),
                Row::Line,
                delete.icon("trash").danger().into(),
            ]
        })
        .anchor(Anchor::TopRight, 4.0)
    }

    fn section_item(
        &mut self,
        section: &Section,
        places: &Places,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let kind = section.kind();
        let part = Part::Section(section.id.clone());
        let open = self.part.as_ref() == Some(&part);
        let hidden = section.is_hidden();
        let title = title_of(section);
        let target = kind.map(Target::Section);
        // A row on its way shows its head only.
        let dragged = self.is_dragged(&section.id);
        let key = SharedString::from(format!("fold-{}", section.id));
        let fold = fold(key, open && !dragged, dragged, window, cx);
        let icon = icon_of(kind);
        let taps = part.clone();
        let head = self.head(part, (icon, title.clone()), target, hidden, &fold, cx);
        let form = fold.shows().then(|| self.section_form(section, window, cx));
        let id = section.id.clone();
        let (icon, label) = if hidden {
            ("eye-closed", text::SHOW)
        } else {
            ("eye", text::HIDE)
        };
        let tools = h_flex()
            .absolute()
            .top(px(11.0))
            .right(px(40.0))
            .occlude()
            .when(kind == Some(SectionKind::Custom), |this| {
                this.child(self.custom_menu(section, cx))
            })
            .child(
                ui::icon_button("visibility", icon, label, 32.0, cx).on_click(cx.listener(
                    move |this, _, window, cx| {
                        this.change(window, cx, |resume| {
                            edit::set_hidden(resume, &id, !hidden);
                        });
                    },
                )),
            );
        let group = SharedString::from(format!("section-{}", section.id));
        let grip = is_movable(section).then(|| {
            let handle = Self::takes_keys(
                div()
                    .id("grip")
                    .absolute()
                    .left_0()
                    .top_0()
                    .w(px(28.0))
                    .h(px(ROW - 1.0))
                    .flex()
                    .items_center()
                    .cursor_grab()
                    .active(|this| this.cursor_grabbing())
                    .occlude()
                    .opacity(if dragged { 1.0 } else { 0.0 })
                    .group_hover(group.clone(), |this| this.opacity(1.0))
                    // It covers the row, which then has no pointer over it.
                    .hover(|this| this.opacity(1.0))
                    .child(
                        glow("dots", cx.theme().foreground.opacity(0.1))
                            .radius(6.0)
                            .smaller(gpui::Edges {
                                top: 13.0,
                                right: 13.0,
                                bottom: 13.0,
                                left: 1.0,
                            }),
                    )
                    .child(ui::plain_icon("dots-six-vertical", cx))
                    // The grip lies over a part of the head, so a click on it
                    // does what one on the head does.
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.toggle_part(&taps, cx);
                    })),
                SECTIONS,
                &section.id,
                text::REORDER_SECTION,
                cx,
            );
            Self::drags(handle, SECTIONS, &section.id, places, cx)
        });
        let up = motion::fade(
            (gpui::ElementId::from(group.clone()), "up"),
            dragged,
            motion::TOUCH,
            window,
            cx,
        );
        let theme = cx.theme();
        let ring = theme.foreground.opacity(0.1 * up);
        Self::item(fold, head, form, cx)
            .id(group.clone())
            .group(group)
            .child(tools)
            .children(grip)
            .child(self.anchor(&section.id))
            // Nothing shows through the row until it is home.
            .when(dragged || places.is_lifted(&section.id), |this| {
                this.bg(theme.background)
                    .rounded(px(ui::RADIUS_MD))
                    .shadow(vec![
                        ui::shadow(10.0, 28.0, -10.0, 0.3 * up),
                        ui::ring(ring),
                    ])
            })
    }

    pub(super) fn content_tab(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        self.carry_on(false, window, cx);
        let open = self.part == Some(Part::Personal);
        let fold = fold("fold-personal", open, false, window, cx);
        let head = self.head(
            Part::Personal,
            ("user", text::personal::TITLE.into()),
            Some(Target::Personal),
            false,
            &fold,
            cx,
        );
        let form = fold
            .shows()
            .then(|| self.personal_form(None, window, cx).into_any_element());
        let personal = Self::item(fold, head, form, cx).id("personal");
        let sections = self.resume().sections.clone();
        let ids = sections.iter().map(|section| section.id.clone()).collect();
        // A part that opens or closes moves the rows under it already.
        let places = places("section-places", !self.holds_a_row(), window, cx);
        let rows: Vec<_> = self
            .drawn_order(ids)
            .iter()
            .filter_map(|id| sections.iter().find(|section| section.id == *id))
            .map(|section| {
                let row = self.section_item(section, &places, window, cx);
                let row = div().w_full().child(row);
                places.item(section.id.clone(), row, window, cx)
            })
            .collect();
        let list = v_flex()
            .relative()
            .w_full()
            .child(places.frame(false))
            .child(personal)
            .children(rows)
            .child(places.top());
        v_flex().w_full().child(list).child(
            div().w_full().p(px(16.0)).child(
                ui::labeled("add-section", Look::Outline, "plus", text::ADD_SECTION, cx)
                    .w_full()
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.ask_section_name(None, window, cx);
                    })),
            ),
        )
    }
}
