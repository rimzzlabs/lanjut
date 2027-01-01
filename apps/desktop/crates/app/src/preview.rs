//! The live A4 pages on their desk.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use gpui::{
    AnyElement, App, AppContext as _, Bounds, Context, Div, InteractiveElement as _, IntoElement,
    MouseButton, ParentElement as _, Pixels, Render, ScrollHandle, StatefulInteractiveElement as _,
    Styled as _, Task, WeakEntity, Window, div, prelude::FluentBuilder as _, px,
};
use gpui_component::{
    ActiveTheme as _,
    scroll::{ScrollableElement as _, ScrollbarAxis},
    v_flex,
};
use lanjut_core::layout::{PAGE_WIDTH, pages_on_screen, pages_to_edit};
use lanjut_core::letter::Letter;
use lanjut_core::model::Resume;
use lanjut_core::page_text::{Address, address_of, is_held, on_page};
use lanjut_core::rich_edit::RichText;
use lanjut_core::scene::{Mark, Scene};
use lanjut_core::spot::Spot;
use lanjut_core::templates::Template;

use crate::blocks::{Blocks, Step};
use crate::editor::Editor;
use crate::editor::page_text::words;
use crate::flight::{self, Place, Skin};
use crate::notice::Notice;
use crate::warm::Warming;
use crate::{copy, faces, moving, page, ui};

/// What the pages show next.
pub struct Request {
    pub resume: Arc<Resume>,
    /// The letter that shows in the place of its résumé.
    pub letter: Option<Arc<Letter>>,
    pub to_top: bool,
    /// Whether the pages tell the place of each text, for the edits there.
    pub places: bool,
    /// The texts that keep their place although they are empty.
    pub held: Vec<Address>,
    /// The text in use, as it is in its field.
    pub open: Option<(Address, RichText)>,
}

/// The words in the place of an empty text.
#[derive(Debug)]
pub struct Ghost {
    pub marks: Vec<Mark>,
    pub left: f32,
    pub width: f32,
    /// A line that the document can do without. The words show only while the
    /// person is at that part of it.
    pub is_optional: bool,
}

/// One printed line of a text of the résumé.
#[derive(Clone, Debug)]
pub struct Printed {
    pub page: usize,
    pub spot: Spot,
    pub address: Address,
    pub ghost: Option<Arc<Ghost>>,
}

/// The pages that show now, and what they were laid out from.
pub struct Drawn {
    pub pages: Vec<Arc<Scene>>,
    pub resume: Arc<Resume>,
    pub letter: Option<Arc<Letter>>,
    pub texts: Rc<Vec<Printed>>,
    pub open: Option<(Address, RichText)>,
    /// How many pages a file of the document has.
    pub printed: usize,
}

pub fn ghost(spot: &Spot, words: &str) -> Ghost {
    let ghost = |spot: &Spot| {
        let marks = spot.placeholder(words).marks;
        let right = marks.iter().filter_map(|mark| match mark {
            Mark::Text {
                x, glyphs, size, ..
            } => glyphs.last().map(|glyph| x + glyph.x + size * 0.6),
            _ => None,
        });
        let width = right.fold(spot.x, f32::max) - spot.x;
        (marks, width)
    };
    let (marks, width) = ghost(spot);
    // The words stand as the text would: from the middle, or from the right.
    let share = if (spot.x - PAGE_WIDTH / 2.0).abs() < 3.0 {
        0.5
    } else if spot.x > PAGE_WIDTH * 0.9 {
        1.0
    } else {
        0.0
    };
    if share == 0.0 {
        return Ghost {
            marks,
            left: spot.x,
            width,
            is_optional: false,
        };
    }
    let left = spot.x - width * share;
    let moved = Spot {
        x: left,
        ..spot.clone()
    };
    Ghost {
        marks: ghost(&moved).0,
        left,
        width,
        is_optional: false,
    }
}

/// What a layout gives.
pub struct LaidOut {
    pub scenes: Vec<Scene>,
    pub texts: Vec<Printed>,
    /// How many pages a file of the document has.
    pub printed: usize,
}

