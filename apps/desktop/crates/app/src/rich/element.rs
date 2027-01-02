//! Lays out and paints the lines of a rich text field.

use std::ops::Range;
use std::rc::Rc;

use gpui::{
    App, Bounds, Element, ElementId, ElementInputHandler, Entity, FontStyle, FontWeight,
    GlobalElementId, Hsla, InspectorElementId, LayoutId, Pixels, Point, SharedString, Style,
    TextAlign, TextRun, UnderlineStyle, Window, WrappedLine, fill, font, point, px, size,
};
use gpui_component::ActiveTheme as _;
use lanjut_core::letter_words::placeholder_spans;
use lanjut_core::rich_edit::{Kind, RichText};

use super::RichField;
use crate::theme;

const SIZE: Pixels = px(14.0);
pub const LINE: Pixels = px(20.0);
const INDENT: Pixels = px(20.0);
const AROUND_LIST: Pixels = px(4.0);
const BETWEEN_ITEMS: Pixels = px(2.0);
/// The height of what stands behind a word, as a browser draws it.
const BEHIND: Pixels = px(17.0);
const BULLET: Pixels = px(5.0);

struct Row {
    range: Range<usize>,
    kind: Kind,
    level: usize,
    /// The number of an item in its list.
    number: usize,
    x: Pixels,
    y: Pixels,
    height: Pixels,
    text: Option<WrappedLine>,
}

pub struct Layout {
    rows: Vec<Row>,
    pub height: Pixels,
}

#[derive(Clone, Copy)]
pub struct Colors {
    pub text: Hsla,
    pub link: Hsla,
}

fn runs(
    text: &RichText,
    range: Range<usize>,
    marked: Option<&Range<usize>>,
    colors: Colors,
) -> Vec<TextRun> {
    let mut runs = Vec::new();
    for (part, run) in text.stretches(range) {
        let (at, end) = (part.start, part.end);
        // The part that an input method still composes has a line under it.
        let mut cuts = vec![at, end];
        if let Some(marked) = marked {
            cuts.extend([marked.start.clamp(at, end), marked.end.clamp(at, end)]);
            cuts.sort_unstable();
        }
        for cut in cuts.windows(2).filter(|cut| cut[0] < cut[1]) {
            let composing = marked.is_some_and(|marked| marked.contains(&cut[0]));
            let color = if run.href.is_some() {
                colors.link
            } else {
                colors.text
            };
            let mut face = font(theme::FONT);
            if run.bold {
                face.weight = FontWeight::SEMIBOLD;
            }
            if run.italic {
                face.style = FontStyle::Italic;
            }
            runs.push(TextRun {
                len: cut[1] - cut[0],
                font: face,
                color,
                background_color: None,
                underline: (run.href.is_some() || run.underline || composing).then_some(
                    UnderlineStyle {
                        color: Some(color),
                        thickness: px(1.0),
                        wavy: false,
                    },
                ),
                strikethrough: None,
            });
        }
    }
    runs
}

impl Layout {
    pub fn new(
        text: &RichText,
        marked: Option<&Range<usize>>,
        width: Pixels,
        colors: Colors,
        window: &Window,
    ) -> Self {
        let mut rows: Vec<Row> = Vec::new();
        let mut y = px(0.0);
        // The kind and the last number of each list that is open.
        let mut open: Vec<(Kind, usize)> = Vec::new();
        for (range, line) in text.lines() {
            let (kind, level) = (line.kind, line.level);
            let mut number = 0;
            let open_kind = open.get(level.saturating_sub(1)).map(|list| list.0);
            if line.is_item() {
                let list = open.get(level.saturating_sub(1)).copied();
                number = match list {
                    Some((before, number)) if before == kind && line.opens.is_none() => number + 1,
                    _ => line.start(),
                };
                open.truncate(level.saturating_sub(1));
                open.push((kind, number));
            }
            open.truncate(level);
            y += match rows.last() {
                Some(row) if level > 0 && row.level == level => {
                    if line.is_item() && (line.opens.is_some() || open_kind != Some(kind)) {
                        AROUND_LIST
                    } else if line.is_item() {
                        BETWEEN_ITEMS
                    } else {
                        px(0.0)
                    }
                }
                before if level > 0 || before.is_some_and(|row| row.level > 0) => AROUND_LIST,
                _ => px(0.0),
            };
            let x = INDENT * level as f32;
            let line = SharedString::from(text.text()[range.clone()].to_owned());
            let shaped = (!range.is_empty())
                .then(|| {
                    let runs = runs(text, range.clone(), marked, colors);
                    let wrap = Some((width - x).max(px(1.0)));
                    let lines = window
                        .text_system()
                        .shape_text(line, SIZE, &runs, wrap, None);
                    lines.ok()?.into_iter().next()
                })
                .flatten();
            let height = shaped
                .as_ref()
                .map_or(LINE, |line| line.size(LINE).height.max(LINE));
            rows.push(Row {
                range,
                kind,
                level,
                number,
                x,
                y,
                height,
                text: shaped,
            });
            y += height;
        }
        if rows.last().is_some_and(|row| row.level > 0) {
            y += AROUND_LIST;
        }
        Self { rows, height: y }
    }

