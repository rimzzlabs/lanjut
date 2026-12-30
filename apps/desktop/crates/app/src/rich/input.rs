//! What Windows asks of a rich text field: typed text, and the words that an
//! input method composes. Windows counts in UTF-16.

use std::ops::Range;

use gpui::{Bounds, Context, EntityInputHandler, Pixels, Point, UTF16Selection, Window, size};

use super::RichField;
use super::element::LINE;

impl RichField {
    fn to_utf16(&self, offset: usize) -> usize {
        self.text.text()[..offset].encode_utf16().count()
    }

    fn byte_of_utf16(&self, offset: usize) -> usize {
        let mut units = 0;
        for (at, letter) in self.text.text().char_indices() {
            if units >= offset {
                return at;
            }
            units += letter.len_utf16();
        }
        self.text.len()
    }

    fn range_to_utf16(&self, range: &Range<usize>) -> Range<usize> {
        self.to_utf16(range.start)..self.to_utf16(range.end)
    }

    fn range_from_utf16(&self, range: &Range<usize>) -> Range<usize> {
        self.byte_of_utf16(range.start)..self.byte_of_utf16(range.end)
    }
}

impl EntityInputHandler for RichField {
    fn text_for_range(
        &mut self,
        range: Range<usize>,
        actual: &mut Option<Range<usize>>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<String> {
        let range = self.range_from_utf16(&range);
        actual.replace(self.range_to_utf16(&range));
        Some(self.text.text()[range].to_owned())
    }

    fn selected_text_range(
        &mut self,
        _: bool,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        Some(UTF16Selection {
            range: self.range_to_utf16(&self.selection),
            reversed: self.reversed,
        })
    }

    fn set_selected_text_range(
        &mut self,
        range: Range<usize>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.selection = self.range_from_utf16(&range);
        self.reversed = false;
        self.moved(window, cx);
    }

    fn text_length_utf16(&mut self, _: &mut Window, _: &mut Context<Self>) -> Option<usize> {
        Some(self.to_utf16(self.text.len()))
    }

    fn marked_text_range(&self, _: &mut Window, _: &mut Context<Self>) -> Option<Range<usize>> {
        self.marked.as_ref().map(|range| self.range_to_utf16(range))
    }

    fn unmark_text(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.marked = None;
        window.notify_text_input_changed(&self.focus);
        cx.notify();
    }

    fn replace_text_in_range(
        &mut self,
        range: Option<Range<usize>>,
        text: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match range {
            Some(range) => {
                self.marked = None;
                let range = self.range_from_utf16(&range);
                self.put(range, text, window, cx);
            }
            None => self.insert(text, window, cx),
        }
        self.next_style = None;
        self.rule = None;
        self.after_typing(text, window, cx);
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        range: Option<Range<usize>>,
        text: &str,
        selected: Option<Range<usize>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let range = range
            .map(|range| self.range_from_utf16(&range))
            .or_else(|| self.marked.clone())
            .unwrap_or_else(|| self.selection.clone());
        let start = range.start;
        self.put(range, text, window, cx);
        self.marked = (!text.is_empty()).then(|| start..start + text.len());
        if let Some(selected) = selected {
            let base = self.to_utf16(start);
            let next = self.range_from_utf16(&(base + selected.start..base + selected.end));
            let end = start + text.len();
            self.selection = next.start.min(end)..next.end.min(end);
        }
    }

    fn bounds_for_range(
        &mut self,
        range: Range<usize>,
        bounds: Bounds<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        let range = self.range_from_utf16(&range);
        let (layout, _) = self.layout.as_ref()?;
        let (from, to) = (layout.position(range.start), layout.position(range.end));
        let width = if from.y == to.y {
            to.x - from.x
        } else {
            Pixels::ZERO
        };
        Some(Bounds::new(bounds.origin + from, size(width, LINE)))
    }

    fn character_index_for_point(
        &mut self,
        at: Point<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<usize> {
        self.layout.as_ref()?;
        Some(self.to_utf16(self.place_at(at)))
    }
}
