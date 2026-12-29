//! Lays a résumé out on A4 pages. The measures of each template are in
//! `templates.rs`, and those of the page in the web app's `resume-geometry.ts`.

mod header;
mod heading;
mod paginate;
mod rows;

use crate::model::Resume;
use crate::paragraph::{Span, Style, lines};
use crate::rich::{RichBlock, Run};
use crate::scene::{Mark, Rgb, Scene};
use crate::templates::{Look, MUTED, Rule, Slot, Template, Type};
use crate::view::{Block, BlockKind, Item, Page, page_of};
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

    /// The text of the rich fields, the lists, and the company's context.
    fn body(&self, color: Rgb) -> Style {
        let kind = Type {
            slot: self.look.body,
            size: 12.0,
            weight: 400,
            italic: false,
            upper: false,
            underline: false,
            tracking: 0.0,
            color,
        };
        self.style(kind, self.page.body_scale)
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

    fn run_span(&self, run: &Run) -> Span {
        let style = Style {
            weight: if run.bold { 600 } else { 400 },
            italic: run.italic,
            ..self.body(MUTED)
        };
        Span {
            text: run.text.clone(),
            style: self.linked(style, run.href.as_deref()),
        }
    }

    fn list_item(&self, marker: String, square: bool, runs: &[Run]) -> Vec<Row> {
        const INDENT: f32 = 20.0;
        let mut style = self.body(MUTED);
        if square {
            // A font whose "•" is a square, so the marker stays plain text.
            style.family = crate::fonts::SQUARE_BULLET;
        }
        let marker = lines(
            &[Span {
                text: marker,
                style,
            }],
            WIDTH,
            self.line_height,
        );
        let spans: Vec<_> = runs.iter().map(|run| self.run_span(run)).collect();
        let mut marker = marker.into_iter().next();
        lines(&spans, self.width - INDENT, self.line_height)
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
        let mut push = |next: Vec<Row>| {
            let gap = if rows.is_empty() { 0.0 } else { GAP };
            rows.extend(with_gap(next, gap));
        };
        for block in blocks {
            match block {
                RichBlock::Paragraph(runs) => {
                    let spans: Vec<_> = runs.iter().map(|run| self.run_span(run)).collect();
                    push(self.spans(&spans));
                }
                RichBlock::List { ordered, items } => {
                    for (index, runs) in items.iter().enumerate() {
                        let marker = if *ordered {
                            format!("{}.", index + 1)
                        } else {
                            "•".into()
                        };
                        push(self.list_item(marker, square && !ordered, runs));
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
        vec![Span {
            text: format!("{} {} {}", item.start, self.look.dates_mark, item.end),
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
        vec![
            Span {
                text: item.place.clone(),
                style: self.linked(style.clone(), item.place_href.as_deref()),
            },
            Span {
                text: format!("{separator}{}", item.location),
                style,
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
        rows.extend(self.spans(&[Span {
            text: item.context.clone(),
            style: self.body(MUTED),
        }]));
        rows.extend(with_gap(self.rich(&item.body, square), 4.0));
        rows
    }

    fn grid(&self, items: &[(String, String)], columns: usize) -> Vec<Row> {
        const COLUMN_GAP: f32 = 32.0;
        let width = if columns == 1 {
            WIDTH
        } else {
            (WIDTH - COLUMN_GAP) / 2.0
        };
        let cell = |item: &(String, String)| {
            let name = Span {
                text: item.0.clone(),
                style: Style {
                    weight: 600,
                    ..self.body(crate::templates::FOREGROUND)
                },
            };
            let level = Span {
                text: item.1.clone(),
                style: self.body(MUTED),
            };
            stack(two_sides(&[name], &[level], width, self.line_height))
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
                    let cell = cell(item);
                    row.height = row.height.max(cell.height);
                    let x = column as f32 * (width + COLUMN_GAP);
                    row.scene.place(cell.scene, x, 0.0);
                }
                row
            })
            .collect()
    }

    fn block(&self, block: &Block) -> Vec<Row> {
        let look = self.look;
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

fn lay_out(resume: &Resume, template: Template, on_screen: bool, mut pages: Pages) -> Vec<Scene> {
    let page = page_of(resume);
    let look = template.look();
    let painter = Painter {
        page: &page,
        look,
        line_height: page.line_height.unwrap_or(look.line_height as f32),
        families: families(&page, look),
        width: WIDTH,
        on_screen,
    };
    let mut group = Vec::new();
    for block in &page.blocks {
        group.extend(with_gap(painter.block(block), block.gap));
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