/// The part of a layout that another thread does.
fn lay_out(request: &Request) -> LaidOut {
    if let Some(letter) = &request.letter {
        return crate::editor::letter::page::lay_out(request, letter);
    }
    let resume = &*request.resume;
    if !request.places {
        let scenes = pages_on_screen(resume, Template::of(resume));
        return LaidOut {
            printed: scenes.len(),
            scenes,
            texts: Vec::new(),
        };
    }
    let open = request.open.as_ref();
    let open = open.map(|(address, text)| (address, text));
    let page = on_page(resume, &request.held, open);
    let mut scenes = pages_to_edit(&page, Template::of(resume));
    let mut texts = Vec::new();
    for (index, scene) in scenes.iter_mut().enumerate() {
        for spot in std::mem::take(&mut scene.spots) {
            let Some(address) = address_of(&page, &spot.place) else {
                continue;
            };
            let part = spot.place.part;
            let empty = part.has_placeholder() && is_held(&page, &address);
            texts.push(Printed {
                page: index,
                ghost: empty.then(|| ghost(&spot, &words::kind(resume, part, &address)).into()),
                spot,
                address,
            });
        }
    }
    LaidOut {
        printed: scenes.len(),
        scenes,
        texts,
    }
}

pub struct Preview {
    /// The editor whose person can change the texts on the pages.
    editor: Option<WeakEntity<Editor>>,
    drawn: Drawn,
    /// Where the pages were in the window at the last frame.
    boxes: Rc<RefCell<Vec<Bounds<Pixels>>>>,
    /// What moves on the pages.
    blocks: Blocks,
    /// The template of the résumé when this app cannot draw it.
    other_template: Option<String>,
    scroll: ScrollHandle,
    /// What to lay out next.
    next: Option<Request>,
    drawing: Option<Task<()>>,
    /// The pages in another look that come next.
    warming: Option<Rc<Warming>>,
    /// The letters of the page that `lend_page` gave.
    lent: Option<Rc<Warming>>,
    /// The résumé of the last frame.
    faded: Option<String>,
}

impl Preview {
    pub fn new(
        resume: &Resume,
        editor: Option<WeakEntity<Editor>>,
        cx: &mut Context<Self>,
    ) -> Self {
        let resume = Arc::new(resume.clone());
        let mut preview = Self {
            editor,
            drawn: Drawn {
                pages: Vec::new(),
                resume: resume.clone(),
                letter: None,
                texts: Rc::default(),
                open: None,
                printed: 0,
            },
            boxes: Rc::default(),
            blocks: Blocks::default(),
            other_template: None,
            scroll: ScrollHandle::new(),
            next: None,
            drawing: None,
            warming: None,
            lent: None,
            faded: None,
        };
        let first = Request {
            resume,
            letter: None,
            to_top: true,
            places: false,
            held: Vec::new(),
            open: None,
        };
        preview.request(first, cx);
        preview
    }

    /// Lays the résumé out away from the window's thread. The pages from
    /// before stay until then. Of the edits that come meanwhile only the last
    /// one is laid out.
    pub fn request(&mut self, mut request: Request, cx: &mut Context<Self>) {
        request.to_top |= self.next.as_ref().is_some_and(|next| next.to_top);
        self.next = Some(request);
        if self.drawing.is_some() {
            return;
        }
        self.drawing = Some(cx.spawn(async move |this, cx| {
            loop {
                let next = this.update(cx, |this, _| {
                    let next = this.next.take();
                    if next.is_none() {
                        this.drawing = None;
                    }
                    next.map(|next| (next, this.drawn.pages.clone()))
                });
                let Ok(Some((request, before))) = next else {
                    return;
                };
                let id = &request.resume.template_id;
                let other = Template::parse(id).is_none().then(|| id.clone());
                let (request, laid_out, pages, warming) = cx
                    .background_spawn(async move {
                        let mut laid_out = lay_out(&request);
                        let scenes = std::mem::take(&mut laid_out.scenes);
                        let pages: Vec<_> = scenes.into_iter().map(Arc::new).collect();
                        let warming = Warming::between(&before, &pages);
                        (request, laid_out, pages, warming)
                    })
                    .await;
                let LaidOut { texts, printed, .. } = laid_out;
                let loaded = this.update(cx, |this, cx| {
                    faces::load(pages.iter().map(|page| &**page), cx);
                    this.warming = warming.map(Rc::new);
                    if this.warming.is_some() {
                        cx.notify();
                    }
                    this.warming.clone()
                });
                if let Ok(Some(warming)) = loaded {
                    warming.wait(cx).await;
                }
                let shown = this.update(cx, |this, cx| {
                    this.warming = None;
                    let drawn = Drawn {
                        pages,
                        resume: request.resume,
                        letter: request.letter,
                        texts: texts.into(),
                        open: request.open,
                        printed,
                    };
                    let step = Step::between(&this.drawn, &drawn);
                    let now = cx.background_executor().now();
                    this.blocks.go_to(step, &this.drawn, &drawn, now);
                    this.drawn = drawn;
                    this.other_template = other;
                    if request.to_top {
                        this.scroll_to_top();
                    }
                    cx.notify();
                });
                if shown.is_err() {
                    return;
                }
            }
        }));
    }

