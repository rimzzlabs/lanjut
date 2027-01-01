//! How the sheet of an application looks: the stage, the three tabs, and the
//! match.

use gpui::{
    AnyElement, Context, FontWeight, InteractiveElement as _, IntoElement, KeyDownEvent,
    ParentElement as _, Render, StatefulInteractiveElement as _, Styled as _, Window, div,
    prelude::FluentBuilder as _, px,
};
use gpui_component::{
    ActiveTheme as _, h_flex,
    input::Textarea,
    scroll::{ScrollableElement as _, ScrollbarAxis},
    v_flex,
};
use lanjut_core::application::{FormField, Stage, is_web_address, stored_link};
use lanjut_core::job_match::{ApplicationMatch, MatchReport, Term};

use super::form::{ApplicationSheet, Closing, Tab};
use super::{card, stage_icon, stage_icon_on};
use crate::bar;
use crate::copy::tracker as text;
use crate::drawer::aside;
use crate::library::shown_title;
use crate::mark::{At, Mark, Shape};
use crate::menu::{self, Menu};
use crate::ui::outline::{Line, outlined};
use crate::ui::{self, Look};
use crate::word::Word;
use crate::wrong::Framed as _;
use crate::{icons, limit, theme};

/// The terms of one group that show.
const SHOWN: usize = 15;

impl ApplicationSheet {
    fn title(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let (title, body) = self.written.as_ref().map_or_else(
            || (text::NEW.into(), text::NEW_HINT.into()),
            |written| (written.role.clone(), written.company.clone()),
        );
        let mark = self.written.as_ref().map(|item| card::mark(item, 44.0, cx));
        h_flex()
            .flex_none()
            .p(px(16.0))
            .pr(px(aside(17.0) + 31.0))
            .gap(px(12.0))
            .children(mark)
            .child(
                v_flex()
                    .min_w_0()
                    .gap(px(2.0))
                    .child(ui::title(title, 20.0).line_height(px(28.0)).truncate())
                    .child(ui::muted(body, 14.0, cx).truncate()),
            )
    }

    fn step(
        &self,
        stage: Stage,
        at: &At,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let on = self.values.stage == stage;
        let (share, hovered) = crate::glow::over(text::stage(stage), window, cx);
        let share = if on { 1.0 } else { share };
        let quiet = cx.theme().muted_foreground;
        let quiet = theme::mixed(quiet, cx.theme().foreground, share);
        let ink = match (on, stage) {
            (false, _) => quiet,
            (true, Stage::Rejected) => cx.theme().danger,
            (true, _) => cx.theme().link,
        };
        let icon = if on {
            stage_icon_on(stage)
        } else {
            stage_icon(stage)
        };
        v_flex()
            .id(text::stage(stage))
            .role(gpui::Role::RadioButton)
            .aria_label(text::stage(stage))
            .aria_selected(on)
            .flex_1()
            .items_center()
            .gap(px(4.0))
            .py(px(8.0))
            .rounded(px(ui::RADIUS_MD))
            .cursor_pointer()
            .text_size(px(12.0))
            .line_height(px(16.0))
            .font_weight(FontWeight::MEDIUM)
            .text_color(quiet)
            .on_hover(crate::glow::note(hovered))
            .relative()
            .children(on.then(|| at.here(stage as usize)))
            .child(icons::icon(icon).size(px(20.0)).text_color(ink))
            .child(text::stage(stage))
            .on_click(cx.listener(move |this, _, window, cx| this.set_stage(stage, window, cx)))
    }

