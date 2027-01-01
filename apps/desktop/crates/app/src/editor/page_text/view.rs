//! What shows over a page that takes edits: the caret, the selection, the
//! words of an empty text, and the one Tab stop of each block.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use gpui::{
    AnyElement, App, Bounds, Context, CursorStyle, ElementInputHandler, Entity, Hsla,
    InteractiveElement as _, IntoElement, ParentElement as _, Pixels, SharedString,
    StatefulInteractiveElement as _, Styled as _, Window, canvas, div, fill, point,
    prelude::FluentBuilder as _, px, relative, size,
};
use gpui_component::ActiveTheme as _;
use lanjut_core::layout::{PAGE_HEIGHT, PAGE_WIDTH};
use lanjut_core::letter_words::LetterField;
use lanjut_core::page_text::Address;
use lanjut_core::scene::Scene;
use lanjut_core::spot::{Part, Place};

use super::{Editor, words};
use crate::preview::Printed;
use crate::rich::{self, RichField};
use crate::{copy, motion, page};

const CARET: Pixels = px(2.5);

/// The ink of a ring on the paper, which is light in both themes.
pub(super) fn ring_ink() -> Hsla {
    gpui::rgb(0x26_26_26).into()
}

/// The block that a text is in. Its texts share one Tab stop.
pub(super) fn block_of(place: &Place) -> Place {
    let empty: Arc<str> = "".into();
    let (part, entry) = match place.part {
        _ if place.section.is_empty() => (Part::Name, empty),
        Part::Heading => (Part::Heading, empty),
        Part::ItemName | Part::Level => (Part::ItemName, empty),
        _ => (Part::Body, place.entry.clone()),
    };
    Place {
        part,
        section: place.section.clone(),
        entry,
    }
}

/// The left and the right side of a text, in the coordinates of its page.
pub(super) fn sides(text: &Printed) -> (f32, f32) {
    let spot = &text.spot;
    text.ghost
        .as_ref()
        .map_or((spot.x - 1.0, spot.x + spot.width + 1.0), |ghost| {
            (ghost.left, ghost.left + ghost.width)
        })
}

/// The box around some texts of one page.
fn around(texts: &[&Printed]) -> Option<(f32, f32, f32, f32)> {
    texts
        .iter()
        .map(|text| {
            let (left, right) = sides(text);
            (left, text.spot.y, right, text.spot.y + text.spot.height)
        })
        .reduce(|one, other| {
            (
                one.0.min(other.0),
                one.1.min(other.1),
                one.2.max(other.2),
                one.3.max(other.3),
            )
        })
}

fn paint_field(field: &Entity<RichField>, index: usize, window: &mut Window, cx: &mut App) {
    let state = field.read(cx);
    let focus = state.focus().clone();
    let caret = state
        .page_caret()
        .filter(|caret| caret.page == index && state.shows_caret());
    for (page, area) in state.selected() {
        if page == index {
            window.paint_quad(fill(area, cx.theme().selection));
        }
    }
    for (page, area) in state.composed() {
        if page == index {
            let line = Bounds::new(
                area.bottom_left() - point(px(0.0), px(1.0)),
                size(area.size.width, px(1.0)),
            );
            window.paint_quad(fill(line, ring_ink()));
        }
    }
    if let Some(caret) = caret.filter(|_| focus.is_focused(window)) {
        let height = caret.letters * 1.2;
        let corner = caret.at + point(-CARET / 2.0, (caret.height - height) / 2.0);
        let area = Bounds::new(corner, size(CARET, height));
        window.paint_quad(fill(area, cx.theme().primary).corner_radii(px(1.0)));
    }
    if index == 0 {
        let handler = ElementInputHandler::new(Bounds::default(), field.clone());
        window.handle_input(&focus, handler, cx);
    }
}

impl Editor {
    pub(super) fn sides(&self, text: &Printed) -> (f32, f32) {
        let _ = self;
        sides(text)
    }

    /// The cursor over the pages.
    pub fn page_cursor(&self) -> CursorStyle {
        match &self.page.hover {
            Some(place) if place.part.is_typed() => CursorStyle::IBeam,
            Some(_) => CursorStyle::PointingHand,
            None => CursorStyle::Arrow,
        }
    }

    pub fn open_address(&self) -> Option<&Address> {
        self.page.open.as_ref().map(|open| &open.address)
    }

    /// The field that takes the keys of the open text.
    pub fn page_field(&self) -> Option<Entity<RichField>> {
        self.page.open.as_ref().map(|open| open.field.clone())
    }

