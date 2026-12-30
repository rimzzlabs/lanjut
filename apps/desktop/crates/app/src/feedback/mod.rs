//! Sending feedback in three steps, as the web app does: what kind it is, the
//! questions of that kind, and a look at all that becomes public.

pub mod outside;
mod review;
mod send;
mod steps;
mod words;

use std::collections::{BTreeMap, BTreeSet};

use gpui::{
    AnyElement, AppContext as _, Bounds, Context, Div, Entity, FocusHandle, FontWeight,
    InteractiveElement as _, IntoElement, ParentElement as _, Pixels, Render, ScrollHandle,
    StatefulInteractiveElement as _, Styled as _, Subscription, Task, Window, div,
    prelude::FluentBuilder as _, px,
};
use gpui_component::{
    ActiveTheme as _, Disableable as _, h_flex,
    input::{InputEvent, InputState, TextareaState},
    scroll::{ScrollableElement as _, ScrollbarAxis},
    spinner::Spinner,
    v_flex,
};
use lanjut_core::feedback::{
    self, Account, Area, Details, Field, Form, Input, Kind, Outgoing, WordingLanguage, Words,
};

use crate::ui::{self, Look};
use crate::workspace::{Page, Workspace};
use crate::{copy, icons, limit, theme};
pub use words::Trouble;

const WIDTH: f32 = 672.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Step {
    Kind,
    Details,
    Review,
}

impl Step {
    const ALL: [Self; 3] = [Self::Kind, Self::Details, Self::Review];

    fn name(self) -> &'static str {
        words().text(match self {
            Self::Kind => "steps.kind",
            Self::Details => "steps.details",
            Self::Review => "steps.review",
        })
    }
}

/// How the report left the form.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Sent {
    /// Lanjut filed it, and this is the issue.
    Filed(String),
    /// The browser has it, and the person posts it there.
    Browser,
}

fn words() -> &'static Words {
    feedback::words(copy::language())
}

pub struct FeedbackView {
    pub form: Form,
    pub account: Account,
    pub step: Step,
    pub trouble: Option<Trouble>,
    pub sent: Option<Sent>,
    lines: BTreeMap<Field, Entity<InputState>>,
    areas: BTreeMap<Field, Entity<TextareaState>>,
    /// The fields that say what is wrong with them: each one that the person
    /// changed, and all of a step after Next.
    checked: BTreeSet<Field>,
    details: Details,
    includes_details: bool,
    /// Where each question was drawn last.
    places: BTreeMap<Field, Bounds<Pixels>>,
    to_reveal: Option<Field>,
    heading: FocusHandle,
    scroll: ScrollHandle,
    /// The last report that went out, so a retry is the same one.
    last: Option<Outgoing>,
    /// A report that may be filed already. The app never sends it again.
    stopped: Option<Outgoing>,
    sending: Option<Task<()>>,
    _typing: Vec<Subscription>,
}

impl FeedbackView {
    fn new(
        page: feedback::Page,
        details: Details,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let language = WordingLanguage::parse(copy::language()).unwrap_or_default();
        let mut view = Self {
            form: Form::new(Kind::Bug, page.area(), language),
            account: Account::None,
            step: Step::Kind,
            trouble: None,
            sent: None,
            lines: BTreeMap::new(),
            areas: BTreeMap::new(),
            checked: BTreeSet::new(),
            details,
            includes_details: true,
            places: BTreeMap::new(),
            to_reveal: None,
            heading: cx.focus_handle(),
            scroll: ScrollHandle::new(),
            last: None,
            stopped: None,
            sending: None,
            _typing: Vec::new(),
        };
        let fields = Kind::ALL.iter().flat_map(|kind| kind.fields());
        for field in fields.chain([&Field::Name]) {
            view.add_input(*field, window, cx);
        }
        view
    }

