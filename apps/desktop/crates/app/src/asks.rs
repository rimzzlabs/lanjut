//! The frame of every dialog, with the measures of the web app: its corners,
//! padding, title, close button, and row of buttons.

use std::cell::RefCell;
use std::rc::Rc;

use gpui::{
    AnyElement, App, ClickEvent, Div, FontWeight, IntoElement, ParentElement, SharedString,
    Styled as _, Window, div, prelude::FluentBuilder as _, px,
};
use gpui_component::{
    ActiveTheme as _, Theme, WindowExt as _,
    dialog::{Dialog, DialogEntrance},
    h_flex,
    scroll::ScrollableElement as _,
    v_flex,
};
use lanjut_core::words::Piece;

use crate::moving::Moving;
use crate::{copy, motion, theme, ui};

const PADDING: f32 = 24.0;
/// Where the content of the library starts, under its own title: a line of
/// 17.5 px and a gap of 7 px.
const UNDER_TITLE: f32 = 24.5;
/// The room for the focus ring of a control at the edge of the scrolled part.
const RING: f32 = 3.0;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    /// It waits for an answer: no close button, and a press beside it does
    /// nothing.
    Question,
    Form,
    /// A form without a close button.
    Plain,
}

pub struct Ask {
    dialog: Dialog,
    kind: Kind,
    title: SharedString,
    marked: Option<Vec<Piece>>,
    hint: Option<SharedString>,
    marked_hint: Option<Vec<Piece>>,
    body: Vec<AnyElement>,
    buttons: Vec<AnyElement>,
}

/// `AlertDialog` of the web.
pub fn question(dialog: Dialog, title: impl Into<SharedString>) -> Ask {
    Ask::new(
        dialog.w(px(512.0)).overlay_closable(false),
        Kind::Question,
        title.into(),
    )
}

/// `Dialog` of the web.
pub fn form(dialog: Dialog, title: impl Into<SharedString>) -> Ask {
    Ask::new(dialog.w(px(448.0)), Kind::Form, title.into())
}

/// A form that only its buttons close.
pub fn plain(dialog: Dialog, title: impl Into<SharedString>) -> Ask {
    Ask::new(dialog.w(px(448.0)), Kind::Plain, title.into())
}

pub fn text_of(pieces: &[Piece]) -> String {
    pieces.iter().map(|piece| piece.text.as_str()).collect()
}

/// A delete question. The name of what goes is bold.
pub fn delete(dialog: Dialog, title: Vec<Piece>, hint: Vec<Piece>) -> Ask {
    let mut ask = question(dialog, text_of(&title)).hint(text_of(&hint));
    ask.marked = Some(title);
    ask.marked_hint = Some(hint);
    ask
}

/// Dims what is behind the dialogs. It is one for all of them, so it stays when
/// one goes and the next one comes. The web blurs it too, which this window
/// cannot.
pub fn backdrop(window: &mut Window, cx: &mut App) -> Option<Div> {
    let asks = window.has_active_dialog(cx);
    let time = pace(asks, cx);
    let share = motion::fade("dialog-backdrop", asks, time, window, cx);
    (share > 0.0).then(|| {
        div()
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .bg(gpui::black().opacity(0.1 * share))
    })
}

/// The library asks the theme how long a dialog takes, in and out.
fn pace(comes: bool, cx: &mut App) -> std::time::Duration {
    let time = if comes {
        motion::ASK_IN
    } else {
        motion::ASK_OUT
    };
    if Theme::global(cx).motion.duration_normal != time {
        Theme::global_mut(cx).motion.duration_normal = time;
    }
    time
}

/// How far under its place a dialog still is.
fn rise(window: &mut Window, cx: &mut App) -> f32 {
    let asks = window.has_active_dialog(cx);
    pace(asks, cx);
    let way = window.use_keyed_state("dialog-rise", cx, |_, _| {
        let mut way = Moving::new(motion::ASK_WAY, motion::PAGE, 0.1);
        way.to(0.0);
        way
    });
    way.update(cx, |way, cx| {
        way.to(if asks { 0.0 } else { motion::ASK_WAY / 2.0 });
        if cx.reduce_motion() {
            way.finish();
        }
        way.frame(window, cx)
    })
}

impl Ask {
    fn new(dialog: Dialog, kind: Kind, title: SharedString) -> Self {
        Self {
            dialog,
            kind,
            title,
            marked: None,
            hint: None,
            marked_hint: None,
            body: Vec::new(),
            buttons: Vec::new(),
        }
    }

    fn with(mut self, change: impl FnOnce(Dialog) -> Dialog) -> Self {
        self.dialog = change(self.dialog);
        self
    }

    pub fn w(self, width: f32) -> Self {
        self.with(|dialog| dialog.w(px(width)))
    }

