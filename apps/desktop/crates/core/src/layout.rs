//! Lays a résumé out on A4 pages. The measures of each template are in
//! `templates.rs`, and those of the page in the web app's `resume-geometry.ts`.

mod header;
mod heading;
mod letter;
mod paginate;
mod rows;

use std::sync::Arc;

use crate::model::Resume;
use crate::paragraph::{Span, Style, lines};
use crate::rich::{RichBlock, Run};
use crate::scene::{Mark, Rgb, Scene};
use crate::spot::{Part, Place, Source, Spot, cuts_of};
use crate::templates::{Look, MUTED, Rule, Slot, Template, Type, text};
use crate::view::{Block, BlockKind, Item, Origin, Page, page_of};
pub use letter::{LetterSheets, letter_pages, letter_pages_on_screen, letter_pages_to_edit};
use paginate::Pages;
use rows::{Row, plain_line, stack, two_sides, with_gap};

pub const PAGE_WIDTH: f32 = 794.0;
pub const PAGE_HEIGHT: f32 = 1123.0;
pub const MARGIN: f32 = 53.0;
const WIDTH: f32 = PAGE_WIDTH - 2.0 * MARGIN;
const HEIGHT: f32 = PAGE_HEIGHT - 2.0 * MARGIN;

/// The family behind each slot of the template.
#[derive(Clone, Copy)]
struct Families {
    sans: &'static str,
    serif: &'static str,
    mono: &'static str,
}

#[derive(Clone, Copy)]
struct Painter<'a> {
    page: &'a Page,
    look: &'static Look,
    line_height: f32,
    families: Families,
    /// The room for a line of text.
    width: f32,
    on_screen: bool,
    /// The text of the rich fields and the lists.
    prose: Type,
    /// Where the block comes from, when the page tells the places of its texts.
    origin: Option<&'a Origin>,
}

