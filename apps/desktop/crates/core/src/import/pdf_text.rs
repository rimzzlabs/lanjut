//! The runs of text on a page, with their places. It mirrors pdf.js's
//! `getTextContent`, which decides where a word and a line end.

use std::collections::HashSet;

use hayro_syntax::content::UntypedIter;
use hayro_syntax::object::{Array, Dict, Name, ObjRef, Object, Stream};

use super::bidi::{in_reading_order, normalize};
use super::pdf_font::{Font, Kind, number, numbers};
use super::pdf_fonts::Fonts;
use super::pdf_state::{IDENTITY, Matrix, Run, State, matrix, multiply};
use super::pdf_stream::Reads;

/// Forms inside forms, deeper than any real page nests them.
const MAX_DEPTH: usize = 24;
const MAX_SAVED: usize = 4096;

/// A run of text on the page.
#[derive(Clone, Debug)]
pub(super) struct Item {
    pub text: String,
    pub width: f64,
    pub transform: Matrix,
    pub font: usize,
    pub ends_line: bool,
}

/// The parts of a page's resources that text needs.
#[derive(Clone)]
pub(super) struct Resources<'a> {
    pub fonts: Dict<'a>,
    pub forms: Dict<'a>,
    pub states: Dict<'a>,
}

impl<'a> Resources<'a> {
    fn of(dict: &Dict<'a>) -> Self {
        Self {
            fonts: dict.get("Font").unwrap_or_default(),
            forms: dict.get("XObject").unwrap_or_default(),
            states: dict.get("ExtGState").unwrap_or_default(),
        }
    }
}

/// Reads the text of one page.
pub(super) struct PageText<'r> {
    pub fonts: &'r mut Fonts,
    pub reads: &'r mut Reads,
    /// The visible part of the page: left, bottom, right, and top.
    pub view: [f64; 4],
    pub items: Vec<Item>,
}

impl PageText<'_> {
    pub fn read(&mut self, content: &[u8], resources: &Resources) {
        self.read_content(content, resources, State::default(), &mut Vec::new());
    }

    fn read_content(
        &mut self,
        content: &[u8],
        resources: &Resources,
        state: State,
        open_forms: &mut Vec<ObjRef>,
    ) {
        let mut stream = StreamText {
            page: self,
            shown: None,
            state,
            saved: Vec::new(),
            run: Run::new(),
            last_chars: [true, true],
            blank_forms: HashSet::new(),
        };
        let mut operations = UntypedIter::new(content);
        while let Some(operation) = operations.next() {
            if !stream.page.reads.step(1) {
                return;
            }
            let name = operation.operator.as_ref();
            let arguments: Vec<Object> = operation.operands().cloned().collect();
            stream.apply(name, &arguments, resources, open_forms);
        }
        stream.flush(false);
    }
}

/// How many arguments an operator takes. One with fewer does nothing.
fn argument_count(operator: &[u8]) -> Option<usize> {
    Some(match operator {
        b"q" | b"Q" | b"BT" | b"T*" | b"EMC" => 0,
        b"Tj" | b"TJ" | b"'" | b"Tc" | b"Tw" | b"Tz" | b"TL" | b"Ts" | b"gs" | b"Do" | b"BMC" => 1,
        b"Tf" | b"Td" | b"TD" | b"BDC" => 2,
        b"\"" => 3,
        b"cm" | b"Tm" => 6,
        _ => return None,
    })
}

/// Reads one content stream. A form inside it is a stream of its own, with
/// its own run.
struct StreamText<'p, 'r> {
    page: &'p mut PageText<'r>,
    /// The name, font, and size of the text that the run began with.
    shown: Option<(Option<Vec<u8>>, Option<usize>, f64)>,
    state: State,
    saved: Vec<State>,
    run: Run,
    /// Whether each of the last two characters is a space, oldest first.
    last_chars: [bool; 2],
    /// The forms that printed no text once. pdf.js never looks at them again,
    /// not even where another place would bring their text onto the page.
    blank_forms: HashSet<Vec<u8>>,
}