    /// The top left corner of the caret at a place in the text.
    pub fn position(&self, offset: usize) -> Point<Pixels> {
        let Some(row) = self.rows.iter().rfind(|row| row.range.start <= offset) else {
            return Point::default();
        };
        let inside = offset.min(row.range.end) - row.range.start;
        let at = row
            .text
            .as_ref()
            .and_then(|line| line.position_for_index(inside, LINE))
            .unwrap_or_default();
        point(row.x, row.y) + at
    }

    /// The place in the text that is closest to a point.
    pub fn offset(&self, at: Point<Pixels>) -> usize {
        let below = self.rows.iter().find(|row| at.y < row.y + row.height);
        let Some(row) = below.or_else(|| self.rows.last()) else {
            return 0;
        };
        let Some(line) = &row.text else {
            return row.range.start;
        };
        let y = (at.y - row.y).clamp(px(0.0), row.height - px(1.0));
        let inside = point((at.x - row.x).max(px(0.0)), y);
        let (Ok(index) | Err(index)) = line.closest_index_for_position(inside, LINE);
        row.range.start + index
    }

    /// The boxes behind some letters, one for each line on the screen. Each is as
    /// wide as the letters there.
    fn behind(&self, text: &str, span: Range<usize>) -> Vec<Bounds<Pixels>> {
        // The line of each letter, and its two sides. The place before the first
        // letter of a line that wraps is at the end of the line above it.
        let sides = text[span.clone()].char_indices().map(|(index, letter)| {
            let at = span.start + index;
            let (from, to) = (self.position(at), self.position(at + letter.len_utf8()));
            let row = self.rows.iter().rfind(|row| row.range.start <= at);
            let start = row.map_or(px(0.0), |row| row.x);
            (
                letter,
                to.y,
                if from.y == to.y { from.x } else { start },
                to.x,
            )
        });
        let mut boxes: Vec<Bounds<Pixels>> = Vec::new();
        let mut last = None;
        for (letter, y, left, right) in sides {
            let next = Bounds::new(
                point(left, y + (LINE - BEHIND) / 2.0),
                size(right - left, BEHIND),
            );
            match boxes.last_mut() {
                Some(area) if area.origin.y == next.origin.y => *area = area.union(&next),
                before => {
                    // A browser draws no space at the end of a line.
                    if let (Some(area), Some((' ', width))) = (before, last) {
                        area.size.width -= width;
                    }
                    boxes.push(next);
                }
            }
            last = Some((letter, right - left));
        }
        boxes
    }

    /// The boxes that a selection covers, one for each line on the screen.
    fn covered(&self, range: &Range<usize>, width: Pixels) -> Vec<Bounds<Pixels>> {
        let mut boxes = Vec::new();
        for row in &self.rows {
            if row.range.end < range.start || row.range.start > range.end {
                continue;
            }
            let from = self.position(range.start.max(row.range.start));
            let to = self.position(range.end.min(row.range.end));
            // The end of a line that the selection goes past.
            let tail = if range.end > row.range.end {
                px(5.0)
            } else {
                px(0.0)
            };
            let mut y = from.y;
            while y <= to.y {
                let left = if y == from.y { from.x } else { row.x };
                let right = if y == to.y { to.x + tail } else { width };
                if right > left {
                    boxes.push(Bounds::new(point(left, y), size(right - left, LINE)));
                }
                y += LINE;
            }
        }
        boxes
    }
}