    /// One Tab stop, with the arrow keys between its choices.
    fn stepper(&self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let ring = cx.theme().ring;
        let at = At::default();
        // `ring-1` of the web: a line around the mark that takes no room.
        let mut shadows = ui::shadow_xs();
        shadows.push(ui::ring(cx.theme().foreground.opacity(0.1)));
        let mark = Shape {
            color: cx.theme().background,
            radius: ui::RADIUS_MD,
            shadows,
            ..Shape::default()
        };
        let steps: Vec<_> = Stage::ALL
            .into_iter()
            .map(|stage| self.step(stage, &at, window, cx).into_any_element())
            .collect();
        v_flex()
            .flex_none()
            .px(px(24.0))
            .pt(px(8.0))
            .pb(px(12.0))
            .gap(px(8.0))
            .child(
                h_flex()
                    .id("stages")
                    .role(gpui::Role::RadioGroup)
                    .aria_label(text::STAGE)
                    .track_focus(&self.stage_focus)
                    .tab_index(0)
                    .relative()
                    .gap(px(4.0))
                    // The border is a part of the 4 px around the choices.
                    .p(px(3.0))
                    .rounded(px(ui::RADIUS_LG))
                    .bg(cx.theme().muted)
                    .border_1()
                    .border_color(gpui::transparent_black())
                    .focus_visible(move |this| this.border_color(ring))
                    .on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                        let step = match event.keystroke.key.as_str() {
                            "right" | "down" => 1,
                            "left" | "up" => Stage::ALL.len() - 1,
                            _ => return,
                        };
                        let at = Stage::ALL.iter().position(|on| *on == this.values.stage);
                        let next = (at.unwrap_or(0) + step) % Stage::ALL.len();
                        if let Some(stage) = Stage::ALL.get(next) {
                            this.set_stage(*stage, window, cx);
                        }
                        cx.stop_propagation();
                    }))
                    .child(Mark::new("stage-mark", &at, mark))
                    .children(steps),
            )
            .child(ui::muted(text::meaning(self.values.stage), 14.0, cx).text_center())
    }

    fn tabs(&self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let ink = cx.theme().foreground;
        let quiet = if theme::extra(cx).dark {
            cx.theme().muted_foreground
        } else {
            ink.opacity(0.6)
        };
        let score_ink = cx.theme().muted_foreground;
        let tabs = [
            (Tab::Details, Word::Key("tracker.tabs.details")),
            (Tab::Match, Word::Key("tracker.tabs.match")),
            (Tab::Notes, Word::Key("tracker.tabs.notes")),
        ];
        let score = match &self.found {
            ApplicationMatch::Report(report) => Some(report.score),
            _ => None,
        };
        let at = At::default();
        let line = Shape {
            color: ink,
            is_line: true,
            ..Shape::default()
        };
        h_flex()
            .relative()
            .flex_none()
            .h(px(37.0))
            .px(px(28.0))
            .gap(px(18.0))
            .pb(px(1.0))
            .child(ui::hairline(cx))
            .child(Mark::new("tab-line", &at, line))
            .children(tabs.into_iter().map(|(tab, name)| {
                let on = tab == self.tab;
                let (share, hovered) = crate::glow::over(name, window, cx);
                let share = if on { 1.0 } else { share };
                let tab = h_flex()
                    .id(name)
                    .role(gpui::Role::Tab)
                    .aria_label(name)
                    .aria_selected(on)
                    .tab_index(0)
                    .relative()
                    .h_full()
                    .gap(px(6.0))
                    .cursor_pointer()
                    .text_size(px(14.0))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(theme::mixed(quiet, ink, share))
                    .on_hover(crate::glow::note(hovered))
                    .rounded(px(ui::RADIUS_MD))
                    .child(name)
                    .when_some(score.filter(|_| tab == Tab::Match), |this, score| {
                        this.child(div().text_color(score_ink).child(format!("{score}%")))
                    })
                    .children(on.then(|| at.here(tab as usize)))
                    .on_click(cx.listener(move |this, _, _, cx| this.show_tab(tab, cx)));
                outlined(tab, Line::Edged(ui::RADIUS_MD))
            }))
    }

    pub fn show_tab(&mut self, tab: Tab, cx: &mut Context<Self>) {
        self.tab = tab;
        self.scroll.set_offset(gpui::Point::default());
        cx.notify();
    }

    fn line(&self, field: FormField, cx: &mut Context<Self>) -> Option<gpui::Div> {
        let (_, state) = self.lines.iter().find(|(at, _)| *at == field)?;
        let (label, link) = match field {
            FormField::Role => (text::ROLE, None),
            FormField::Company => (text::COMPANY, None),
            FormField::PostingUrl => (text::POSTING_URL, Some(&self.values.posting_url)),
            FormField::PortalUrl => (text::PORTAL_URL, Some(&self.values.portal_url)),
            _ => (text::COMPANY_URL, Some(&self.values.company_url)),
        };
        let problem = self.problem(field);
        let mut input = ui::field(state, label, cx);
        if let Some(link) = link {
            input = ui::prefixed(input, "https://", cx);
            let address = stored_link(link).filter(|address| is_web_address(address));
            input = input.when_some(address, |this, address| {
                let name = text::open_link(&label);
                this.suffix(
                    ui::icon_button(name.clone(), "arrow-square-out", name, 24.0, cx)
                        .on_click(move |_, _, cx| cx.open_url(&address)),
                )
            });
        }
        let input = input.framed(problem.is_some(), cx);
        Some(ui::form_field(label, input).child(crate::wrong::wrong(
            gpui::SharedString::from(format!("wrong-{field:?}")),
            problem,
            12.0,
        )))
    }

    fn sent(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let chosen = self.values.resume_id.clone();
        let library = self.library.read(cx);
        let linked = library
            .library()
            .resumes
            .iter()
            .find(|resume| Some(&resume.id) == chosen.as_ref())
            .map(|resume| shown_title(resume).to_owned());
        let shown = match (&chosen, linked) {
            (None, _) => text::NO_RESUME.into(),
            (_, Some(title)) => title,
            _ => text::MATCH_RESUME_GONE.into(),
        };
        let choices: Vec<_> = library
            .resumes()
            .iter()
            .map(|resume| (Some(resume.id.clone()), shown_title(resume).to_owned()))
            .collect();
        let button = ui::select(
            "sent",
            text::RESUME,
            div().min_w_0().truncate().child(shown),
            cx,
        )
        .w_full();
        let view = cx.entity();
        let menu = Menu::new("sent-menu", button, move |_| {
            std::iter::once((None, text::NO_RESUME.into()))
                .chain(choices.clone())
                .map(|(id, title)| {
                    let (view, on) = (view.clone(), id == chosen);
                    menu::item(title, move |window, cx| {
                        let id = id.clone();
                        view.update(cx, |this, cx| this.link_resume(id, window, cx));
                    })
                    .checked(on)
                    .into()
                })
                .collect()
        })
        .wide()
        .button(&self.sent_focus)
        .least(300.0);
        ui::form_field(text::RESUME, menu)
    }

    fn details(&self, window: &mut Window, cx: &mut Context<Self>) -> gpui::Div {
        let names = [FormField::Role, FormField::Company];
        let names: Vec<_> = names
            .into_iter()
            .filter_map(|field| self.line(field, cx))
            .collect();
        let links = [
            FormField::PostingUrl,
            FormField::PortalUrl,
            FormField::CompanyUrl,
        ];
        let links: Vec<_> = links
            .into_iter()
            .filter_map(|field| self.line(field, cx))
            .collect();
        v_flex()
            .gap(px(32.0))
            .child(
                v_flex()
                    .gap(px(16.0))
                    .child(div().grid().grid_cols(2).gap(px(16.0)).children(names))
                    .child(self.sent(cx))
                    .child(self.letter_field(window, cx)),
            )
            .child(
                v_flex()
                    .gap(px(12.0))
                    .child(ui::label(text::LINKS).text_color(cx.theme().muted_foreground))
                    .children(links),
            )
    }

    fn long_field(&self, field: FormField, label: Word, cx: &Context<Self>) -> AnyElement {
        let Some((_, state)) = self.long.iter().find(|(at, _)| *at == field) else {
            return div().into_any_element();
        };
        let pasted = state.clone();
        Textarea::new(state)
            .on_paste(move |text, window, cx| limit::paste(&pasted, text, window, cx))
            .aria_label(label)
            .rounded(px(ui::RADIUS_MD))
            .border_color(cx.theme().input)
            .bg(theme::extra(cx).field)
            .text_size(px(14.0))
            .line_height(px(20.0))
            .h(px(if field == FormField::Notes {
                256.0
            } else {
                192.0
            }))
            .into_any_element()
    }

    fn comparison(&self, cx: &mut Context<Self>) -> gpui::Div {
        let posting = self.long_field(FormField::PostingText, text::POSTING, cx);
        let notice = match &self.found {
            ApplicationMatch::Report(report) => return self.report(posting, report, cx),
            ApplicationMatch::NoResume => text::MATCH_NO_RESUME,
            ApplicationMatch::ResumeGone => text::MATCH_RESUME_GONE,
            ApplicationMatch::NoPosting => text::MATCH_NO_POSTING,
            ApplicationMatch::NoWords => text::MATCH_NO_WORDS,
        };
        posting_box(posting, cx).child(
            ui::muted(notice, 14.0, cx)
                .px(px(16.0))
                .py(px(12.0))
                .rounded(px(ui::RADIUS_LG))
                .bg(cx.theme().muted.opacity(0.6)),
        )
    }

    fn report(&self, posting: AnyElement, report: &MatchReport, cx: &Context<Self>) -> gpui::Div {
        let body = if report.missing.is_empty() {
            text::MATCH_ALL
        } else {
            text::MATCH_BODY
        };
        let score = u32::from(report.score);
        posting_box(posting, cx).child(
            v_flex()
                .gap(px(24.0))
                .child(
                    h_flex()
                        .gap(px(20.0))
                        .child(
                            div()
                                .id("score")
                                .role(gpui::Role::Image)
                                .aria_label(text::score(report.score))
                                .relative()
                                .size(px(80.0))
                                .flex_none()
                                .child(crate::ring::progress_ring(score, 80.0, cx))
                                .child(
                                    h_flex()
                                        .absolute()
                                        .inset_0()
                                        .justify_center()
                                        .child(ui::brand(format!("{score}%"), 18.0)),
                                ),
                        )
                        .child(ui::muted(body, 14.0, cx).max_w(px(320.0))),
                )
                .children(terms(
                    text::missing(report.missing.len()),
                    &report.missing,
                    false,
                    cx,
                ))
                .children(terms(
                    text::matched(report.matched.len()),
                    &report.matched,
                    true,
                    cx,
                )),
        )
    }
}