    pub const fn is_drawn(&self) -> bool {
        self.drawing.is_none()
    }

    /// Shows a page that is known already, until the pages of the résumé that
    /// opens are laid out.
    pub fn lend_page(&mut self, page: Arc<Scene>, cx: &mut Context<Self>) {
        if !self.is_drawn() {
            self.lent = Some(Rc::new(Warming::alone(page.clone())));
            self.drawn.pages = vec![page];
            self.blocks = Blocks::default();
            self.drawn.texts = Rc::default();
            self.scroll_to_top();
            cx.notify();
        }
    }

    pub fn scroll_to_top(&self) {
        self.scroll.set_offset(gpui::Point::default());
    }

    pub fn page_count(&self) -> usize {
        self.drawn.pages.len()
    }

    pub const fn drawn(&self) -> &Drawn {
        &self.drawn
    }

    pub const fn boxes(&self) -> &Rc<RefCell<Vec<Bounds<Pixels>>>> {
        &self.boxes
    }

    /// Whether something on the pages is on its way. For the smoke test.
    pub fn glides(&self) -> bool {
        !self.blocks.rests()
    }

    pub fn typed_block_stands(&self) -> bool {
        self.blocks.typed_block_stands(&self.drawn)
    }

    pub const fn scroll(&self) -> &ScrollHandle {
        &self.scroll
    }
}

/// The space between two pages.
pub const SHEET_GAP: f32 = 23.0;

/// The pages under each other, as wide as there is room for, at most A4.
pub fn sheets(pages: &[Arc<Scene>], cx: &App) -> Div {
    sheets_under(pages, None, 1.0, Place::Sheet, Vec::new(), None, cx)
}

/// The pages of a résumé that is not made yet. The first one goes to the desk
/// with it, so its picture is ready before.
pub fn draft_sheets(pages: &[Arc<Scene>], cx: &App) -> Div {
    let place = |index| {
        if index == 0 {
            Place::Draft
        } else {
            Place::Sheet(index)
        }
    };
    let picture = pages.first().cloned().map(flight::picture);
    let layers = vec![picture.map(IntoElement::into_any_element)];
    sheets_under(pages, None, 1.0, place, layers, None, cx)
}

/// The same with something over each page, and with a share of the ink.
fn sheets_under(
    pages: &[Arc<Scene>],
    blocks: Option<&Blocks>,
    printed: f32,
    place: fn(usize) -> Place,
    layers: Vec<Option<AnyElement>>,
    warming: Option<&Rc<Warming>>,
    cx: &App,
) -> Div {
    let mut layers = layers.into_iter();
    let count = pages.len();
    // The paper is always light, so the counter keeps its light ink.
    let ink = gpui::rgb(0x52_52_52);
    let sheets = pages.iter().enumerate().map(|(index, scene)| {
        let shadows = vec![
            ui::shadow(1.0, 3.0, 0.0, 0.1),
            ui::shadow(1.0, 2.0, -1.0, 0.1),
        ];
        let skin = Skin {
            radius: 4.0,
            border: Some(cx.theme().border),
            shadows: shadows.clone(),
        };
        let away = flight::is_away(&place(index), cx);
        let alone = warming.filter(|warming| away && warming.stands_for(index));
        let warming = warming.filter(|warming| !warming.is_alone()).or(alone);
        let paper = div()
            .relative()
            .w_full()
            .rounded(px(4.0))
            .overflow_hidden()
            .border_1()
            .border_color(cx.theme().border)
            .shadow(shadows)
            .when(away, |this| this.opacity(0.0))
            .child(
                alone
                    .map(|_| page::blank(cx))
                    .or_else(|| blocks.and_then(|blocks| blocks.page(index, scene, cx)))
                    .unwrap_or_else(|| page::page(scene.clone(), cx))
                    .rounded(px(3.0)),
            )
            .children(warming.map(|warming| warming.layer(index)))
            .children(layers.next().flatten())
            .when(printed < 1.0, |this| {
                let veil = page::paper(cx).opacity(1.0 - printed);
                this.child(div().absolute().inset_0().bg(veil))
            })
            .child(
                div()
                    .absolute()
                    .bottom(px(15.0))
                    .right(px(15.0))
                    .text_size(px(10.4))
                    .text_color(ink)
                    .child(format!("{}/{count}", index + 1)),
            );
        let shown = blocks.map_or(1.0, |blocks| blocks.shown(index));
        div()
            .relative()
            .w_full()
            .when(shown < 1.0, |this| this.opacity(shown))
            .child(paper)
            .child(flight::spot(place(index), skin))
    });
    v_flex()
        .w_full()
        .max_w(px(PAGE_WIDTH))
        .mx_auto()
        .gap(px(SHEET_GAP))
        .children(sheets)
}