    fn add_input(&mut self, field: Field, window: &mut Window, cx: &mut Context<Self>) {
        let hint = words().placeholder(Kind::Bug, field).unwrap_or_default();
        match field.input() {
            Input::Line if !self.lines.contains_key(&field) => {
                let input = cx.new(|cx| InputState::new(window, cx).placeholder(hint));
                limit::set(&input, field.limit(), window, cx);
                self._typing.push(cx.subscribe_in(
                    &input,
                    window,
                    move |this, input, event: &InputEvent, window, cx| match event {
                        InputEvent::Change => {
                            let text = input.read(cx).value();
                            this.typed(field, &text, cx);
                        }
                        // Enter in a line goes on, as in a form on the web.
                        InputEvent::PressEnter { .. } => this.go_on(window, cx),
                        InputEvent::Focus => this.reveal(field, cx),
                        InputEvent::Blur => {}
                    },
                ));
                self.lines.insert(field, input);
            }
            Input::Short | Input::Long if !self.areas.contains_key(&field) => {
                let input = cx.new(|cx| TextareaState::new(window, cx).placeholder(hint));
                // A long answer that is too long says so, as on the web.
                if field.input() == Input::Short {
                    limit::set(&input, field.limit(), window, cx);
                }
                self._typing.push(cx.subscribe(
                    &input,
                    move |this, input, event: &InputEvent, cx| {
                        if matches!(event, InputEvent::Focus) {
                            this.reveal(field, cx);
                        } else if matches!(event, InputEvent::Change) {
                            let text = input.read(cx).value();
                            this.typed(field, &text, cx);
                        }
                    },
                ));
                self.areas.insert(field, input);
            }
            _ => {}
        }
    }

    fn typed(&mut self, field: Field, text: &str, cx: &mut Context<Self>) {
        if self.form.text(field) == text {
            return;
        }
        self.form.set_text(field, text);
        self.checked.insert(field);
        self.changed(cx);
    }

    /// The report is another one now, so what became of the last no longer
    /// holds.
    fn changed(&mut self, cx: &mut Context<Self>) {
        self.trouble = None;
        cx.notify();
    }

    fn choose(&mut self, field: Field, id: &str, cx: &mut Context<Self>) {
        self.form.choose(field, id);
        self.changed(cx);
    }

    pub fn pick_kind(&mut self, kind: Kind, window: &mut Window, cx: &mut Context<Self>) {
        self.form.kind = kind;
        let hint = words().placeholder(kind, Field::Title).unwrap_or_default();
        if let Some(title) = self.lines.get(&Field::Title) {
            title.update(cx, |title, cx| title.set_placeholder(hint, window, cx));
        }
        self.changed(cx);
    }

    /// The questions show in another language. The answers stay.
    pub fn read_words_again(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let hint = |field| {
            words()
                .placeholder(self.form.kind, field)
                .unwrap_or_default()
        };
        for (field, line) in &self.lines {
            line.update(cx, |line, cx| {
                line.set_placeholder(hint(*field), window, cx)
            });
        }
        for (field, area) in &self.areas {
            area.update(cx, |area, cx| {
                area.set_placeholder(hint(*field), window, cx)
            });
        }
        cx.notify();
    }

    pub fn pick_account(&mut self, account: Account, cx: &mut Context<Self>) {
        self.account = account;
        self.changed(cx);
    }

    pub fn include_details(&mut self, on: bool, cx: &mut Context<Self>) {
        self.includes_details = on;
        self.changed(cx);
    }

    pub fn is_sending(&self) -> bool {
        self.sending.is_some()
    }

    fn has_text(&self) -> bool {
        let mut fields = self.lines.keys().chain(self.areas.keys());
        fields.any(|field| !self.form.text(*field).trim().is_empty())
    }

    /// Brings a question into view in the next frame, which knows its place.
    fn reveal(&mut self, field: Field, cx: &mut Context<Self>) {
        self.to_reveal = Some(field);
        cx.notify();
    }

    /// Hears where a question is, while a frame is laid out.
    fn placed(&mut self, field: Field, place: Bounds<Pixels>, cx: &mut Context<Self>) {
        const MARGIN: Pixels = px(24.0);
        self.places.insert(field, place);
        if self.to_reveal != Some(field) {
            return;
        }
        self.to_reveal = None;
        let (view, mut offset) = (self.scroll.bounds(), self.scroll.offset());
        if place.top() < view.top() || place.bottom() > view.bottom() {
            let lowest = -self.scroll.max_offset().y;
            let to_top = offset.y - (place.top() - view.top() - MARGIN);
            offset.y = to_top.max(lowest).min(px(0.0));
            self.scroll.set_offset(offset);
            cx.notify();
        }
    }

    /// Whether a question is all on screen.
    pub fn is_in_view(&self, field: Field) -> bool {
        let view = self.scroll.bounds();
        let place = self.places.get(&field);
        place.is_some_and(|place| place.top() >= view.top() && place.bottom() <= view.bottom())
    }

    fn focus_field(&mut self, field: Field, window: &mut Window, cx: &mut Context<Self>) {
        self.reveal(field, cx);
        if let Some(input) = self.lines.get(&field) {
            input.update(cx, |input, cx| input.focus(window, cx));
        } else if let Some(input) = self.areas.get(&field) {
            input.update(cx, |input, cx| input.focus(window, cx));
        }
    }