fn posting_box(posting: AnyElement, cx: &Context<ApplicationSheet>) -> gpui::Div {
    v_flex()
        .gap(px(24.0))
        .child(ui::form_field(text::POSTING, posting).child(ui::muted(
            text::POSTING_HINT,
            14.0,
            cx,
        )))
}

fn terms(
    label: String,
    terms: &[Term],
    filled: bool,
    cx: &Context<ApplicationSheet>,
) -> Option<gpui::Div> {
    if terms.is_empty() {
        return None;
    }
    let badge = |term: &Term| {
        div()
            .h(px(20.0))
            .px(px(8.0))
            .rounded_full()
            .border_1()
            .text_size(px(12.0))
            .line_height(px(18.0))
            .font_weight(FontWeight::MEDIUM)
            .map(|this| {
                if filled {
                    this.bg(cx.theme().secondary)
                        .border_color(gpui::transparent_black())
                } else {
                    this.border_color(cx.theme().border)
                }
            })
            .child(term.label.clone())
    };
    let hidden = terms.len().saturating_sub(SHOWN);
    Some(
        v_flex()
            .gap(px(8.0))
            .child(ui::muted(label, 12.0, cx).font_weight(FontWeight::MEDIUM))
            .child(
                h_flex()
                    .flex_wrap()
                    .gap(px(6.0))
                    .children(terms.iter().take(SHOWN).map(badge))
                    .when(hidden > 0, |this| {
                        this.child(ui::muted(text::more(hidden), 12.0, cx))
                    }),
            ),
    )
}