impl Painter<'_> {
    fn style(&self, kind: Type, scale: f32) -> Style {
        Style {
            family: match kind.slot {
                Slot::Sans => self.families.sans,
                Slot::Serif => self.families.serif,
                Slot::Mono => self.families.mono,
            },
            weight: kind.weight,
            italic: kind.italic,
            size: kind.size * scale,
            color: kind.color,
            underline: kind.underline,
            href: None,
            letter_spacing: if self.on_screen && kind.tracking != 0.0 {
                kind.tracking * kind.size * scale
            } else {
                self.page.letter_spacing
            },
            kerning: self.look.kerning,
            tabular: false,
        }
    }

    /// The prose in a color, also for the company's context.
    fn body(&self, color: Rgb) -> Style {
        self.style(
            Type {
                color,
                ..self.prose
            },
            self.page.body_scale,
        )
    }

    fn linked(&self, style: Style, href: Option<&str>) -> Style {
        match href {
            None => style,
            Some(href) => Style {
                underline: true,
                href: Some(href.into()),
                color: self.page.ink.link.unwrap_or(style.color),
                ..style
            },
        }
    }

    fn spans(&self, spans: &[Span]) -> Vec<Row> {
        lines(spans, self.width, self.line_height)
            .into_iter()
            .map(plain_line)
            .collect()
    }

    /// The color of a line: the person's own, or the template's.
    fn rule_ink(&self, rule: Rule) -> (Rgb, f32) {
        self.page
            .ink
            .rule
            .map_or((rule.color, rule.opacity), |color| (color, 1.0))
    }

    /// Puts a bar at the left of rows that were laid out with less width.
    fn beside_bar(&self, rows: Vec<Row>, bar: Rule) -> Vec<Row> {
        let (color, opacity) = self.rule_ink(bar);
        let beside = |(index, row): (usize, Row)| {
            let above = if index == 0 { 0.0 } else { row.gap };
            let mut out = Row {
                gap: row.gap,
                height: row.height,
                ..Row::default()
            };
            out.scene.marks.push(Mark::Rect {
                x: 0.0,
                y: -above,
                width: bar.thickness,
                height: above + row.height,
                color,
                opacity,
            });
            out.scene.place(row.scene, bar.thickness + bar.gap, 0.0);
            out
        };
        rows.into_iter().enumerate().map(beside).collect()
    }

    /// Draws a block, with a bar at its left when the template has one there.
    fn barred(&self, bar: Option<Rule>, draw: impl Fn(&Self) -> Vec<Row>) -> Vec<Row> {
        let Some(bar) = bar else {
            return draw(self);
        };
        let narrow = Self {
            width: self.width - bar.thickness - bar.gap,
            ..*self
        };
        self.beside_bar(draw(&narrow), bar)
    }

    fn at(&self, part: Part, entry: usize) -> Option<Arc<Place>> {
        let origin = self.origin.filter(|origin| !origin.fixed)?;
        let entry = origin.entries.get(entry).map_or("", String::as_str);
        Some(Arc::new(Place {
            part,
            section: origin.section.as_str().into(),
            entry: entry.into(),
        }))
    }

    /// The source of a span that prints one whole text.
    fn whole(&self, part: Part, entry: usize, text: &str, kind: Option<Type>) -> Vec<Source> {
        let Some(place) = self.at(part, entry).filter(|_| !text.is_empty()) else {
            return Vec::new();
        };
        let mut source = Source::whole(&place, text);
        if kind.is_some_and(|kind| kind.upper) {
            let cuts = cuts_of(text);
            source.range = 0..cuts.len() - 1;
            source.cuts = Some(cuts);
        }
        vec![source]
    }

    /// The runs of a rich text. `next` counts them over the whole text.
    fn run_spans(&self, runs: &[Run], next: &mut usize) -> Vec<Span> {
        let place = self.at(Part::Body, 0);
        let mut spans = Vec::new();
        for run in runs {
            let mut span = self.run_span(run);
            let start = self.origin.and_then(|origin| origin.runs.get(*next));
            if let (Some(place), Some((row, col))) = (&place, start) {
                span.from = vec![Source {
                    row: *row,
                    col: *col,
                    ..Source::whole(place, &run.text)
                }];
            }
            *next += 1;
            spans.push(span);
        }
        spans
    }

    fn run_span(&self, run: &Run) -> Span {
        let style = Style {
            weight: if run.bold { 600 } else { 400 },
            italic: run.italic,
            ..self.body(self.prose.color)
        };
        Span {
            text: run.text.clone(),
            style: self.linked(style, run.href.as_deref()),
            from: Vec::new(),
        }
    }

    fn list_item(&self, marker: String, square: bool, spans: &[Span]) -> Vec<Row> {
        const INDENT: f32 = 20.0;
        let mut style = self.body(self.prose.color);
        if square {
            // A font whose "•" is a square, so the marker stays plain text.
            style.family = crate::fonts::SQUARE_BULLET;
        }
        let marker = lines(
            &[Span {
                text: marker,
                style,
                from: Vec::new(),
            }],
            WIDTH,
            self.line_height,
        );
        let mut marker = marker.into_iter().next();
        lines(spans, self.width - INDENT, self.line_height)
            .into_iter()
            .map(|line| {
                let mut row = Row {
                    height: line.height,
                    ..Row::default()
                };
                // The marker comes before its text, so a parser reads it first.
                if let Some(marker) = marker.take() {
                    let x = INDENT - 6.0 - marker.width;
                    row.scene
                        .place(marker.scene, x, line.baseline - marker.baseline);
                }
                row.scene.place(line.scene, INDENT, 0.0);
                row
            })
            .collect()
    }

    fn rich(&self, blocks: &[RichBlock], square: bool) -> Vec<Row> {
        const GAP: f32 = 4.0;
        let mut rows: Vec<Row> = Vec::new();
        let mut run = 0;
        let mut push = |next: Vec<Row>| {
            let gap = if rows.is_empty() { 0.0 } else { GAP };
            rows.extend(with_gap(next, gap));
        };
        for block in blocks {
            match block {
                RichBlock::Paragraph(runs) => {
                    push(self.spans(&self.run_spans(runs, &mut run)));
                }
                RichBlock::List { ordered, items } => {
                    for (index, runs) in items.iter().enumerate() {
                        let marker = if *ordered {
                            format!("{}.", index + 1)
                        } else {
                            "•".into()
                        };
                        let spans = self.run_spans(runs, &mut run);
                        push(self.list_item(marker, square && !ordered, &spans));
                    }
                }
            }
        }
        rows
    }

    fn dates(&self, item: &Item) -> Vec<Span> {
        if item.start.is_empty() && item.end.is_empty() {
            return Vec::new();
        }
        let scale = if self.look.fixed_dates {
            1.0
        } else {
            self.page.body_scale
        };
        let text = format!("{} {} {}", item.start, self.look.dates_mark, item.end);
        let dated = self.origin.is_some_and(|origin| origin.dated);
        let ends = [
            (Part::Start, 0..item.start.len()),
            (Part::End, text.len() - item.end.len()..text.len()),
        ];
        let from = ends
            .into_iter()
            .filter(|_| dated)
            .filter_map(|(part, range)| {
                let place = self.at(part, 0)?;
                Some(Source {
                    range,
                    ..Source::whole(&place, "")
                })
            });
        vec![Span {
            from: from.collect(),
            text,
            style: Style {
                tabular: self.look.tabular_dates,
                ..self.style(self.look.dates, scale)
            },
        }]
    }

    fn title(&self, item: &Item) -> Vec<Span> {
        let kind = self.look.title;
        vec![Span {
            text: cased(&item.title, kind),
            from: self.whole(Part::Title, 0, &item.title, Some(kind)),
            style: self.linked(
                self.style(kind, self.page.body_scale),
                item.title_href.as_deref(),
            ),
        }]
    }

    fn place(&self, item: &Item) -> Vec<Span> {
        let style = self.style(self.look.place, self.page.body_scale);
        let separator = if item.place.is_empty() || item.location.is_empty() {
            ""
        } else {
            ", "
        };
        let mut location = self.whole(Part::Location, 0, &item.location, None);
        for source in &mut location {
            source.range = separator.len()..separator.len() + item.location.len();
        }
        vec![
            Span {
                text: item.place.clone(),
                from: self.whole(Part::Subtitle, 0, &item.place, None),
                style: self.linked(style.clone(), item.place_href.as_deref()),
            },
            Span {
                text: format!("{separator}{}", item.location),
                style,
                from: location,
            },
        ]
    }

    fn item(&self, item: &Item, title_space: f32, square: bool) -> Vec<Row> {
        let dates = self.dates(item);
        let pair =
            |left: &[Span], right: &[Span]| two_sides(left, right, self.width, self.line_height);
        let mut rows = if self.look.dates_on_place {
            let mut rows = self.spans(&self.title(item));
            rows.extend(pair(&self.place(item), &dates));
            rows
        } else {
            let mut rows = pair(&self.title(item), &dates);
            rows.extend(with_gap(self.spans(&self.place(item)), title_space));
            rows
        };
        if dates.is_empty() && self.origin.is_some_and(|origin| origin.dated) {
            self.add_place(&mut rows, Part::Start, 0, self.look.dates);
        }
        rows.extend(self.spans(&[Span {
            text: item.context.clone(),
            from: self.whole(Part::Context, 0, &item.context, None),
            style: self.body(MUTED),
        }]));
        rows.extend(with_gap(self.rich(&item.body, square), 4.0));
        rows
    }

    /// The place of a date or a level that is not there yet: the right edge of
    /// the first row.
    fn add_place(&self, rows: &mut [Row], part: Part, entry: usize, kind: Type) {
        let (Some(row), Some(place)) = (rows.first_mut(), self.at(part, entry)) else {
            return;
        };
        let height = row
            .scene
            .spots
            .first()
            .map_or(row.height, |spot| spot.height);
        let style = self.style(kind, self.page.body_scale);
        row.scene.spots.push(Spot {
            place,
            row: 0,
            x: self.width,
            y: 0.0,
            width: 0.0,
            height,
            baseline: height * 0.75,
            stops: Vec::new(),
            space: 0.0,
            style: style.into(),
            upper: kind.upper,
        });
    }

    fn grid(&self, items: &[(String, String)], columns: usize) -> Vec<Row> {
        const COLUMN_GAP: f32 = 32.0;
        let width = if columns == 1 {
            WIDTH
        } else {
            (WIDTH - COLUMN_GAP) / 2.0
        };
        let cell = |at: usize, item: &(String, String)| {
            let name = Span {
                text: item.0.clone(),
                from: self.whole(Part::ItemName, at, &item.0, None),
                style: Style {
                    weight: 600,
                    ..self.body(crate::templates::FOREGROUND)
                },
            };
            let level = Span {
                text: item.1.clone(),
                from: self.whole(Part::Level, at, &item.1, None),
                style: self.body(MUTED),
            };
            let mut rows = two_sides(&[name], &[level], width, self.line_height);
            if item.1.is_empty() && self.origin.is_some_and(|origin| origin.dated) {
                Self { width, ..*self }.add_place(&mut rows, Part::Level, at, self.look.dates);
            }
            stack(rows)
        };
        items
            .chunks(columns)
            .enumerate()
            .map(|(index, items)| {
                let mut row = Row {
                    gap: if index == 0 { 0.0 } else { 4.0 },
                    ..Row::default()
                };
                for (column, item) in items.iter().enumerate() {
                    let cell = cell(index * columns + column, item);
                    row.height = row.height.max(cell.height);
                    let x = column as f32 * (width + COLUMN_GAP);
                    row.scene.place(cell.scene, x, 0.0);
                }
                row
            })
            .collect()
    }

    fn block(&self, block: &Block) -> Vec<Row> {
        let origin = self.origin.is_some().then_some(&block.origin);
        let look = self.look;
        Painter { origin, ..*self }.rows_of(block, look)
    }

    fn rows_of(&self, block: &Block, look: &'static Look) -> Vec<Row> {
        match &block.kind {
            BlockKind::Header(header) => self.header(header),
            BlockKind::Heading(title) => vec![self.heading(title)],
            BlockKind::Rich(body) => self.barred(look.bar, |this| this.rich(body, false)),
            BlockKind::Experience(item) if !look.links_projects => {
                let item = Item {
                    title_href: None,
                    ..item.clone()
                };
                self.item(&item, 0.0, look.square_bullets)
            }
            BlockKind::Experience(item) => self.item(item, 0.0, look.square_bullets),
            BlockKind::Education(item) => {
                self.barred(look.bar, |this| this.item(item, look.education_gap, false))
            }
            BlockKind::Certificate(item) => {
                self.barred(look.bar, |this| this.item(item, 0.0, false))
            }
            BlockKind::Grid { items, columns } => self.grid(items, *columns),
        }
    }
}