    /// Whether a text still shows its placeholder. The letters in the field
    /// are newer than the page.
    fn is_empty_now(&self, text: &Printed, cx: &App) -> bool {
        let open = self.page.open.as_ref();
        let open = open.filter(|open| open.address == text.address);
        open.is_none_or(|open| open.field.read(cx).text().is_blank())
    }

    /// What a button of the page says that it is now.
    fn printed_value(&self, address: &Address) -> Option<String> {
        if *address != Address::Letter(LetterField::Date) {
            return self.read_text(address);
        }
        let day = self.printed_day();
        Some(if day.is_empty() {
            copy::letter::ADD_DATE.into()
        } else {
            day
        })
    }

    /// Whether the person is at the part of the document that a text is in.
    fn is_at_part(&self, text: &Printed, window: &Window) -> bool {
        let block = block_of(&text.spot.place);
        let stop = self.page.stops.get(&block);
        let open = self.page.open.as_ref();
        self.page.hover_block.as_ref() == Some(&block)
            || stop.is_some_and(|stop| stop.is_focused(window))
            || open.is_some_and(|open| block_of(&open.place) == block)
    }

    fn ghosts(
        &self,
        texts: &[Printed],
        index: usize,
        window: &mut Window,
        cx: &mut App,
    ) -> Vec<AnyElement> {
        let on_page = texts.iter().filter(|text| text.page == index);
        let shown = on_page.filter(|text| self.is_empty_now(text, cx));
        let (extra, always): (Vec<_>, Vec<_>) = shown
            .filter(|text| text.ghost.is_some())
            .partition(|text| text.ghost.as_ref().is_some_and(|ghost| ghost.is_optional));
        let mut layers = vec![(always, 1.0)];
        let mut blocks: Vec<(Place, Vec<&Printed>)> = Vec::new();
        for text in extra {
            let block = block_of(&text.spot.place);
            match blocks.iter_mut().find(|(other, _)| *other == block) {
                Some((_, texts)) => texts.push(text),
                None => blocks.push((block, vec![text])),
            }
        }
        for (block, texts) in blocks {
            let on = self.is_at_part(texts[0], window);
            let id = SharedString::from(format!("optional-{index}-{}", block.section));
            layers.push((texts, motion::fade(id, on, motion::POP, window, cx)));
        }
        let layers = layers.into_iter().filter(|(_, share)| *share > 0.0);
        layers
            .filter_map(|(texts, share)| Some(Self::ghost_layer(&texts, cx)?.opacity(share)))
            .map(IntoElement::into_any_element)
            .collect()
    }

    fn ghost_layer(texts: &[&Printed], cx: &App) -> Option<gpui::Div> {
        let mut scene = Scene::default();
        for ghost in texts.iter().filter_map(|text| text.ghost.as_ref()) {
            scene.marks.extend(ghost.marks.iter().cloned());
        }
        (!scene.marks.is_empty()).then(|| {
            div()
                .absolute()
                .inset_0()
                .child(page::over(scene.into(), cx))
        })
    }

    /// The stop of a block on one of its pages. A block that goes on over a
    /// page has one stop, on its first page, and its ring is where the current
    /// text is.
    fn stop(
        &mut self,
        (block, texts): (&Place, &[&Printed]),
        (index, drawn): (usize, &[Printed]),
        ring: Option<&Address>,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let (left, top, right, bottom) = around(texts)?;
        let focus = self
            .page
            .stops
            .entry(block.clone())
            .or_insert_with(|| cx.focus_handle().tab_stop(true))
            .clone();
        let all = self.texts_of(block, drawn);
        let is_first = all.first().is_some_and(|first| first.page == index);
        let current = all.get(self.rest_in(block, &all).unwrap_or(0))?;
        let resume = self.session.resume();
        let part = current.spot.place.part;
        let label = words::label(resume, part, &current.address);
        let (role, label) = if part.is_typed() {
            let role = if part == Part::Body {
                gpui::Role::MultilineTextInput
            } else {
                gpui::Role::TextInput
            };
            (role, label)
        } else {
            let value = self.printed_value(&current.address);
            let value = value.filter(|_| !current.spot.stops.is_empty());
            let value =
                value.unwrap_or_else(|| words::add(resume, &current.spot.place, &current.address));
            (gpui::Role::Button, words::value(&label, &value))
        };
        let ghost = current.ghost.is_some();
        let ghost = ghost.then(|| words::kind(resume, part, &current.address));
        let expanded = (!part.is_typed()).then(|| self.is_open_value(current));
        // What an entry does not have draws a ring of its own.
        let shows_ring = !current.spot.stops.is_empty() || current.ghost.is_some();
        let ring = (shows_ring && ring == Some(&current.address))
            .then(|| {
                let of = texts.iter().filter(|text| text.address == current.address);
                around(&of.copied().collect::<Vec<_>>())
            })
            .flatten();
        let across = |value: f32| relative(value / PAGE_WIDTH);
        let down = |value: f32| relative(value / PAGE_HEIGHT);
        let key_block = block.clone();
        let id = format!("block-{}-{}-{:?}", block.section, block.entry, block.part);
        let stop = div()
            .id(SharedString::from(id))
            .absolute()
            .left(across(left))
            .top(down(top))
            .w(across(right - left))
            .h(down(bottom - top))
            .role(role)
            .aria_label(label)
            .aria_description(words::MOVE_HINT)
            .when_some(ghost, |this, ghost| this.aria_placeholder(ghost))
            .when_some(expanded, |this, expanded| this.aria_expanded(expanded))
            .track_focus(&focus)
            .key_context(rich::FIELD)
            .on_action(cx.listener(|this, _: &rich::Nest, window, cx| {
                this.tab_in_block(true, window, cx);
            }))
            .on_action(cx.listener(|this, _: &rich::Unnest, window, cx| {
                this.tab_in_block(false, window, cx);
            }))
            .on_key_down(cx.listener(move |this, event, window, cx| {
                this.on_block_key(&key_block, event, window, cx);
            }));
        let ring = ring.map(|(left, top, right, bottom)| {
            div()
                .absolute()
                .left(across(left - 3.0))
                .top(down(top - 1.0))
                .w(across(right - left + 6.0))
                .h(down(bottom - top + 2.0))
                .rounded(px(2.0))
                .border_2()
                .border_color(ring_ink())
        });
        Some(
            div()
                .absolute()
                .inset_0()
                .children(is_first.then_some(stop))
                .children(ring)
                .into_any_element(),
        )
    }