impl StreamText<'_, '_> {
    fn apply(
        &mut self,
        operator: &[u8],
        arguments: &[Object],
        resources: &Resources,
        open_forms: &mut Vec<ObjRef>,
    ) {
        if self.shown.is_none() {
            self.shown = Some(self.showing());
        }
        let Some(count) = argument_count(operator) else {
            return;
        };
        let Some(skipped) = arguments.len().checked_sub(count) else {
            return;
        };
        let arguments = &arguments[skipped..];
        let values: Vec<f64> = arguments.iter().cloned().filter_map(number).collect();
        let first = values.first().copied();
        match (operator, first) {
            (b"q", _) if self.saved.len() < MAX_SAVED => self.saved.push(self.state.clone()),
            (b"Q", _) => {
                if let Some(state) = self.saved.pop() {
                    self.state = state;
                }
            }
            (b"cm", _) => {
                if let Some(change) = matrix(&values) {
                    self.state.ctm = multiply(&self.state.ctm, &change);
                }
            }
            (b"BT", _) => {
                self.state.text = IDENTITY;
                self.state.line = IDENTITY;
            }
            (b"Tm", _) => {
                if let Some(text) = matrix(&values) {
                    self.state.text = text;
                    self.state.line = text;
                    self.rescale();
                }
            }
            (b"Tf", Some(size)) => {
                if let Object::Name(name) = &arguments[0] {
                    self.set_font(name, size, resources);
                }
            }
            (b"Tc", Some(space)) => self.state.char_space = space,
            (b"Tw", Some(space)) => self.state.word_space = space,
            (b"Tz", Some(percent)) => self.state.stretch = percent / 100.0,
            (b"TL", Some(leading)) => self.state.leading = leading,
            (b"Ts", Some(rise)) => self.state.rise = rise,
            (b"Td" | b"TD", Some(x)) if values.len() == 2 => {
                if operator == b"TD" {
                    self.state.leading = -values[1];
                }
                self.state.next_line(x, values[1]);
            }
            (b"T*", _) => self.state.next_line(0.0, -self.state.leading),
            (b"Tj" | b"TJ" | b"'" | b"\"", _) if self.state.font.is_some() => {
                self.show_operator(operator, arguments, &values);
            }
            (b"BMC" | b"BDC" | b"EMC", _) => self.flush(false),
            (b"gs", _) => {
                if let Object::Name(name) = &arguments[0] {
                    self.set_state(name, resources);
                }
            }
            (b"Do", _) => {
                self.flush(false);
                if let Object::Name(name) = &arguments[0] {
                    self.draw_form(name, resources, open_forms);
                }
            }
            _ => {}
        }
    }

    fn show_operator(&mut self, operator: &[u8], arguments: &[Object], values: &[f64]) {
        if operator == b"\"" && values.len() == 2 {
            self.state.word_space = values[0];
            self.state.char_space = values[1];
        }
        if matches!(operator, b"'" | b"\"") {
            self.state.next_line(0.0, -self.state.leading);
        }
        match arguments.last() {
            Some(Object::String(text)) => self.show(text.as_bytes(), 0.0),
            Some(Object::Array(parts)) if operator == b"TJ" => {
                let mut text = Vec::new();
                for part in parts.iter::<Object>() {
                    match part {
                        Object::String(more) => text.extend_from_slice(more.as_bytes()),
                        Object::Number(gap) if gap.as_f64() != 0.0 => {
                            // A gap can sit exactly on a limit, so the order of
                            // the steps counts.
                            let unit = -self.state.size / 1000.0;
                            self.show(&text, gap.as_f64() * unit);
                            text.clear();
                        }
                        _ => {}
                    }
                }
                if !text.is_empty() {
                    self.show(&text, 0.0);
                }
            }
            _ => {}
        }
    }

    fn set_font(&mut self, name: &Name, size: f64, resources: &Resources) {
        let same = self.state.font_name.as_deref() == Some(name) && self.state.size == size;
        if self.state.font.is_some() && same {
            return;
        }
        let page = &mut *self.page;
        let font = page.fonts.load(&resources.fonts, name, page.reads);
        self.state.font = Some(font);
        self.state.font_name = Some(name.to_vec());
        self.state.size = size;
    }

    fn set_state(&mut self, name: &Name, resources: &Resources) {
        let Some(font) = resources.states.get::<Dict>(name) else {
            return;
        };
        let Some(font) = font.get::<Array>("Font") else {
            return;
        };
        self.flush(false);
        let place = font.raw_iter().next().and_then(|font| font.as_obj_ref());
        let dict = font.iter::<Object>().next().and_then(Object::into_dict);
        let page = &mut *self.page;
        self.state.font = Some(page.fonts.find(place, dict, page.reads));
        self.state.font_name = None;
        self.state.size = font.iter::<Object>().nth(1).and_then(number).unwrap_or(0.0);
    }