    /// The line under the title.
    pub fn hint(mut self, hint: impl Into<SharedString>) -> Self {
        self.hint = Some(hint.into());
        self
    }

    pub fn button(mut self, button: impl IntoElement) -> Self {
        self.buttons.push(button.into_any_element());
        self
    }

    /// Escape does not close it.
    pub fn stays(self) -> Self {
        self.with(|dialog| dialog.keyboard(false))
    }

    /// Enter in a field. It gives whether the dialog can close.
    pub fn on_ok(self, act: impl Fn(&ClickEvent, &mut Window, &mut App) -> bool + 'static) -> Self {
        self.with(|dialog| dialog.on_ok(act))
    }

    pub fn show(self, window: &mut Window, cx: &mut App) -> Dialog {
        let rise = rise(window, cx);
        let has_close = self.kind == Kind::Form;
        let is_question = self.kind == Kind::Question;
        // A screen reader reads a question with what it asks about.
        let spoken = match &self.hint {
            Some(hint) if is_question => format!("{} {hint}", self.title).into(),
            _ => self.title.clone(),
        };
        let head = head(
            self.kind,
            self.title,
            self.marked.as_deref(),
            self.hint,
            self.marked_hint.as_deref(),
            cx,
        );
        let (body, buttons) = (self.body, self.buttons);
        let ink = cx.theme().foreground;
        let content = v_flex()
            .size_full()
            .min_h_0()
            .gap(px(PADDING))
            .child(head)
            .when(!body.is_empty(), |this| {
                this.child(
                    div()
                        .flex_1()
                        .min_h_0()
                        .overflow_hidden()
                        .m(px(-RING))
                        .child(
                            v_flex()
                                .size_full()
                                .overflow_y_scrollbar()
                                .p(px(RING))
                                .gap(px(PADDING))
                                .children(body),
                        ),
                )
            })
            .when(!buttons.is_empty(), |this| {
                this.child(
                    h_flex()
                        .flex_none()
                        .flex_wrap()
                        .justify_end()
                        .gap(px(8.0))
                        .children(buttons),
                )
            })
            // The last one, so that Tab comes to it after the fields.
            .when(has_close, |this| {
                this.child(
                    div().absolute().top(px(-8.0)).right(px(-8.0)).child(
                        ui::icon_button("close-dialog", "x", copy::window::CLOSE, 32.0, cx)
                            .on_click(|_, window, cx| window.close_dialog(cx)),
                    ),
                )
            });
        let content = Rc::new(RefCell::new(Some(content.into_any_element())));
        self.dialog
            .centered()
            // The library fades it. The way up is `rise`, because its own one
            // comes from above.
            .entrance(DialogEntrance::Fade)
            .relative()
            .top(px(rise))
            .close_button(false)
            .bg(theme::card(cx))
            .rounded(px(ui::RADIUS_XL))
            .border_0()
            .shadow(vec![ui::ring(ink.opacity(0.1))])
            .p(px(PADDING))
            .pt(px(0.0))
            // The title of the library only names the dialog for a screen
            // reader. It does not show, and it always takes one line.
            .text_color(gpui::transparent_black())
            .whitespace_nowrap()
            .title(spoken)
            .content(move |place, _, _| {
                place
                    .min_h_0()
                    .rounded_none()
                    .mt(px(PADDING - UNDER_TITLE))
                    .text_color(ink)
                    .whitespace_normal()
                    .children(content.take())
            })
    }
}

impl ParentElement for Ask {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.body.extend(elements);
    }
}

fn head(
    kind: Kind,
    title: SharedString,
    marked: Option<&[Piece]>,
    hint: Option<SharedString>,
    marked_hint: Option<&[Piece]>,
    cx: &App,
) -> impl IntoElement + use<> {
    let (size, line, gap) = match kind {
        Kind::Question => (18.0, 28.0, 6.0),
        Kind::Form | Kind::Plain => (14.0, 14.0, 8.0),
    };
    let title = div()
        .text_size(px(size))
        .line_height(px(line))
        .font_weight(FontWeight::MEDIUM)
        // The close button is beside it.
        .when(kind == Kind::Form, |this| this.pr(px(PADDING)))
        .map(|this| match marked {
            Some(pieces) => this.child(ui::with_strong(pieces)),
            None => this.child(title),
        });
    v_flex()
        .flex_none()
        .gap(px(gap))
        .child(title)
        .children(hint.map(|hint| {
            let line = div()
                .text_size(px(14.0))
                .line_height(px(20.0))
                .text_color(cx.theme().muted_foreground);
            match marked_hint {
                Some(pieces) => line.child(ui::with_strong(pieces)),
                None => line.child(hint),
            }
        }))
}