    /// Everything over one page.
    pub fn page_layer(
        &mut self,
        index: usize,
        texts: &[Printed],
        boxes: &Rc<RefCell<Vec<Bounds<Pixels>>>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        if !self.page.on {
            return None;
        }
        let boxes = boxes.clone();
        let mut blocks: Vec<(Place, Vec<&Printed>)> = Vec::new();
        for text in texts.iter().filter(|text| text.page == index) {
            if !self.is_offered(text) {
                continue;
            }
            let block = block_of(&text.spot.place);
            match blocks.iter_mut().find(|(other, _)| *other == block) {
                Some((_, texts)) => texts.push(text),
                None => blocks.push((block, vec![text])),
            }
        }
        let ring = self.ring_in(texts, window);
        let stops: Vec<_> = blocks
            .iter()
            .filter_map(|(block, on_page)| {
                self.stop((block, on_page), (index, texts), ring.as_ref(), cx)
            })
            .collect();
        let ghosts = self.ghosts(texts, index, window, cx);
        let width = boxes.borrow().get(index).map(|page| page.size.width);
        let scale = width.map_or(1.0, |width| width / px(PAGE_WIDTH));
        let values = self.values(texts, (index, scale), window, cx);
        let (placing, painting) = (cx.entity(), cx.entity());
        let drawing = canvas(
            move |bounds, window, cx| {
                {
                    let mut boxes = boxes.borrow_mut();
                    boxes.truncate(index);
                    boxes.push(bounds);
                }
                Self::place_page(&placing, index, window, cx);
            },
            move |_, (), window, cx| {
                let ground = cx.theme().primary.opacity(0.16);
                for area in painting.read(cx).placeholders_on(index, cx) {
                    window.paint_quad(fill(area, ground).corner_radii(px(3.0)));
                }
                if let Some(field) = painting.read(cx).page_field() {
                    paint_field(&field, index, window, cx);
                }
            },
        );
        Some(
            div()
                .absolute()
                .inset_0()
                .children(ghosts)
                .child(drawing.absolute().inset_0().size_full())
                .children(stops)
                .children(values)
                .into_any_element(),
        )
    }

    fn place_page(this: &Entity<Self>, index: usize, window: &mut Window, cx: &mut App) {
        this.update(cx, |this, cx| {
            this.place_text(cx);
            this.reveal_rest(index, window, cx);
        });
    }

    /// The keys of the open text, and what floats beside it.
    pub fn page_floating(&self, window: &Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        if !self.page.on {
            return None;
        }
        let field = self.page_field();
        let links = field
            .as_ref()
            .is_some_and(|field| field.read(cx).is_linking());
        self.page.form_shown.set(self.page.link_open || links);
        let field = field.map(|field| div().absolute().top_0().left_0().child(field));
        Some(
            div()
                .absolute()
                .inset_0()
                .children(field)
                .children(self.beside(window, cx))
                .into_any_element(),
        )
    }
}