    fn draw_form(&mut self, name: &Name, resources: &Resources, open_forms: &mut Vec<ObjRef>) {
        if self.blank_forms.contains(&**name) {
            return;
        }
        let Some(form) = resources.forms.get::<Stream>(name) else {
            return;
        };
        let dict = form.dict();
        if dict.get::<Name>("Subtype").as_deref() != Some(b"Form") {
            return;
        }
        let place = resources.forms.get_ref(name);
        if open_forms.len() >= MAX_DEPTH || place.is_some_and(|place| open_forms.contains(&place)) {
            return;
        }
        // A form costs more than its operators: it is unpacked each time.
        if !self.page.reads.step(2_000) {
            return;
        }
        let Some(content) = self.page.reads.decode(&form) else {
            return;
        };
        let mut state = self.state.clone();
        if let Some(change) = matrix(&numbers(dict.get("Matrix"))) {
            state.ctm = multiply(&state.ctm, &change);
        }
        let own = dict.get::<Dict>("Resources");
        let own = own.map_or_else(|| resources.clone(), |own| Resources::of(&own));
        open_forms.push(place.unwrap_or(ObjRef::new(u32::MAX, 0)));
        let count = self.page.items.len();
        self.page.read_content(&content, &own, state, open_forms);
        open_forms.pop();
        if self.page.items.len() == count {
            self.blank_forms.insert(name.to_vec());
        }
    }

    fn showing(&self) -> (Option<Vec<u8>>, Option<usize>, f64) {
        let state = &self.state;
        (state.font_name.clone(), state.font, state.size)
    }

    fn font(&self, font: Option<usize>) -> Option<&Font> {
        self.page.fonts.get(font?)
    }

    /// Where the next glyph goes, and how large it is.
    fn place(&self) -> Matrix {
        let state = &self.state;
        let mut height = state.size;
        if let Some(font) = self.font(state.font)
            && (state.size <= 1.0 || font.is_measured)
            && let Some(drawn) = font.drawn_height
        {
            height *= drawn;
        }
        let size = [
            state.size * state.stretch,
            0.0,
            0.0,
            height,
            0.0,
            state.rise,
        ];
        multiply(&state.ctm, &multiply(&state.text, &size))
    }

    /// Whether the text changed its font or size since the run began.
    fn has_new_look(&self) -> bool {
        let Some((name, font, size)) = &self.shown else {
            return true;
        };
        let state = &self.state;
        let name_of = |font| self.font(font).and_then(|font: &Font| font.name.as_deref());
        *size != state.size || (*name != state.font_name && name_of(*font) != name_of(state.font))
    }

    fn show(&mut self, bytes: &[u8], extra: f64) {
        if self.has_new_look() {
            self.flush(false);
            self.shown = Some(self.showing());
        }
        if bytes.is_empty() {
            let space = (self.state.char_space + extra) * self.state.stretch;
            self.state.advance(space);
            return;
        }
        let Some(font) = self.state.font else {
            return;
        };
        let font = self.page.fonts.get_mut(font);
        let glyphs = font.glyphs(bytes);
        let scale = font.scale * self.state.size;
        if !self.page.reads.step(glyphs.len()) {
            return;
        }
        let count = glyphs.len();
        for (index, glyph) in glyphs.into_iter().enumerate() {
            if glyph.kind == Kind::Format {
                continue;
            }
            let mut space = self.state.char_space;
            if index + 1 == count {
                space += extra;
            }
            let mut width = glyph.width * scale;
            if glyph.code == 0x20 {
                space += self.state.word_space;
            }
            let stretch = self.state.stretch;
            if glyph.kind == Kind::Space {
                self.state.advance((space + width) * stretch);
                self.save_last_char(true);
                continue;
            }
            if glyph.kind != Kind::Accent && !self.compare_with_last(width) {
                self.state.advance(width * stretch);
                continue;
            }
            self.open_run();
            if glyph.kind == Kind::Accent {
                width = 0.0;
            }
            width *= stretch;
            self.state.advance(width);
            self.run.width += width;
            if width != 0.0 {
                self.run.last = Some(self.place());
                self.run.last_rise = self.state.rise;
            }
            if self.save_last_char(glyph.text == " ") {
                self.run.text.push(' ');
            }
            self.run.text.push_str(&glyph.text);
            if space != 0.0 {
                self.state.advance(space * stretch);
            }
        }
    }

    /// Keeps the character, and says whether a space came before the last one
    /// that still has to be written.
    fn save_last_char(&mut self, is_space: bool) -> bool {
        let missing = self.lacks_space();
        self.last_chars = [self.last_chars[1], is_space];
        missing
    }

    fn lacks_space(&self) -> bool {
        self.last_chars == [false, true]
    }

    fn forget_last_chars(&mut self) {
        self.last_chars = [true, true];
    }

    fn open_run(&mut self) {
        if self.run.is_open {
            return;
        }
        let place = self.place();
        let run = &mut self.run;
        run.font = self.state.font.unwrap_or(0);
        run.transform = place;
        run.width = 0.0;
        run.total_width = 0.0;
        run.height = place[2].hypot(place[3]);
        run.scale = self.state.scale();
        run.size = Some(self.state.size);
        run.is_open = true;
    }

