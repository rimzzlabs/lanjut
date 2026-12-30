//! The frame of every dialog, with the measures of the web app: its corners,
//! padding, title, close button, and row of buttons.

use std::cell::RefCell;
use std::rc::Rc;

use gpui::{
    AnyElement, App, BoxShadow, ClickEvent, Div, FontWeight, InteractiveElement as _, IntoElement,
    MouseButton, ParentElement, SharedString, Styled as _, Window, WindowControlArea, div, point,
    prelude::FluentBuilder as _, px,
};
use gpui_component::{
    ActiveTheme as _, TITLE_BAR_HEIGHT, Theme, WindowExt as _,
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
/// What the window keeps free around a card, and the room for its shadow.
const EDGE: f32 = 16.0;
const ROOM: f32 = 24.0;
/// The blur of the web makes the page behind quiet. Without it, the same quiet
/// needs a little more than the 32 percent there.
const DIM: f32 = 0.38;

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
    width: f32,
    kind: Kind,
    title: SharedString,
    marked: Option<Vec<Piece>>,
    hint: Option<SharedString>,
    marked_hint: Option<Vec<Piece>>,
    body: Vec<AnyElement>,
    whole: Option<AnyElement>,
    buttons: Vec<AnyElement>,
}

/// `AlertDialog` of the web.
pub fn question(dialog: Dialog, title: impl Into<SharedString>) -> Ask {
    Ask::new(
        dialog.overlay_closable(false),
        512.0,
        Kind::Question,
        title.into(),
    )
}

/// `Dialog` of the web.
pub fn form(dialog: Dialog, title: impl Into<SharedString>) -> Ask {
    Ask::new(dialog, 448.0, Kind::Form, title.into())
}

/// A form that only its buttons close.
pub fn plain(dialog: Dialog, title: impl Into<SharedString>) -> Ask {
    Ask::new(dialog, 448.0, Kind::Plain, title.into())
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
            .bg(gpui::black().opacity(DIM * share))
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
    fn new(dialog: Dialog, width: f32, kind: Kind, title: SharedString) -> Self {
        Self {
            dialog,
            width,
            kind,
            title,
            marked: None,
            hint: None,
            marked_hint: None,
            body: Vec::new(),
            whole: None,
            buttons: Vec::new(),
        }
    }

    fn with(mut self, change: impl FnOnce(Dialog) -> Dialog) -> Self {
        self.dialog = change(self.dialog);
        self
    }

    pub fn w(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    /// A view that draws its own `panel` and `foot`.
    pub fn whole(mut self, view: impl IntoElement) -> Self {
        self.whole = Some(view.into_any_element());
        self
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
            self.title,
            self.marked.as_deref(),
            self.hint,
            self.marked_hint.as_deref(),
            cx,
        );
        let (body, whole, buttons) = (self.body, self.whole, self.buttons);
        let ink = cx.theme().foreground;
        let has_panel = !body.is_empty() || whole.is_some();
        let card = v_flex()
            .relative()
            .top(px(rise))
            .w_full()
            .min_h_0()
            .max_h_full()
            .rounded(px(ui::RADIUS_XL))
            .border_1()
            .border_color(cx.theme().border)
            .bg(theme::card(cx))
            .shadow(shadow())
            .occlude()
            .child(head.map(|this| {
                let this = this
                    .p(px(PADDING))
                    .when(has_close, |this| this.pr(px(56.0)));
                if has_panel { this.pb(px(12.0)) } else { this }
            }))
            .when(!body.is_empty(), |this| this.child(panel(PADDING, body)))
            .children(whole)
            .when(!buttons.is_empty(), |this| this.child(foot(buttons, cx)))
            // The last one, so that Tab comes to it after the fields.
            .when(has_close, |this| {
                this.child(
                    div().absolute().top(px(16.0)).right(px(16.0)).child(
                        ui::icon_button("close-dialog", "x", copy::window::CLOSE, 32.0, cx)
                            .on_click(|_, window, cx| window.close_dialog(cx)),
                    ),
                )
            });
        // The surface of the library is as high as the window, and nobody sees
        // it. The card stands in it with a quarter of the free height above.
        let content = v_flex()
            .size_full()
            .px(px(ROOM))
            .child(beside(!is_question))
            .child(div().flex_grow(1.0).flex_basis(px(0.0)))
            .child(card)
            .child(div().flex_grow(3.0).flex_basis(px(0.0)));
        let content = Rc::new(RefCell::new(Some(content.into_any_element())));
        let height = window.viewport_size().height - px(2.0 * EDGE);
        self.dialog
            .w(px(self.width + 2.0 * ROOM))
            .h(height)
            .centered()
            // The library fades it. The way up is `rise`, because its own one
            // comes from above.
            .entrance(DialogEntrance::Fade)
            .close_button(false)
            .bg(gpui::transparent_black())
            .border_0()
            .shadow(Vec::new())
            .p(px(0.0))
            // The title of the library only names the dialog for a screen
            // reader. It does not show, and it always takes one line.
            .text_color(gpui::transparent_black())
            .whitespace_nowrap()
            .title(spoken)
            .content(move |place, _, _| {
                place
                    .min_h_0()
                    .rounded_none()
                    .mt(px(-UNDER_TITLE))
                    .text_color(ink)
                    .whitespace_normal()
                    .children(content.take())
            })
    }
}