impl Render for ApplicationSheet {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let body = match self.tab {
            Tab::Details => self.details(window, cx),
            Tab::Match => self.comparison(cx),
            Tab::Notes => div().child(self.long_field(FormField::Notes, text::NOTES, cx)),
        };
        let foot = (!self.is_new()).then(|| {
            let delete = bar::Text::new(text::DELETE, bar::ICON);
            h_flex()
                .flex_none()
                .p(px(16.0))
                .border_t_1()
                .border_color(cx.theme().border)
                .child(
                    ui::button("delete-application", Look::Ghost, cx)
                        .says(delete.clone())
                        .child(
                            ui::content()
                                .text_color(cx.theme().danger)
                                .child(icons::icon("trash").text_color(cx.theme().danger))
                                .child(delete),
                        )
                        .on_click(cx.listener(|this, _, window, cx| this.delete(window, cx))),
                )
        });
        v_flex()
            .relative()
            .size_full()
            .child(self.title(cx))
            .child(self.stepper(window, cx))
            .child(self.tabs(window, cx))
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .child(
                        div()
                            .id("application-form")
                            .size_full()
                            .overflow_y_scroll()
                            .track_scroll(&self.scroll)
                            .child(div().p(px(24.0)).child(body)),
                    )
                    .scrollbar(&self.scroll, ScrollbarAxis::Vertical),
            )
            .children(foot)
            .child(
                div().absolute().top(px(17.0)).right(px(aside(17.0))).child(
                    ui::icon_button(
                        "close-sheet",
                        "x",
                        crate::copy::preferences::CLOSE,
                        30.0,
                        cx,
                    )
                    .on_click(cx.listener(|_, _, _, cx| cx.emit(Closing))),
                ),
            )
    }
}