fn cased(text: &str, kind: Type) -> String {
    if kind.upper {
        text.to_uppercase()
    } else {
        text.into()
    }
}

/// The families of a page. A picked font takes every place. A résumé in Chinese
/// uses one Chinese font for all its text, so a line never switches fonts, and
/// sets no italics, because that font has none.
fn families(page: &Page, look: &Look) -> Families {
    const SANS: &str = "NotoSansSC";
    const SERIF: &str = "NotoSerifSC";
    let all = |family| Families {
        sans: family,
        serif: family,
        mono: family,
    };
    let chosen = crate::fonts::catalog_family(page.font.as_deref());
    match (chosen, page.language == "zh") {
        (Some(family), false) => all(family),
        (Some(family), true) if crate::fonts::is_serif(family) => all(SERIF),
        (Some(_), true) => all(SANS),
        (None, true) => Families {
            serif: SERIF,
            ..all(SANS)
        },
        (None, false) => Families {
            sans: look.sans,
            serif: look.serif,
            mono: look.mono,
        },
    }
}

/// The pages of a résumé, each one a scene in the coordinates of the sheet.
pub fn pages(resume: &Resume, template: Template) -> Vec<Scene> {
    lay_out(resume, template, false, Pages::default())
}

/// The same pages with the letter spacing of the template, which a file leaves
/// out for the parsers.
pub fn pages_on_screen(resume: &Resume, template: Template) -> Vec<Scene> {
    lay_out(resume, template, true, Pages::default())
}