/// The body between the title and the buttons. It scrolls in a short window.
pub fn panel(gap: f32, body: impl IntoIterator<Item = AnyElement>) -> Div {
    div().flex_1().min_h_0().overflow_hidden().child(
        v_flex()
            .size_full()
            .overflow_y_scrollbar()
            .p(px(PADDING))
            .pt(px(4.0))
            .gap(px(gap))
            .children(body),
    )
}

/// The bar of buttons at the bottom.
pub fn foot(buttons: impl IntoIterator<Item = AnyElement>, cx: &App) -> Div {
    h_flex()
        .flex_none()
        .flex_wrap()
        .justify_end()
        .gap(px(8.0))
        .px(px(PADDING))
        .py(px(16.0))
        .border_t_1()
        .border_color(cx.theme().border)
        .rounded_b(px(ui::RADIUS_XL - 1.0))
        .bg(cx.theme().muted.opacity(0.72))
        .children(buttons)
}

/// A press beside the card closes a form. The empty ground also moves the
/// window, as the backdrop of the library does.
fn beside(closes: bool) -> impl IntoElement {
    div()
        .absolute()
        .inset_0()
        .window_control_area(WindowControlArea::Drag)
        .when(closes, |this| {
            this.on_mouse_down(MouseButton::Left, |event, window, cx| {
                if event.position.y >= TITLE_BAR_HEIGHT {
                    cx.stop_propagation();
                    window.close_dialog(cx);
                }
            })
        })
}

/// `shadow-lg/5` of the web.
fn shadow() -> Vec<BoxShadow> {
    [(10.0, 15.0, -3.0), (4.0, 6.0, -4.0)]
        .map(|(y, blur, spread)| BoxShadow {
            color: gpui::black().opacity(0.05),
            offset: point(px(0.0), px(y)),
            blur_radius: px(blur),
            spread_radius: px(spread),
            inset: false,
        })
        .into()
}

impl ParentElement for Ask {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.body.extend(elements);
    }
}

fn head(
    title: SharedString,
    marked: Option<&[Piece]>,
    hint: Option<SharedString>,
    marked_hint: Option<&[Piece]>,
    cx: &App,
) -> Div {
    let title = div()
        .text_size(px(20.0))
        .line_height(px(25.0))
        .font_weight(FontWeight::BOLD)
        .map(|this| match marked {
            Some(pieces) => this.child(ui::with_strong(pieces)),
            None => this.child(title),
        });
    v_flex()
        .flex_none()
        .gap(px(8.0))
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