pub struct RichElement {
    pub field: Entity<RichField>,
}

impl RichElement {
    fn colors(cx: &App) -> Colors {
        Colors {
            text: cx.theme().foreground,
            link: cx.theme().link,
        }
    }
}

impl Element for RichElement {
    type RequestLayoutState = ();
    type PrepaintState = Rc<Layout>;

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        _: &mut App,
    ) -> (LayoutId, ()) {
        let mut style = Style::default();
        style.size.width = gpui::relative(1.0).into();
        let field = self.field.clone();
        let id = window.request_measured_layout(style, move |known, room, window, cx| {
            let width = known.width.unwrap_or(match room.width {
                gpui::AvailableSpace::Definite(width) => width,
                _ => px(320.0),
            });
            let field = field.read(cx);
            let layout = Layout::new(
                &field.text,
                field.marked.as_ref(),
                width,
                Self::colors(cx),
                window,
            );
            size(width, layout.height)
        });
        (id, ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        (): &mut (),
        window: &mut Window,
        cx: &mut App,
    ) -> Rc<Layout> {
        let colors = Self::colors(cx);
        self.field.update(cx, |field, _| {
            let layout = Rc::new(Layout::new(
                &field.text,
                field.marked.as_ref(),
                bounds.size.width,
                colors,
                window,
            ));
            field.drawn(layout.clone(), bounds);
            layout
        })
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        (): &mut (),
        layout: &mut Rc<Layout>,
        window: &mut Window,
        cx: &mut App,
    ) {
        let field = self.field.read(cx);
        let (focus, selection, caret) = (
            field.focus.clone(),
            field.selection.clone(),
            field.caret_shows,
        );
        let head = field.head();
        let focused = focus.is_focused(window);
        let input = ElementInputHandler::new(bounds, self.field.clone());
        #[cfg(target_os = "linux")]
        let input = crate::linux::Placed(input);
        window.handle_input(&focus, input, cx);
        let ink = cx.theme().foreground;
        if field.placeholders {
            let ground = cx.theme().primary.opacity(0.16);
            let text = field.text.text();
            let spans = placeholder_spans(text).into_iter();
            for mut area in spans.flat_map(|span| layout.behind(text, span)) {
                area.origin += bounds.origin;
                window.paint_quad(fill(area, ground).corner_radii(px(3.0)));
            }
        }
        if !selection.is_empty() {
            for mut area in layout.covered(&selection, bounds.size.width) {
                area.origin += bounds.origin;
                window.paint_quad(fill(area, cx.theme().selection));
            }
        }
        for row in &layout.rows {
            let origin = bounds.origin + point(row.x, row.y);
            match row.kind {
                Kind::Paragraph => {}
                Kind::Bullet => {
                    let dot = Bounds::new(
                        origin + point(px(-15.5), (LINE - BULLET) / 2.0),
                        size(BULLET, BULLET),
                    );
                    window.paint_quad(fill(dot, ink).corner_radii(BULLET / 2.0));
                }
                Kind::Number => {
                    let label = SharedString::from(format!("{}.", row.number));
                    let run = TextRun {
                        len: label.len(),
                        font: font(theme::FONT),
                        color: ink,
                        background_color: None,
                        underline: None,
                        strikethrough: None,
                    };
                    let line = window.text_system().shape_line(label, SIZE, &[run], None);
                    let at = origin - point(line.width() + px(4.0), px(0.0));
                    line.paint(at, LINE, TextAlign::Left, None, window, cx).ok();
                }
            }
            if let Some(text) = &row.text {
                text.paint(origin, LINE, TextAlign::Left, None, window, cx)
                    .ok();
            }
        }
        if focused && caret && selection.is_empty() {
            let at = bounds.origin + layout.position(head) + point(px(0.0), px(1.0));
            // One width at each place of the text, also at 125 percent.
            let wide = window.pixel_snap(px(1.0));
            let caret = Bounds::new(at, size(wide, LINE - px(2.0)));
            window.paint_quad(fill(caret, cx.theme().caret));
        }
    }
}