    /// The focus follows the step, so the keyboard is where the work is.
    fn go_to(&mut self, step: Step, window: &mut Window, cx: &mut Context<Self>) {
        self.step = step;
        self.scroll.set_offset(gpui::Point::default());
        self.heading.focus(window, cx);
        cx.notify();
    }

    fn go_back(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        match self.step {
            Step::Review => self.go_to(Step::Details, window, cx),
            _ => self.go_to(Step::Kind, window, cx),
        }
    }

    /// The main button of each step.
    pub fn go_on(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        match self.step {
            Step::Kind => self.go_to(Step::Details, window, cx),
            Step::Details => {
                let fields = self.form.kind.fields();
                self.checked.extend(fields);
                let wrong = |field: &&Field| self.form.problem(**field).is_some();
                match fields.iter().find(wrong) {
                    Some(field) => self.focus_field(*field, window, cx),
                    None => self.go_to(Step::Review, window, cx),
                }
                cx.notify();
            }
            Step::Review => self.send(window, cx),
        }
    }

    /// An empty form that keeps the kind and the account.
    pub fn start_again(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.form = Form::new(self.form.kind, self.form.area, WordingLanguage::default());
        for input in self.lines.values() {
            input.update(cx, |input, cx| input.set_value("", window, cx));
        }
        for input in self.areas.values() {
            input.update(cx, |input, cx| input.set_value("", window, cx));
        }
        self.checked.clear();
        self.trouble = None;
        self.sent = None;
        self.last = None;
        self.stopped = None;
        self.go_to(Step::Kind, window, cx);
    }

    fn stepper(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let theme = cx.theme();
        let (blue, line) = (theme.primary, theme.border);
        let steps = Step::ALL.into_iter().enumerate().map(|(at, step)| {
            let (done, current) = (step < self.step, step == self.step);
            let mark = h_flex()
                .size(px(24.0))
                .flex_none()
                .justify_center()
                .rounded_full()
                .text_size(px(12.0))
                .map(|this| {
                    if done {
                        this.bg(blue)
                            .child(icons::icon("check-bold").text_color(gpui::white()))
                    } else {
                        this.border_1()
                            .border_color(if current { blue } else { line })
                            .child((at + 1).to_string())
                    }
                });
            let label = ui::content().gap(px(8.0)).child(mark).child(step.name());
            // Only a finished step is a button. One that is off would fade.
            let button = if done && !self.is_sending() {
                ui::button(("step", at), Look::Bare, cx)
                    .px(px(4.0))
                    .quiet()
                    .font_weight(FontWeight::NORMAL)
                    .accessibility_label(step.name())
                    .child(label)
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.go_to(step, window, cx);
                    }))
                    .into_any_element()
            } else {
                h_flex()
                    .h(px(36.0))
                    .px(px(4.0))
                    .text_size(px(14.0))
                    .map(|this| {
                        if current {
                            this.font_weight(FontWeight::MEDIUM)
                        } else {
                            this.text_color(theme.muted_foreground)
                        }
                    })
                    .child(label)
                    .into_any_element()
            };
            h_flex()
                .gap(px(8.0))
                .when(at > 0, |this| {
                    let reached = step <= self.step;
                    this.child(
                        div()
                            .w(px(32.0))
                            .h(px(1.0))
                            .bg(if reached { blue } else { line }),
                    )
                })
                .child(button)
        });
        h_flex()
            .id("steps")
            .role(gpui::Role::List)
            .aria_label(words().text("stepsLabel"))
            .gap(px(8.0))
            .children(steps.collect::<Vec<_>>())
    }

    fn footer(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let (words, sending) = (words(), self.is_sending());
        let (label, icon) = match (self.step, self.account) {
            (Step::Kind | Step::Details, _) => (words.text("next"), "caret-right"),
            (Step::Review, Account::Github) => (words.text("openGitHub"), "arrow-square-out"),
            (Step::Review, Account::None) if sending => (words::SENDING, ""),
            (Step::Review, Account::None) => (words.text("send"), "paper-plane-tilt"),
        };
        let icon = if icon.is_empty() {
            Spinner::new().color(gpui::white()).into_any_element()
        } else {
            icons::icon(icon)
                .text_color(gpui::white())
                .into_any_element()
        };
        let stopped = self.step == Step::Review
            && self
                .trouble
                .as_ref()
                .is_some_and(|trouble| !trouble.can_send_again());
        let next = ui::button("next", Look::Primary, cx)
            .accessibility_label(label)
            .child(ui::content().child(label).child(icon))
            .on_click(cx.listener(|this, _, window, cx| this.go_on(window, cx)));
        h_flex()
            .w_full()
            .justify_between()
            .child(div().when(self.step != Step::Kind, |this| {
                this.child(
                    ui::labeled("back", Look::Outline, "caret-left", words.text("back"), cx)
                        .disabled(sending)
                        .on_click(cx.listener(|this, _, window, cx| this.go_back(window, cx))),
                )
            }))
            .child(ui::enabled(next, !sending && !stopped))
    }

    fn body(&self, cx: &mut Context<Self>) -> AnyElement {
        let words = words();
        let title = match self.step {
            Step::Kind => words.text("kindLabel"),
            Step::Details => words.text(&format!("kinds.{}.title", self.form.kind.id())),
            Step::Review => words.text("reviewTitle"),
        };
        let heading = div()
            .id("step-title")
            .track_focus(&self.heading)
            .role(gpui::Role::Heading)
            .aria_label(title)
            .mb(px(20.0))
            .text_size(px(16.0))
            .line_height(px(24.0))
            .font_weight(FontWeight::MEDIUM)
            .child(title);
        let step = match self.step {
            Step::Kind => self.kind_step(cx),
            Step::Details => self.details_step(cx),
            Step::Review => self.review_step(cx),
        };
        v_flex()
            .w_full()
            .child(heading)
            .child(step)
            .into_any_element()
    }
}