impl Render for Preview {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        flight::forget(|place| matches!(place, Place::Desk(_)), cx);
        let editor = self.editor.as_ref().and_then(WeakEntity::upgrade);
        let editor = editor.filter(|editor| editor.read(cx).edits_page());
        // Another résumé comes in as soon as its pages are there.
        let letter = self.drawn.letter.as_ref();
        let letter = letter.map_or_else(String::new, |letter| letter.id.clone());
        let id = self.drawn.resume.id.clone();
        let busy = flight::is_busy(cx);
        let other = self.faded.replace(id.clone()) != Some(id.clone());
        let shown = moving::entrance("pages", &id, busy, window, cx).opacity();
        // Between a résumé and its letters the paper stays, and what is on it
        // comes in.
        let printed = moving::entrance("print", &letter, busy || other, window, cx).opacity();
        let count = self.drawn.pages.len();
        let layer_shown = self.blocks.frame(window, cx);
        let wide = self.boxes.borrow().first().map(|page| page.size.width);
        let width = wide.map_or(PAGE_WIDTH, f32::from);
        let drawn = (&self.drawn.pages, self.drawn.texts.clone());
        let layers = editor.as_ref().map(|editor| {
            let layer = |index| {
                editor
                    .update(cx, |editor, cx| {
                        editor.page_layer(index, &drawn.1, &self.boxes, window, cx)
                    })
                    .map(|layer| {
                        if layer_shown >= 1.0 {
                            return layer;
                        }
                        let layer = div().absolute().inset_0().opacity(layer_shown).child(layer);
                        layer.into_any_element()
                    })
            };
            (0..count).map(layer).collect::<Vec<_>>()
        });
        let floating = editor
            .as_ref()
            .and_then(|editor| editor.update(cx, |editor, cx| editor.page_floating(window, cx)));
        let cursor = editor.as_ref().map(|editor| editor.read(cx).page_cursor());
        let notice = self
            .other_template
            .as_ref()
            .map(|id| Notice::warning("other-template", copy::templates::other_template(id)));
        let column = v_flex()
            .w_full()
            .gap(px(23.0))
            .opacity(shown)
            .children(notice)
            .child(sheets_under(
                drawn.0,
                Some(&self.blocks),
                printed,
                Place::Desk,
                layers.unwrap_or_default(),
                self.warming.as_ref().or(self.lent.as_ref()),
                cx,
            ))
            .children(self.blocks.leaving(width, cx));
        div()
            .relative()
            .size_full()
            .child(
                div()
                    .id("desk")
                    .size_full()
                    .overflow_y_scroll()
                    .track_scroll(&self.scroll)
                    .when_some(editor.zip(cursor), |this, (editor, cursor)| {
                        let [down, moved, up, out, left] = std::array::from_fn(|_| editor.clone());
                        this.cursor(cursor)
                            .on_mouse_down(MouseButton::Left, move |event, window, cx| {
                                down.update(cx, |this, cx| this.page_down(event, window, cx));
                            })
                            .on_mouse_move(move |event, window, cx| {
                                moved.update(cx, |this, cx| this.page_move(event, window, cx));
                            })
                            .on_mouse_up(MouseButton::Left, move |event, window, cx| {
                                up.update(cx, |this, cx| this.page_up(event, window, cx));
                            })
                            .on_mouse_up_out(MouseButton::Left, move |_, _, cx| {
                                out.update(cx, |this, cx| this.page_out(cx));
                            })
                            .on_hover(move |is_over, _, cx| {
                                if !is_over {
                                    left.update(cx, |this, cx| this.page_leave(cx));
                                }
                            })
                    })
                    .child(
                        div()
                            .w_full()
                            .px(px(24.0))
                            .pt(px(32.0))
                            .pb(px(96.0))
                            .child(column),
                    ),
            )
            .scrollbar(&self.scroll, ScrollbarAxis::Vertical)
            .children(floating)
    }
}
