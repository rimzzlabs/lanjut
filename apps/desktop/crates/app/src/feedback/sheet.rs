//! Where the form shows: over the page that the report is about, as a sheet,
//! or as a drawer in a narrow window. The page below stays as it is.

use std::rc::Rc;

use gpui::{
    AnyElement, App, AppContext as _, Context, FocusHandle, IntoElement as _, ParentElement as _,
    Styled as _, Subscription, Window, div, prelude::FluentBuilder as _, px,
};
use lanjut_core::feedback::{self, Area, Details, Kind, WordingLanguage};

use super::{Closing, FeedbackView, Step};
use crate::copy;
use crate::drawer::{self, Close, Drawer, LG};
use crate::slide::Slide;
use crate::titlebar::STRIP;
use crate::workspace::{Page, Workspace};

const WIDTH: f32 = 640.0;

/// Whether the form is open, and what the focus goes back to.
pub struct FeedbackSheet {
    pub open: bool,
    /// The button of the sidebar. A press with the mouse does not give it the
    /// focus, and it still gets it back, as on the web.
    pub button: FocusHandle,
    before: Option<FocusHandle>,
    slide: Slide,
    _closing: Option<Subscription>,
}

impl FeedbackSheet {
    pub fn new(cx: &App) -> Self {
        Self {
            open: false,
            button: cx.focus_handle(),
            before: None,
            slide: Slide::default(),
            _closing: None,
        }
    }
}

impl Workspace {
    /// The page that a report is about, and the facts that go with it.
    fn report_context(&self, cx: &App) -> (feedback::Page, Details) {
        let page = match self.page {
            Page::Library => feedback::Page::Library,
            Page::Editor if self.shows_letter(cx) => feedback::Page::CoverLetter,
            Page::Editor => feedback::Page::Editor,
            Page::Templates => feedback::Page::Templates,
            Page::Tracker => feedback::Page::Tracker,
        };
        let editor = self.editor.as_ref().map(|editor| editor.read(cx).resume());
        let version = env!("CARGO_PKG_VERSION");
        let language = WordingLanguage::parse(copy::language()).unwrap_or_default();
        (page, Details::of_app(version, language, page, editor))
    }

    /// What the button of the sidebar does.
    pub fn show_feedback(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.show_feedback_about(None, window, cx);
    }

    /// Opens an empty form, as the web app does each time. A known kind and
    /// area start it at its questions. Only a report that was on the way as
    /// the person closed it is still there.
    pub fn show_feedback_about(
        &mut self,
        about: Option<(Kind, Area)>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.feedback_sheet.open {
            return;
        }
        let on_its_way = self.feedback.clone().filter(|view| view.read(cx).left);
        let view = on_its_way.unwrap_or_else(|| {
            let (page, details) = self.report_context(cx);
            let view = cx.new(|cx| FeedbackView::new(page, details, window, cx));
            if let Some((kind, area)) = about {
                view.update(cx, |view, cx| {
                    view.pick_kind(kind, window, cx);
                    view.about = area;
                    view.form.area = area;
                    view.step = Step::Details;
                });
            }
            view
        });
        view.update(cx, |view, _| view.left = false);
        self.feedback_sheet._closing =
            Some(
                cx.subscribe_in(&view, window, |this, _, _: &Closing, window, cx| {
                    this.close_feedback(window, cx);
                }),
            );
        self.feedback_sheet.before = if about.is_some() {
            window.focused(cx)
        } else {
            Some(self.feedback_sheet.button.clone())
        };
        self.feedback_sheet.open = true;
        view.read(cx).focus.clone().focus(window, cx);
        self.feedback = Some(view);
        cx.notify();
    }

    pub fn close_feedback(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !std::mem::take(&mut self.feedback_sheet.open) {
            return;
        }
        if let Some(view) = &self.feedback {
            view.update(cx, |view, _| view.left = view.is_sending());
        }
        match self.feedback_sheet.before.take() {
            Some(before) => before.focus(window, cx),
            // It is still drawn on its way out, and hears no more keys.
            None => window.blur(cx),
        }
        cx.notify();
    }

    pub(crate) fn feedback_layer(
        &mut self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let open = self.feedback_sheet.open;
        let share = self.feedback_sheet.slide.frame(open, false, window, cx);
        let Some(share) = share else {
            // It is gone, and its text with it.
            self.feedback.take_if(|view| !view.read(cx).left);
            return None;
        };
        let view = self.feedback.clone()?;
        let workspace = cx.weak_entity();
        let close: Close = Rc::new(move |window, cx| {
            workspace
                .update(cx, |this, cx| this.close_feedback(window, cx))
                .ok();
        });
        let focus = view.read(cx).focus.clone();
        let low = drawer::is_below(LG, window);
        let content = div().relative().size_full().child(view).when(!low, |this| {
            this.child(
                div()
                    .absolute()
                    .top(px(16.0))
                    .right(px(drawer::aside(16.0)))
                    .child(drawer::close_button(&close, cx)),
            )
        });
        let drawer = Drawer {
            id: "feedback-sheet",
            label: copy::shell::FEEDBACK.into(),
            content: content.into_any_element(),
            close,
            open,
            share,
        };
        let slide = &self.feedback_sheet.slide;
        Some(if low {
            drawer::from_below(drawer, &focus, slide, window, cx)
        } else {
            let room = f32::from(crate::visible::room(window).width);
            drawer::from_right(drawer, (WIDTH.min(room * 0.94), STRIP), &focus, cx)
        })
    }
}