/// A column in the middle of the page.
fn column() -> Div {
    div()
        .w_full()
        .max_w(px(WIDTH + 64.0))
        .mx_auto()
        .px(px(32.0))
}

impl Render for FeedbackView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if let Some(sent) = self.sent.clone() {
            return self.sent_page(&sent, cx);
        }
        let words = words();
        let head = column().flex_none().pt(px(32.0)).pb(px(24.0)).child(
            v_flex()
                .gap(px(16.0))
                .child(ui::heading(
                    words.text("title"),
                    words.text("description"),
                    cx,
                ))
                .child(h_flex().ml(px(-4.0)).child(self.stepper(cx))),
        );
        let body = self.body(cx);
        let line = cx.theme().border;
        v_flex()
            .size_full()
            .child(head)
            .child(
                div()
                    .relative()
                    .w_full()
                    .flex_1()
                    .min_h_0()
                    .border_t_1()
                    .border_color(line)
                    .child(
                        div()
                            .id("feedback")
                            .size_full()
                            .overflow_y_scroll()
                            .track_scroll(&self.scroll)
                            .child(column().py(px(24.0)).child(body)),
                    )
                    .scrollbar(&self.scroll, ScrollbarAxis::Vertical),
            )
            .child(
                div()
                    .flex_none()
                    .w_full()
                    .border_t_1()
                    .border_color(line)
                    .bg(theme::card(cx))
                    .child(column().py(px(16.0)).child(self.footer(cx))),
            )
            .into_any_element()
    }
}

impl Workspace {
    /// The page that a report is about, and the facts that go with it.
    fn report_context(&self, cx: &gpui::App) -> (feedback::Page, Details) {
        let page = match self.page {
            Page::Library => feedback::Page::Library,
            Page::Editor if self.shows_letter(cx) => feedback::Page::CoverLetter,
            Page::Editor => feedback::Page::Editor,
            Page::Templates => feedback::Page::Templates,
            Page::Tracker => feedback::Page::Tracker,
            Page::Feedback => feedback::Page::Other,
        };
        let editor = self.editor.as_ref().map(|editor| editor.read(cx).resume());
        let version = env!("CARGO_PKG_VERSION");
        (page, Details::of_app(version, page, editor))
    }

    pub fn show_feedback(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.show_feedback_about(None, window, cx);
    }

    /// Goes to the feedback page. A known kind and area start a new report at
    /// its questions. What the person wrote there before stays.
    pub fn show_feedback_about(
        &mut self,
        about: Option<(Kind, Area)>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.page == Page::Feedback {
            return;
        }
        self.settle(cx);
        let (page, details) = self.report_context(cx);
        let started = self.feedback.clone().filter(|view| {
            let view = view.read(cx);
            view.is_sending() || (view.sent.is_none() && view.has_text())
        });
        if started.is_none() {
            let view = cx.new(|cx| FeedbackView::new(page, details, window, cx));
            if let Some((kind, area)) = about {
                view.update(cx, |view, cx| {
                    view.pick_kind(kind, window, cx);
                    view.form.area = area;
                    view.step = Step::Details;
                });
            }
            self.feedback = Some(view);
        }
        if let Some(view) = &self.feedback {
            view.read(cx).heading.clone().focus(window, cx);
        }
        self.page = Page::Feedback;
        cx.notify();
    }
}