/// A small picture of a résumé: its content from the top of the first sheet
/// down to the edge, with no page break. The sheet cuts what goes past it.
pub fn thumbnail(resume: &Resume, template: Template) -> Scene {
    lay_out(resume, template, true, Pages::endless()).swap_remove(0)
}

/// The pages of the screen with the place of each text in the document. The
/// marks and the links are those of `pages_on_screen`.
pub fn pages_to_edit(resume: &Resume, template: Template) -> Vec<Scene> {
    draw(resume, template, (true, true), Pages::default())
}

fn lay_out(resume: &Resume, template: Template, on_screen: bool, pages: Pages) -> Vec<Scene> {
    draw(resume, template, (on_screen, false), pages)
}

fn painter_of(page: &Page, template: Template, on_screen: bool) -> Painter<'_> {
    let look = template.look();
    Painter {
        page,
        look,
        line_height: page.line_height.unwrap_or(look.line_height as f32),
        families: families(page, look),
        width: WIDTH,
        on_screen,
        prose: text(look.body, 12.0).muted(),
        origin: None,
    }
}

/// The name of a block, which stays when its words or its place change.
fn id_of(block: &Block) -> Arc<str> {
    let Origin {
        section, entries, ..
    } = &block.origin;
    match &block.kind {
        BlockKind::Header(_) => "header".into(),
        BlockKind::Heading(_) => format!("{section}/heading").into(),
        BlockKind::Rich(_) | BlockKind::Grid { .. } => format!("{section}/body").into(),
        BlockKind::Experience(_) | BlockKind::Education(_) | BlockKind::Certificate(_) => {
            let entry = entries.first().map_or("", String::as_str);
            format!("{section}/entry/{entry}").into()
        }
    }
}

fn draw(
    resume: &Resume,
    template: Template,
    (on_screen, tells_places): (bool, bool),
    mut pages: Pages,
) -> Vec<Scene> {
    let page = page_of(resume);
    // Each block brings its own. This one only says that they are wanted.
    let wanted = Origin::default();
    let painter = Painter {
        origin: tells_places.then_some(&wanted),
        ..painter_of(&page, template, on_screen)
    };
    let mut group = Vec::new();
    for block in &page.blocks {
        let mut rows = with_gap(painter.block(block), block.gap);
        if on_screen && !pages.endless {
            let id = id_of(block);
            for row in &mut rows {
                row.block = Some(id.clone());
            }
        }
        group.extend(rows);
        if !block.keep_with_next {
            pages.add(std::mem::take(&mut group));
        }
        if pages.endless && pages.is_past_the_sheet() {
            break;
        }
    }
    pages.add(group);
    pages.next();
    pages.done
}