    fn rescale(&mut self) {
        let scale = self.state.scale();
        let run = &mut self.run;
        if run.is_open && scale != run.scale {
            run.total_width += run.width * run.scale;
            run.width = 0.0;
            run.scale = scale;
        }
    }

    fn flush(&mut self, ends_line: bool) {
        let run = &mut self.run;
        if !run.is_open {
            return;
        }
        run.total_width += run.width * run.scale;
        run.is_open = false;
        let text = std::mem::take(&mut run.text);
        self.page.items.push(Item {
            text: in_reading_order(&normalize(&text)),
            width: run.total_width.abs(),
            transform: run.transform,
            font: run.font,
            ends_line,
        });
    }

    fn end_line(&mut self) {
        self.forget_last_chars();
        if self.run.is_open {
            self.flush(true);
            return;
        }
        let transform = self.place();
        self.page.items.push(Item {
            text: String::new(),
            width: 0.0,
            transform,
            font: self.state.font.unwrap_or(0),
            ends_line: true,
        });
    }

    fn push_space(&mut self, width: f64, transform: Matrix) {
        self.page.items.push(Item {
            text: " ".into(),
            width: width.abs(),
            transform,
            font: self.run.font,
            ends_line: false,
        });
    }

    /// Writes the space that a gap stands for. It says whether the gap is so
    /// wide that the run ended.
    fn add_gap(&mut self, gap: f64, last: Matrix, direction: f64) -> bool {
        let least = direction * self.run.limit(0.102, 0.0);
        let most = direction * self.run.limit(0.6, 0.0);
        if least <= gap && gap <= most {
            if self.run.is_open {
                self.forget_last_chars();
                self.run.text.push(' ');
            }
            return false;
        }
        self.flush(false);
        self.forget_last_chars();
        self.push_space(gap, last);
        true
    }

    /// Looks at the step from the last glyph to this one: it can be nothing, a
    /// space, or a new line. A glyph outside the page does not count.
    fn compare_with_last(&mut self, width: f64) -> bool {
        let place = self.place();
        let [left, bottom, right, top] = self.page.view;
        let (mut x, mut y) = (place[4], place[5]);
        if x + width < left || x > right || y < bottom || y > top {
            return false;
        }
        let Some(last) = self.run.last else {
            return true;
        };
        let (mut last_x, mut last_y) = (last[4], last[5]);
        if last_x == x && last_y == y {
            return true;
        }
        let turned = |x: f64, y: f64, m: &Matrix| {
            let scale = m[0].hypot(m[1]);
            ((m[0] * x + m[1] * y) / scale, (m[2] * x + m[3] * y) / scale)
        };
        if place[0] != 0.0 && place[1] == 0.0 && place[2] == 0.0 {
            if place[0] < 0.0 {
                (x, y, last_x, last_y) = (-x, -y, -last_x, -last_y);
            }
        } else if place[1] != 0.0 && place[0] == 0.0 && place[3] == 0.0 {
            let sign = place[1].signum();
            (x, y) = (sign * y, sign * x);
            (last_x, last_y) = (sign * last_y, sign * last_x);
        } else {
            (x, y) = turned(x, y, &place);
            (last_x, last_y) = turned(last_x, last_y, &last);
        }

        let across = (x - last_x) / self.run.scale;
        let down = y - last_y;
        let run_width = if self.run.width != 0.0 {
            self.run.width
        } else {
            self.run.total_width
        };
        let direction = if run_width == 0.0 {
            0.0
        } else {
            run_width.signum()
        };
        if across < direction * self.run.limit(-0.2, f64::NEG_INFINITY) {
            if down.abs() > 0.5 * self.run.height {
                self.end_line();
                return true;
            }
            self.forget_last_chars();
            self.flush(false);
            return true;
        }
        let rise = self.state.rise - self.run.last_rise;
        let own_down = if rise == 0.0 {
            down
        } else {
            down - place[3] / self.state.size * rise
        };
        if own_down.abs() > self.run.height {
            self.end_line();
            return true;
        }
        if across <= direction * self.run.limit(0.03, f64::NEG_INFINITY) {
            self.forget_last_chars();
        }
        if across <= direction * self.run.limit(0.102, f64::INFINITY) {
            if self.lacks_space() {
                self.forget_last_chars();
                self.flush(false);
                self.push_space(across, last);
            } else {
                self.run.width += across;
            }
        } else if !self.add_gap(across, last, direction) {
            if self.run.text.is_empty() {
                self.forget_last_chars();
                self.push_space(across, last);
            } else {
                self.run.width += across;
            }
        }
        if down.abs() > self.run.height * 0.25 {
            self.flush(false);
        }
        true
    }
}
